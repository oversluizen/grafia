//! Pass 2 & Pass 4 `tiny-skia` pixmap rendering and colored thumbnail projection for
//! `CanvasColorSublayer` (`SPEC-010 §2.1`).

use crate::adapters::state::GrafiaCanvasState;
use crate::core::math_consts::{
    BYTE_MAX_F64, MIN_VIEWPORT_ZOOM, THUMBNAIL_MIN_SPAN_UPM, THUMBNAIL_PADDING_FRAC,
};
use crate::core::{
    contour_to_bezpath_with_splines, evaluate_color_layer_paint_at_upm, porter_duff_src_over,
    CanvasColorSublayer, ColorLayerPaint, FontPoint, GlyphContour, ScreenPoint, ViewportTransform,
};
use crate::render::shared_geom::{gradient_overlay_radii_dp, project_gradient_handles_screen};
use crate::render::ts_primitives::{ts_fill_circle, ts_stroke_circle, ts_stroke_line};
use crate::tokens::trace_and_band_tokens::{gradient_handle_ring_color32, rgba_u8_to_color32};
use crate::tokens::{AppearanceMode, GrafiaTheme};
use kurbo::PathEl;
use tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};

#[rustfmt::skip]
fn build_contours_ts_path(contours: &[GlyphContour], vp: &ViewportTransform) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    let sc = |p: kurbo::Point| vp.to_screen(FontPoint::new(p.x, p.y));
    for gc in contours {
        if !gc.visible || gc.nodes.len() < 2 { continue; }
        let bez = contour_to_bezpath_with_splines(&gc.nodes, gc.closed, 0.0, &[]);
        for el in bez.elements() {
            match *el {
                PathEl::MoveTo(p) => pb.move_to(sc(p).x.0, sc(p).y.0),
                PathEl::LineTo(p) => pb.line_to(sc(p).x.0, sc(p).y.0),
                PathEl::QuadTo(p1, p2) => pb.quad_to(sc(p1).x.0, sc(p1).y.0, sc(p2).x.0, sc(p2).y.0),
                PathEl::CurveTo(p1, p2, p3) => pb.cubic_to(sc(p1).x.0, sc(p1).y.0, sc(p2).x.0, sc(p2).y.0, sc(p3).x.0, sc(p3).y.0),
                PathEl::ClosePath => pb.close(),
            }
        }
    }
    pb.finish()
}

