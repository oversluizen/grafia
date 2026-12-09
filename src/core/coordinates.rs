//! Type-safe coordinate systems separating Font Units from Screen Logical Points (STD-ARCH Rule 1).

use crate::core::math_consts::{MAX_VIEWPORT_ZOOM, MIN_VIEWPORT_ZOOM};
use serde::{Deserialize, Serialize};

/// Coordinate in font design units (Cartesian, Y-up, integers/f64).
#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd, Serialize, Deserialize)]
#[repr(transparent)]
pub struct FontUnit(pub f64);

/// 2D point in font design space.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct FontPoint {
    pub x: FontUnit,
    pub y: FontUnit,
}

impl FontPoint {
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self {
            x: FontUnit(x),
            y: FontUnit(y),
        }
    }

    #[must_use]
    pub fn distance_to(&self, other: Self) -> f64 {
        let dx = self.x.0 - other.x.0;
        let dy = self.y.0 - other.y.0;
        dx.hypot(dy)
    }

    /// Rounds this font point to the nearest `1.0 UPM` integer grid (`TC-GRAFIA-015`).
    #[must_use]
    pub fn round_to_grid(self) -> Self {
        Self::new(self.x.0.round(), self.y.0.round())
    }

    /// Rounds this font point to a configurable UPM grid step (`grid_step_upm`; values `<= 0.0` preserve sub-unit coordinates).
    #[must_use]
    pub fn round_to_grid_step(self, grid_step_upm: f64) -> Self {
        if grid_step_upm <= 0.0 {
            self
        } else {
            Self::new(
                (self.x.0 / grid_step_upm).round() * grid_step_upm,
                (self.y.0 / grid_step_upm).round() * grid_step_upm,
            )
        }
    }
}

/// Coordinate on screen in logical density-independent pixels (Y-down, f32).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
#[repr(transparent)]
pub struct ScreenDp(pub f32);

/// 2D point on screen in viewport space.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScreenPoint {
    pub x: ScreenDp,
    pub y: ScreenDp,
}

impl ScreenPoint {
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Self {
        Self {
            x: ScreenDp(x),
            y: ScreenDp(y),
        }
    }

    #[must_use]
    pub fn distance_to(&self, other: Self) -> f32 {
        let dx = self.x.0 - other.x.0;
        let dy = self.y.0 - other.y.0;
        dx.hypot(dy)
    }
}

/// Affine viewport transformation between FontUnits and ScreenDp.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ViewportTransform {
    pub zoom: f32,
    pub pan_offset: ScreenPoint,
    pub upm: u16,
}

impl ViewportTransform {
    #[must_use]
    pub fn new(zoom: f32, pan_offset: ScreenPoint, upm: u16) -> Self {
        let safe_zoom = if zoom.is_finite() {
            zoom.clamp(MIN_VIEWPORT_ZOOM, MAX_VIEWPORT_ZOOM)
        } else {
            1.0
        };
        let safe_pan = ScreenPoint::new(
            if pan_offset.x.0.is_finite() {
                pan_offset.x.0
            } else {
                0.0
            },
            if pan_offset.y.0.is_finite() {
                pan_offset.y.0
            } else {
                0.0
            },
        );
        Self {
            zoom: safe_zoom,
            pan_offset: safe_pan,
            upm: upm.max(1),
        }
    }

    #[inline]
    fn sanitized_zoom_and_pan(&self) -> (f32, f32, f32) {
        let z = if self.zoom.is_finite() && self.zoom > 0.0 {
            self.zoom.clamp(MIN_VIEWPORT_ZOOM, MAX_VIEWPORT_ZOOM)
        } else {
            1.0
        };
        let px = if self.pan_offset.x.0.is_finite() {
            self.pan_offset.x.0
        } else {
            0.0
        };
        let py = if self.pan_offset.y.0.is_finite() {
            self.pan_offset.y.0
        } else {
            0.0
        };
        (z, px, py)
    }

    /// Returns a copy of this viewport transform shifted horizontally by `origin_x_upm` in UPM.
    #[must_use]
    pub fn with_origin_x_upm(self, origin_x_upm: f64) -> Self {
        let (z, px, py) = self.sanitized_zoom_and_pan();
        let dx = if origin_x_upm.is_finite() {
            origin_x_upm as f32 * z
        } else {
            0.0
        };
        let new_px = if (px + dx).is_finite() { px + dx } else { px };
        Self {
            zoom: z,
            pan_offset: ScreenPoint::new(new_px, py),
            upm: self.upm.max(1),
        }
    }

    /// Converts a point in font design space to screen viewport coordinates.
    #[must_use]
    pub fn to_screen(&self, pt: FontPoint) -> ScreenPoint {
        let (z, px, py) = self.sanitized_zoom_and_pan();
        let fx = if pt.x.0.is_finite() {
            pt.x.0 as f32
        } else {
            0.0
        };
        let fy = if pt.y.0.is_finite() {
            pt.y.0 as f32
        } else {
            0.0
        };
        let sx = (fx * z) + px;
        let sy = py - (fy * z);
        ScreenPoint::new(
            if sx.is_finite() { sx } else { px },
            if sy.is_finite() { sy } else { py },
        )
    }

    /// Converts a point on the screen viewport back to font design coordinates.
    #[must_use]
    pub fn to_font(&self, pt: ScreenPoint) -> FontPoint {
        let (z, px, py) = self.sanitized_zoom_and_pan();
        if !pt.x.0.is_finite() || !pt.y.0.is_finite() {
            return FontPoint::new(0.0, 0.0);
        }
        let fx = f64::from((pt.x.0 - px) / z);
        let fy = f64::from((py - pt.y.0) / z);
        FontPoint::new(
            if fx.is_finite() { fx } else { 0.0 },
            if fy.is_finite() { fy } else { 0.0 },
        )
    }

    /// Zooms the viewport by `factor` while keeping `cursor_scr` pinned to the same font coordinate.
    pub fn zoom_at_cursor(&mut self, cursor_scr: ScreenPoint, factor: f32) {
        let (z, px, py) = self.sanitized_zoom_and_pan();
        self.zoom = z;
        self.pan_offset = ScreenPoint::new(px, py);
        if !factor.is_finite()
            || factor <= 0.0
            || !cursor_scr.x.0.is_finite()
            || !cursor_scr.y.0.is_finite()
        {
            return;
        }
        let anchor_font = self.to_font(cursor_scr);
        self.zoom = (self.zoom * factor).clamp(MIN_VIEWPORT_ZOOM, MAX_VIEWPORT_ZOOM);
        let pan_x = cursor_scr.x.0 - (anchor_font.x.0 as f32 * self.zoom);
        let pan_y = cursor_scr.y.0 + (anchor_font.y.0 as f32 * self.zoom);
        if pan_x.is_finite() && pan_y.is_finite() {
            self.pan_offset = ScreenPoint::new(pan_x, pan_y);
        }
    }
}
