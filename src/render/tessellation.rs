//! GPU triangle mesh tessellation via `lyon_tessellation` (STD-ARCH, SPEC-002 §2.1 & §5.2).
//!
//! Provides Non-Zero Winding (`FillRule::NonZero`) fill tessellation for multi-contour compound glyphs with counter-holes.

use crate::core::math_consts::{
    FEATHER_MITER_MIN_COS, FEATHER_SKIRT_WIDTH_DP, LYON_FILL_TESSELLATION_TOLERANCE_DP,
};
use crate::core::{FontPoint, Node, ViewportTransform};
use egui::epaint::{Vertex, WHITE_UV};
use egui::{pos2, Mesh};
use lyon_tessellation::math::point as lyon_point;
use lyon_tessellation::path::Path as LyonPath;
use lyon_tessellation::{
    BuffersBuilder, FillOptions, FillRule, FillTessellator, FillVertex, FillVertexConstructor,
    VertexBuffers,
};

/// Vertex constructor mapping Lyon tessellated points to `egui::epaint::Vertex`.
struct EguiFillVertexCtor(egui::Color32);

impl FillVertexConstructor<Vertex> for EguiFillVertexCtor {
    fn new_vertex(&mut self, vertex: FillVertex) -> Vertex {
        let p = vertex.position();
        Vertex {
            pos: pos2(p.x, p.y),
            uv: WHITE_UV,
            color: self.0,
        }
    }
}

fn project_bezpath_to_screen(bez: &kurbo::BezPath, vp: &ViewportTransform) -> kurbo::BezPath {
    let pt = |p: kurbo::Point| {
        let s = vp.to_screen(FontPoint::new(p.x, p.y));
        (f64::from(s.x.0), f64::from(s.y.0))
    };
    let mut out = kurbo::BezPath::new();
    for el in bez.elements() {
        match *el {
            kurbo::PathEl::MoveTo(p) => out.move_to(pt(p)),
            kurbo::PathEl::LineTo(p) => out.line_to(pt(p)),
            kurbo::PathEl::QuadTo(q1, p2) => out.quad_to(pt(q1), pt(p2)),
            kurbo::PathEl::CurveTo(q1, q2, p3) => out.curve_to(pt(q1), pt(q2), pt(p3)),
            kurbo::PathEl::ClosePath => out.close_path(),
        }
    }
    out
}

