//! `SPEC-009 §2.3` On-canvas 1D ray-projected parametric `CanvasSmartHandle` geometry,
//! `[min_val, max_val]` clamping, `4.0 dp` default-value snapping, and hit-testing.

use crate::core::canvas_entities::CanvasSmartHandle;
use crate::core::math_consts::{
    HOBBY_MIN_CHORD_EPS, SMART_HANDLE_DEFAULT_SNAP_DP, SMART_HANDLE_HIT_RADIUS_DP,
    SMART_HANDLE_MIN_SCALE_EPS,
};
use crate::core::{CanvasComponent, FontPoint, ScreenPoint, ViewportTransform};

#[inline]
fn finite_or(v: f64, fallback: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

#[inline]
fn sanitized_bounds(handle: &CanvasSmartHandle) -> (f64, f64, f64, f64) {
    let a = finite_or(handle.min_val, 0.0);
    let b = finite_or(handle.max_val, a);
    let (lo, hi) = (a.min(b), a.max(b));
    let def = finite_or(handle.default_val, lo).clamp(lo, hi);
    let cur = finite_or(handle.current_val, def).clamp(lo, hi);
    (lo, hi, def, cur)
}

fn unit_dir(dir: (f64, f64)) -> (f64, f64) {
    if !dir.0.is_finite() || !dir.1.is_finite() {
        return (1.0, 0.0);
    }
    let len = dir.0.hypot(dir.1);
    if !len.is_finite() || len <= HOBBY_MIN_CHORD_EPS {
        (1.0, 0.0)
    } else {
        (dir.0 / len, dir.1 / len)
    }
}

fn value_to_point(handle: &CanvasSmartHandle, val: f64) -> FontPoint {
    let (lo, _, _, _) = sanitized_bounds(handle);
    let u = unit_dir(handle.direction_unit);
    let scale = finite_or(handle.scale_upm_per_unit, 0.0);
    let dist_upm = finite_or((finite_or(val, lo) - lo) * scale, 0.0);
    let ax = finite_or(handle.anchor_upm.x.0, 0.0);
    let ay = finite_or(handle.anchor_upm.y.0, 0.0);
    FontPoint::new(
        finite_or(ax + dist_upm * u.0, ax),
        finite_or(ay + dist_upm * u.1, ay),
    )
}

#[must_use]
pub fn smart_handle_upm_position(handle: &CanvasSmartHandle) -> FontPoint {
    let (_, _, _, cur) = sanitized_bounds(handle);
    value_to_point(handle, cur)
}

#[must_use]
pub fn smart_handle_track_endpoints_upm(
    handle: &CanvasSmartHandle,
) -> (FontPoint, FontPoint, FontPoint) {
    let (lo, hi, def, _) = sanitized_bounds(handle);
    (
        value_to_point(handle, lo),
        value_to_point(handle, def),
        value_to_point(handle, hi),
    )
}

#[must_use]
pub fn project_pointer_onto_smart_handle(
    handle: &CanvasSmartHandle,
    font_pt: FontPoint,
    viewport: &ViewportTransform,
) -> f64 {
    let (lo, hi, def_clamped, cur_clamped) = sanitized_bounds(handle);
    let scale = finite_or(handle.scale_upm_per_unit, 0.0);
    if scale.abs() <= SMART_HANDLE_MIN_SCALE_EPS
        || !font_pt.x.0.is_finite()
        || !font_pt.y.0.is_finite()
    {
        return cur_clamped;
    }
    let u = unit_dir(handle.direction_unit);
    let dx = font_pt.x.0 - finite_or(handle.anchor_upm.x.0, 0.0);
    let dy = font_pt.y.0 - finite_or(handle.anchor_upm.y.0, 0.0);
    let s_upm = dx * u.0 + dy * u.1;
    let raw_val = lo + s_upm / scale;
    if !raw_val.is_finite() {
        return cur_clamped;
    }
    let clamped = raw_val.clamp(lo, hi);
    let zoom = if viewport.zoom.is_finite() && viewport.zoom > 0.0 {
        f64::from(viewport.zoom)
    } else {
        1.0
    };
    let dist_to_def_dp = (clamped - def_clamped).abs() * scale.abs() * zoom;
    if dist_to_def_dp <= f64::from(SMART_HANDLE_DEFAULT_SNAP_DP) {
        def_clamped
    } else {
        clamped
    }
}

#[must_use]
pub fn hit_test_smart_handles(
    handles: &[CanvasSmartHandle],
    components: &[CanvasComponent],
    viewport: &ViewportTransform,
    cursor_scr: ScreenPoint,
) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (idx, h) in handles.iter().enumerate() {
        let is_active_comp = components
            .iter()
            .any(|c| c.id == h.component_id && c.selected && !c.locked);
        if !is_active_comp {
            continue;
        }
        let scr = viewport.to_screen(smart_handle_upm_position(h));
        let d = scr.distance_to(cursor_scr);
        if d <= SMART_HANDLE_HIT_RADIUS_DP && best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, idx));
        }
    }
    best.map(|(_, idx)| idx)
}