fn rasterize_contours_coverage_mask(
    contours: &[GlyphContour],
    vp: &ViewportTransform,
    width: u32,
    height: u32,
) -> Option<(Vec<u8>, [u32; 4])> {
    let (w, h) = (width.max(1), height.max(1));
    let mut mask_pix = Pixmap::new(w, h)?;
    let path = build_contours_ts_path(contours, vp)?;
    let b = path.bounds();
    let pad = 2.0_f32;
    let x0 = ((b.left() - pad).floor().max(0.0) as u32).min(w);
    let y0 = ((b.top() - pad).floor().max(0.0) as u32).min(h);
    let x1 = ((b.right() + pad).ceil().max(0.0) as u32).min(w);
    let y1 = ((b.bottom() + pad).ceil().max(0.0) as u32).min(h);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let mut paint = Paint::default();
    paint.set_color_rgba8(255, 255, 255, 255);
    paint.anti_alias = true;
    if contours.iter().any(|c| c.visible && c.closed) {
        mask_pix.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
    if contours
        .iter()
        .any(|c| c.visible && !c.closed && c.nodes.len() >= 2)
    {
        let stroke = tiny_skia::Stroke {
            width: 2.0,
            ..Default::default()
        };
        mask_pix.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
    let alpha_buf = mask_pix
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|px| px[3])
        .collect();
    Some((alpha_buf, [x0, y0, x1, y1]))
}

/// Rasterizes `sublayers` into an unmultiplied RGBA buffer of size `width * height * 4`.
#[must_use]
pub fn rasterize_color_sublayers_rgba(
    sublayers: &[CanvasColorSublayer],
    vp: &ViewportTransform,
    width: u32,
    height: u32,
) -> Vec<u8> {
    rasterize_color_sublayers_rgba_with_bbox(sublayers, vp, width, height).0
}

fn rasterize_color_sublayers_rgba_with_bbox(
    sublayers: &[CanvasColorSublayer],
    vp: &ViewportTransform,
    width: u32,
    height: u32,
) -> (Vec<u8>, Option<[u32; 4]>) {
    let w = width.max(1);
    let h = height.max(1);
    let mut out = vec![0_u8; (w * h * 4) as usize];
    let mut clip_mask: Option<Vec<u8>> = None;
    let mut union_bbox: Option<[u32; 4]> = None;

    for sub in sublayers {
        if !sub.visible || sub.contours.is_empty() {
            continue;
        }
        let Some((cov, bbox)) = rasterize_contours_coverage_mask(&sub.contours, vp, w, h) else {
            continue;
        };
        if matches!(sub.paint, ColorLayerPaint::ClippingMask) {
            if let Some(ref mut existing) = clip_mask {
                for (c, &m) in existing.iter_mut().zip(cov.iter()) {
                    *c = ((u16::from(*c) * u16::from(m)) / 255) as u8;
                }
            } else {
                clip_mask = Some(cov);
            }
            continue;
        }
        union_bbox = Some(match union_bbox {
            Some([ux0, uy0, ux1, uy1]) => [
                ux0.min(bbox[0]),
                uy0.min(bbox[1]),
                ux1.max(bbox[2]),
                uy1.max(bbox[3]),
            ],
            None => bbox,
        });
        composite_sublayer_into_rgba(&mut out, &cov, clip_mask.as_deref(), sub, vp, w, bbox);
    }
    (out, union_bbox)
}

fn composite_sublayer_into_rgba(
    out: &mut [u8],
    cov: &[u8],
    clip_mask: Option<&[u8]>,
    sub: &CanvasColorSublayer,
    vp: &ViewportTransform,
    w: u32,
    bbox: [u32; 4],
) {
    let [x0, y0, x1, y1] = bbox;
    let op = if sub.opacity.is_finite() {
        f64::from(sub.opacity.clamp(0.0, 1.0))
    } else {
        0.0
    };
    if let ColorLayerPaint::Solid { rgba } = sub.paint {
        let base_a = f64::from(rgba[3]) * op;
        if base_a <= 0.0 {
            return;
        }
        for py in y0..y1 {
            let row_off = (py * w) as usize;
            for px in x0..x1 {
                let p_idx = row_off + (px as usize);
                let raw_cov = cov[p_idx];
                if raw_cov == 0 {
                    continue;
                }
                let clip_a = clip_mask.map_or(255_u8, |cm| cm[p_idx]);
                if clip_a == 0 {
                    continue;
                }
                let eff_cov =
                    (f64::from(raw_cov) * f64::from(clip_a)) / (BYTE_MAX_F64 * BYTE_MAX_F64);
                let sa = (base_a * eff_cov).round().clamp(0.0, BYTE_MAX_F64) as u8;
                if sa == 0 {
                    continue;
                }
                let base = p_idx * 4;
                let dst = [out[base], out[base + 1], out[base + 2], out[base + 3]];
                let blended = porter_duff_src_over([rgba[0], rgba[1], rgba[2], sa], dst);
                out[base..base + 4].copy_from_slice(&blended);
            }
        }
        return;
    }
    for py in y0..y1 {
        let sy = (py as f32) + 0.5;
        let row_off = (py * w) as usize;
        for px in x0..x1 {
            let p_idx = row_off + (px as usize);
            let raw_cov = cov[p_idx];
            if raw_cov == 0 {
                continue;
            }
            let clip_a = clip_mask.map_or(255_u8, |cm| cm[p_idx]);
            if clip_a == 0 {
                continue;
            }
            let eff_cov = (f64::from(raw_cov) * f64::from(clip_a)) / (BYTE_MAX_F64 * BYTE_MAX_F64);
            let sx = (px as f32) + 0.5;
            let pt_upm = vp.to_font(ScreenPoint::new(sx, sy));
            let mut src = evaluate_color_layer_paint_at_upm(&sub.paint, pt_upm, sub.opacity);
            src[3] = (f64::from(src[3]) * eff_cov)
                .round()
                .clamp(0.0, BYTE_MAX_F64) as u8;
            if src[3] == 0 {
                continue;
            }
            let base = p_idx * 4;
            let dst = [out[base], out[base + 1], out[base + 2], out[base + 3]];
            let blended = porter_duff_src_over(src, dst);
            out[base..base + 4].copy_from_slice(&blended);
        }
    }
}

/// Blends visible `state.color_sublayers` onto `pixmap` during Pass 2 (`SPEC-010 §2.1`, `SPEC-016 §4.2`).
pub fn paint_color_layers_pixmap_pass(pixmap: &mut Pixmap, state: &GrafiaCanvasState) {
    if state.color_sublayers.is_empty() {
        return;
    }
    let vp = state.active_slot_viewport();
    let (w, h) = (pixmap.width(), pixmap.height());
    let eval_subs = state.evaluate_active_color_sublayers();
    let (overlay_rgba, bbox_opt) = rasterize_color_sublayers_rgba_with_bbox(&eval_subs, &vp, w, h);
    if let Some(bbox) = bbox_opt {
        blend_unmultiplied_rgba_onto_pixmap_bbox(pixmap, &overlay_rgba, bbox);
    }
}

pub(crate) fn blend_unmultiplied_rgba_onto_pixmap(pixmap: &mut Pixmap, overlay_rgba: &[u8]) {
    let (w, h) = (pixmap.width(), pixmap.height());
    blend_unmultiplied_rgba_onto_pixmap_bbox(pixmap, overlay_rgba, [0, 0, w, h]);
}

pub(crate) fn blend_unmultiplied_rgba_onto_pixmap_bbox(
    pixmap: &mut Pixmap,
    overlay_rgba: &[u8],
    [x0, y0, x1, y1]: [u32; 4],
) {
    let w = pixmap.width() as usize;
    let data = pixmap.data_mut();
    for py in (y0 as usize)..(y1 as usize) {
        let row_start = (py * w + (x0 as usize)) * 4;
        let row_end = (py * w + (x1 as usize)) * 4;
        let (Some(dst_slice), Some(src_slice)) = (
            data.get_mut(row_start..row_end),
            overlay_rgba.get(row_start..row_end),
        ) else {
            continue;
        };
        for (dst_pm, src) in dst_slice
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(src_slice.as_chunks::<4>().0.iter())
        {
            if src[3] == 0 {
                continue;
            }
            let sa = f64::from(src[3]) / BYTE_MAX_F64;
            let inv_sa = 1.0 - sa;
            for c in 0..3 {
                dst_pm[c] = (f64::from(src[c]) * sa + f64::from(dst_pm[c]) * inv_sa)
                    .round()
                    .clamp(0.0, BYTE_MAX_F64) as u8;
            }
            dst_pm[3] = (f64::from(src[3]) + f64::from(dst_pm[3]) * inv_sa)
                .round()
                .clamp(0.0, BYTE_MAX_F64) as u8;
        }
    }
}

/// Paints interactive gradient handles in `tiny-skia` Pass 4 when a color sublayer is selected.
pub fn paint_color_layer_handles_pixmap_pass(
    pixmap: &mut Pixmap,
    state: &GrafiaCanvasState,
    theme: &GrafiaTheme,
) {
    let Some(sub_idx) = state.drag_transients.selected_color_sublayer else {
        return;
    };
    let Some(sub) = state.color_sublayers.get(sub_idx) else {
        return;
    };
    if !sub.visible || sub.locked {
        return;
    }
    let sel_stop = state
        .drag_transients
        .selected_gradient_stop
        .and_then(|(s, idx)| (s == sub_idx).then_some(idx));
    let vp = state.active_slot_viewport();
    let Some(proj) = project_gradient_handles_screen(&sub.paint, sel_stop, &vp) else {
        return;
    };
    let ring_col = gradient_handle_ring_color32(theme.is_dark());
    let (end_r, stop_r, sel_stop_r, line_w) = gradient_overlay_radii_dp();

    if let Some((c0_scr, r0_px)) = proj.radial_r0_scr {
        if r0_px > 0.5 {
            ts_stroke_circle(pixmap, c0_scr, r0_px, ring_col, 1.0);
        }
    }
    if let Some((c1_scr, r1_px)) = proj.radial_r1_scr {
        ts_stroke_circle(pixmap, c1_scr, r1_px, ring_col, 1.0);
    }
    ts_stroke_line(pixmap, proj.start_scr, proj.end_scr, ring_col, line_w);
    ts_stroke_circle(pixmap, proj.start_scr, end_r, ring_col, line_w);
    ts_stroke_circle(pixmap, proj.end_scr, end_r, ring_col, line_w);
    for (pt_scr, rgba, is_sel) in proj.stop_ticks {
        let r = if is_sel { sel_stop_r } else { stop_r };
        ts_fill_circle(pixmap, pt_scr, r, rgba_u8_to_color32(rgba));
        ts_stroke_circle(pixmap, pt_scr, r, ring_col, 1.0);
    }
}

/// Renders an unmultiplied RGBA thumbnail (`width * height * 4`) of `state` in `appearance` (`SPEC-010 §2.1`).
/// Falls back to monochrome Non-Zero Winding when `state.color_sublayers` is empty.
#[must_use]
pub fn render_colored_thumbnail(
    state: &GrafiaCanvasState,
    width: u32,
    height: u32,
    appearance: AppearanceMode,
) -> Vec<u8> {
    let w = width.max(1);
    let h = height.max(1);
    let is_dark = appearance == AppearanceMode::Dark;
    let theme = GrafiaTheme::for_appearance(appearance, is_dark);
    let bg = theme.canvas_background_color32().to_srgba_unmultiplied();
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..(w * h) {
        out.extend_from_slice(&[bg[0], bg[1], bg[2], 255]);
    }
    let vp = compute_thumbnail_viewport(state, w, h);
    let kinetic_active = state.icon_studio.kinetic.is_active();
    if !state.color_sublayers.is_empty() {
        let eval_subs = state.evaluate_active_color_sublayers();
        let col_rgba = rasterize_color_sublayers_rgba(&eval_subs, &vp, w, h);
        for (dst, src) in out
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(col_rgba.as_chunks::<4>().0.iter())
        {
            if src[3] > 0 {
                *dst = porter_duff_src_over(*src, *dst);
            }
        }
        return out;
    }
    let eval_contours = if kinetic_active {
        state
            .evaluate_active_kinetic_contours()
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    } else {
        state.evaluate_active_filled_preview_contours()
    };
    if let Some((cov, _)) = rasterize_contours_coverage_mask(&eval_contours, &vp, w, h) {
        let fg = theme.preview_canvas.fill_color32().to_srgba_unmultiplied();
        for (dst, &m) in out.as_chunks_mut::<4>().0.iter_mut().zip(cov.iter()) {
            if m > 0 {
                *dst =
                    porter_duff_src_over([fg[0], fg[1], fg[2], m], [dst[0], dst[1], dst[2], 255]);
            }
        }
    }
    out
}

#[rustfmt::skip]
fn compute_thumbnail_viewport(state: &GrafiaCanvasState, width: u32, height: u32) -> ViewportTransform {
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for n in state.glyph.contours.iter().chain(state.color_sublayers.iter().flat_map(|s| s.contours.iter())).flat_map(|gc| &gc.nodes) {
        (min_x, max_x, min_y, max_y) = (min_x.min(n.point.x.0), max_x.max(n.point.x.0), min_y.min(n.point.y.0), max_y.max(n.point.y.0));
    }
    if !min_x.is_finite() {
        (min_x, max_x, min_y, max_y) = (0.0, state.glyph.width.max(THUMBNAIL_MIN_SPAN_UPM), state.metrics.descender, state.metrics.ascender);
    }
    let (span_x, span_y, pad) = ((max_x - min_x).max(THUMBNAIL_MIN_SPAN_UPM), (max_y - min_y).max(THUMBNAIL_MIN_SPAN_UPM), 1.0 - 2.0 * THUMBNAIL_PADDING_FRAC);
    let zoom = (((f64::from(width) * pad) / span_x).min((f64::from(height) * pad) / span_y) as f32).max(MIN_VIEWPORT_ZOOM);
    let (cx, cy) = (0.5 * (min_x + max_x), 0.5 * (min_y + max_y));
    ViewportTransform { upm: state.viewport.upm.max(1), zoom, pan_offset: ScreenPoint::new(0.5 * (width as f32) - (cx as f32) * zoom, 0.5 * (height as f32) + (cy as f32) * zoom) }
}