fn tessellate_node_slices_nonzero<'a, I>(
    contours: I,
    viewport: &ViewportTransform,
    fill_color: egui::Color32,
) -> egui::Mesh
where
    I: IntoIterator<Item = (&'a [Node], bool)>,
{
    let mut compound_screen = kurbo::BezPath::new();
    for (contour, is_closed) in contours {
        if is_closed && contour.len() >= 2 {
            let bez = crate::render::canvas_render_cache::cached_contour_bezpath(contour, true);
            for el in project_bezpath_to_screen(&bez, viewport).elements() {
                compound_screen.push(*el);
            }
        }
    }
    tessellate_bez_path_nonzero(&compound_screen, egui::Pos2::ZERO, fill_color)
}

/// Tessellates closed glyph contours into an `egui::Mesh` using `FillRule::NonZero` (`SPEC-002 §5.2`).
///
/// Open contours (`closed_flags[i] == false`) are excluded from the filled silhouette, matching
/// `GlyphLayer::completeBezierPath`. Inner counter-holes with opposite winding direction (`CW` inside `CCW`)
/// are naturally subtracted by the topological Non-Zero winding rule, while same-winding contours fill solid.
#[must_use]
pub fn tessellate_closed_contours_nonzero(
    contours: &[Vec<Node>],
    closed_flags: &[bool],
    viewport: &ViewportTransform,
    fill_color: egui::Color32,
) -> egui::Mesh {
    let iter = contours.iter().enumerate().map(|(c_idx, contour)| {
        let is_closed = closed_flags.get(c_idx).copied().unwrap_or(true);
        (contour.as_slice(), is_closed)
    });
    tessellate_node_slices_nonzero(iter, viewport, fill_color)
}

/// Tessellates a slice of `GlyphContour` directly into an `egui::Mesh` using `FillRule::NonZero`
/// without heap-cloning `Vec<Node>` buffers (`SPEC-008`).
#[must_use]
pub fn tessellate_glyph_contours_nonzero(
    contours: &[crate::core::GlyphContour],
    viewport: &ViewportTransform,
    fill_color: egui::Color32,
) -> egui::Mesh {
    let iter = contours
        .iter()
        .filter(|c| c.visible)
        .map(|c| (c.nodes.as_slice(), c.closed));
    tessellate_node_slices_nonzero(iter, viewport, fill_color)
}

/// Tessellates multiple closed glyph contours into an `egui::Mesh` using `FillRule::NonZero` (`SPEC-002 §5.2`).
#[must_use]
pub fn tessellate_contours_nonzero(
    contours: &[Vec<Node>],
    viewport: &ViewportTransform,
    fill_color: egui::Color32,
) -> egui::Mesh {
    let all_closed = vec![true; contours.len()];
    tessellate_closed_contours_nonzero(contours, &all_closed, viewport, fill_color)
}

/// Backwards-compatible alias for [`tessellate_contours_nonzero`].
#[must_use]
pub fn tessellate_contours_even_odd(
    contours: &[Vec<Node>],
    viewport: &ViewportTransform,
    fill_color: egui::Color32,
) -> egui::Mesh {
    tessellate_contours_nonzero(contours, viewport, fill_color)
}

/// Tessellates a closed `kurbo::BezPath` translated by `offset` into an `egui::Mesh` using `FillRule::NonZero`.
#[must_use]
pub fn tessellate_bez_path_nonzero(
    path: &kurbo::BezPath,
    offset: egui::Pos2,
    fill_color: egui::Color32,
) -> egui::Mesh {
    let mut mesh = Mesh::default();
    let mut builder = LyonPath::builder();
    let mut in_subpath = false;
    let mut has_geometry = false;
    let to_pt = |p: kurbo::Point| lyon_point(offset.x + p.x as f32, offset.y + p.y as f32);

    for el in path.elements() {
        match *el {
            kurbo::PathEl::MoveTo(p) => {
                if in_subpath {
                    builder.end(true);
                }
                builder.begin(to_pt(p));
                in_subpath = true;
            }
            kurbo::PathEl::LineTo(p) => {
                if in_subpath {
                    builder.line_to(to_pt(p));
                    has_geometry = true;
                }
            }
            kurbo::PathEl::QuadTo(p1, p2) => {
                if in_subpath {
                    builder.quadratic_bezier_to(to_pt(p1), to_pt(p2));
                    has_geometry = true;
                }
            }
            kurbo::PathEl::CurveTo(p1, p2, p3) => {
                if in_subpath {
                    builder.cubic_bezier_to(to_pt(p1), to_pt(p2), to_pt(p3));
                    has_geometry = true;
                }
            }
            kurbo::PathEl::ClosePath => {
                if in_subpath {
                    builder.end(true);
                    in_subpath = false;
                }
            }
        }
    }
    if in_subpath {
        builder.end(true);
    }
    if !has_geometry {
        return mesh;
    }

    let lyon_path = builder.build();
    let mut buffers: VertexBuffers<Vertex, u32> = VertexBuffers::new();
    let mut tessellator = FillTessellator::new();
    let options = FillOptions::default()
        .with_fill_rule(FillRule::NonZero)
        .with_tolerance(LYON_FILL_TESSELLATION_TOLERANCE_DP);
    if tessellator
        .tessellate_path(
            &lyon_path,
            &options,
            &mut BuffersBuilder::new(&mut buffers, EguiFillVertexCtor(fill_color)),
        )
        .is_ok()
    {
        mesh.vertices = buffers.vertices;
        mesh.indices = buffers.indices;
        append_bez_path_feather_skirt(&mut mesh, path, offset, fill_color);
    }
    mesh
}

fn append_ring_feather_skirt(
    mesh: &mut egui::Mesh,
    ring: &[egui::Pos2],
    fill_color: egui::Color32,
) {
    let mut pts: Vec<egui::Pos2> = Vec::with_capacity(ring.len());
    for &p in ring {
        if pts.last().is_none_or(|last| (*last - p).length_sq() > 1e-3) {
            pts.push(p);
        }
    }
    if pts.len() >= 2
        && pts
            .last()
            .is_some_and(|last| (pts[0] - *last).length_sq() <= 1e-3)
    {
        pts.pop();
    }
    let n = pts.len();
    if n < 3 {
        return;
    }
    let mut area2 = 0.0_f32;
    for i in 0..n {
        let p0 = pts[i];
        let p1 = pts[(i + 1) % n];
        area2 += p0.x * p1.y - p1.x * p0.y;
    }
    let sign = if area2 >= 0.0 { 1.0_f32 } else { -1.0_f32 };
    let mut edge_normals = Vec::with_capacity(n);
    for i in 0..n {
        let d = pts[(i + 1) % n] - pts[i];
        let len = d.length().max(1e-5);
        let dir = d / len;
        edge_normals.push(egui::vec2(dir.y * sign, -dir.x * sign));
    }
    let base_idx = mesh.vertices.len() as u32;
    for i in 0..n {
        let n_prev = edge_normals[(i + n - 1) % n];
        let n_curr = edge_normals[i];
        let sum = n_prev + n_curr;
        let sum_len = sum.length();
        let miter = if sum_len > 1e-3 {
            let unit = sum / sum_len;
            let cos_half = unit.dot(n_curr).max(FEATHER_MITER_MIN_COS);
            unit * (FEATHER_SKIRT_WIDTH_DP / cos_half)
        } else {
            n_curr * FEATHER_SKIRT_WIDTH_DP
        };
        let p_in = pts[i];
        let p_out = p_in + miter;
        mesh.vertices.push(Vertex {
            pos: p_in,
            uv: WHITE_UV,
            color: fill_color.gamma_multiply(0.5),
        });
        mesh.vertices.push(Vertex {
            pos: p_out,
            uv: WHITE_UV,
            color: egui::Color32::TRANSPARENT,
        });
    }
    for i in 0..n {
        let next = (i + 1) % n;
        let in0 = base_idx + (i as u32) * 2;
        let out0 = in0 + 1;
        let in1 = base_idx + (next as u32) * 2;
        let out1 = in1 + 1;
        mesh.indices
            .extend_from_slice(&[in0, out0, out1, in0, out1, in1]);
    }
}

fn append_bez_path_feather_skirt(
    mesh: &mut egui::Mesh,
    path: &kurbo::BezPath,
    offset: egui::Pos2,
    fill_color: egui::Color32,
) {
    let mut ring: Vec<egui::Pos2> = Vec::new();
    kurbo::flatten(
        path.iter(),
        f64::from(LYON_FILL_TESSELLATION_TOLERANCE_DP),
        |el| match el {
            kurbo::PathEl::MoveTo(p) => {
                if ring.len() >= 3 {
                    append_ring_feather_skirt(mesh, &ring, fill_color);
                }
                ring.clear();
                ring.push(pos2(offset.x + p.x as f32, offset.y + p.y as f32));
            }
            kurbo::PathEl::LineTo(p) => {
                ring.push(pos2(offset.x + p.x as f32, offset.y + p.y as f32));
            }
            kurbo::PathEl::ClosePath => {
                if ring.len() >= 3 {
                    append_ring_feather_skirt(mesh, &ring, fill_color);
                }
                ring.clear();
            }
            _ => {}
        },
    );
    if ring.len() >= 3 {
        append_ring_feather_skirt(mesh, &ring, fill_color);
    }
}

/// Returns `true` if the closed polyline `points` is strictly convex with respect to both edge turns and fan origin.
#[must_use]
pub fn is_polygon_convex(points: &[egui::Pos2]) -> bool {
    let mut clean: Vec<egui::Pos2> = Vec::with_capacity(points.len());
    for &p in points {
        if clean
            .last()
            .is_none_or(|last| (*last - p).length_sq() > 0.5)
        {
            clean.push(p);
        }
    }
    if clean.len() >= 2
        && clean
            .last()
            .is_some_and(|last| (clean[0] - *last).length_sq() <= 0.5)
    {
        clean.pop();
    }
    let n = clean.len();
    if n < 3 {
        return true;
    }
    let p0 = clean[0];
    let mut fan_pos = false;
    let mut fan_neg = false;
    for i in 2..n {
        let u = clean[i - 1] - p0;
        let v = clean[i] - p0;
        let fan_cross = u.x * v.y - u.y * v.x;
        if fan_cross > 0.5 {
            fan_pos = true;
        } else if fan_cross < -0.5 {
            fan_neg = true;
        }
        if fan_pos && fan_neg {
            return false;
        }
    }
    let mut turn_pos = false;
    let mut turn_neg = false;
    for i in 0..n {
        let u = clean[(i + 1) % n] - clean[i];
        let v = clean[(i + 2) % n] - clean[(i + 1) % n];
        let cross = u.x * v.y - u.y * v.x;
        if cross > 0.0 {
            turn_pos = true;
        } else if cross < 0.0 {
            turn_neg = true;
        }
        if turn_pos && turn_neg {
            return false;
        }
    }
    true
}
