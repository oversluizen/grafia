//! 120Hz Production Performance Benchmarks for `grafia` (`SPEC-019` Fase 15 `M15.3`).
//! Measures worst-case frame budgets (`< 8.33 ms` at 120Hz) for tessellation, `COLRv1` rasterization,
//! boolean overlap removal, Sauvola auto-trace, and `vitrea` Liquid Glass rendering.

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use grafia::adapters::rasterize_canvas_subregion;
use grafia::core::{
    remove_overlap_in_contours, trace_background_image, AutoTraceConfig, AutoTraceThresholdMode,
    CanvasColorSublayer, ColorLayerPaint, ContourId, FontPoint, GlyphContour, GradientSpread,
    GradientStop, LiquidGlassRenderConfig, Node, NodeId, NodeType, ScreenPoint, ViewportTransform,
};
use grafia::render::{rasterize_liquid_glass_rgba, tessellate_closed_contours_nonzero};
use grafia::tokens::{CanvasBackgroundImage, GrafiaTheme};
use grafia::GrafiaCanvasState;

fn build_400_node_glyph_contours() -> (Vec<Vec<Node>>, Vec<bool>) {
    let mut contours = Vec::with_capacity(4);
    let mut next_id = 1_u64;
    for ring in 0..4 {
        let r = 100.0 + f64::from(ring) * 80.0;
        let mut nodes = Vec::with_capacity(100);
        for i in 0..100 {
            let a = (f64::from(i) / 100.0) * std::f64::consts::TAU;
            nodes.push(Node::new(
                NodeId(next_id),
                350.0 + r * a.cos(),
                350.0 + r * a.sin(),
                NodeType::Corner,
            ));
            next_id += 1;
        }
        contours.push(nodes);
    }
    (contours, vec![true; 4])
}

fn bench_tessellate_and_colrv1(c: &mut Criterion) {
    let (contours_400, closed_400) = build_400_node_glyph_contours();
    let vp = ViewportTransform::new(0.8, ScreenPoint::new(120.0, 620.0), 1000);
    let fill_col = egui::Color32::from_rgb(20, 20, 24);
    c.bench_function("tessellate_400_node_glyph_nonzero", |b| {
        b.iter(|| {
            let mesh = tessellate_closed_contours_nonzero(
                black_box(&contours_400),
                black_box(&closed_400),
                black_box(&vp),
                fill_col,
            );
            black_box(mesh.vertices.len())
        });
    });

    let theme = GrafiaTheme::sonoma_default();
    let mut state = GrafiaCanvasState::init_glyph_a();
    state.fit_viewport_to_glyph(800.0, 600.0);
    let grad_sub = CanvasColorSublayer {
        id: 1,
        name: "ColrV1Grad".into(),
        contours: state.glyph.contours.clone(),
        paint: ColorLayerPaint::LinearGradient {
            p0: FontPoint::new(0.0, 0.0),
            p1: FontPoint::new(600.0, 700.0),
            stops: vec![
                GradientStop::new(0.0, [40, 120, 255, 255]),
                GradientStop::new(1.0, [240, 80, 160, 255]),
            ],
            spread: GradientSpread::Pad,
        },
        opacity: 0.9,
        visible: true,
        locked: false,
    };
    state.set_color_sublayers(vec![grad_sub]);
    c.bench_function("rasterize_colrv1_canvas_800x600", |b| {
        b.iter(|| {
            let pix = rasterize_canvas_subregion(black_box(&state), black_box(&theme), 800, 600);
            black_box(pix.data().len())
        });
    });
}

fn bench_boolean_autotrace_and_glass(c: &mut Criterion) {
    let overlap_pair = vec![
        vec![
            Node::new(NodeId(1), 50.0, 50.0, NodeType::Corner),
            Node::new(NodeId(2), 350.0, 50.0, NodeType::Corner),
            Node::new(NodeId(3), 350.0, 350.0, NodeType::Corner),
            Node::new(NodeId(4), 50.0, 350.0, NodeType::Corner),
        ],
        vec![
            Node::new(NodeId(5), 200.0, 200.0, NodeType::Corner),
            Node::new(NodeId(6), 500.0, 200.0, NodeType::Corner),
            Node::new(NodeId(7), 500.0, 500.0, NodeType::Corner),
            Node::new(NodeId(8), 200.0, 500.0, NodeType::Corner),
        ],
    ];
    c.bench_function("remove_overlap_compound_glyph", |b| {
        b.iter(|| {
            let mut cs = overlap_pair.clone();
            let mut cf = vec![true, true];
            let mut nid = 100_u64;
            let changed = remove_overlap_in_contours(&mut cs, &mut cf, &[], &mut nid);
            black_box((changed, cs.len()))
        });
    });

    let mut rgba = vec![245_u8; 128 * 128 * 4];
    for y in 24..104 {
        for x in 32..96 {
            let idx = (y * 128 + x) * 4;
            rgba[idx..idx + 4].copy_from_slice(&[20, 20, 24, 255]);
        }
    }
    let bg = CanvasBackgroundImage::new(rgba, 128, 128);
    let trace_cfg = AutoTraceConfig {
        threshold_mode: AutoTraceThresholdMode::AdaptiveLocal {
            window_radius_px: 12,
            bias_k: 0.2,
        },
        ..Default::default()
    };
    c.bench_function("autotrace_sauvola_128x128", |b| {
        b.iter(|| black_box(trace_background_image(black_box(&bg), black_box(&trace_cfg)).len()));
    });

    let glass_contour = GlyphContour::new(ContourId(0), overlap_pair[0].clone());
    let glass_cfg = LiquidGlassRenderConfig::default();
    let glass_vp = ViewportTransform::new(0.4, ScreenPoint::new(20.0, 220.0), 1000);
    c.bench_function("liquid_glass_raster_256x256", |b| {
        b.iter(|| {
            black_box(
                rasterize_liquid_glass_rgba(
                    black_box(std::slice::from_ref(&glass_contour)),
                    black_box(&glass_cfg),
                    black_box(&glass_vp),
                    None,
                    false,
                    256,
                    256,
                )
                .len(),
            )
        });
    });
}

criterion_group!(
    benches,
    bench_tessellate_and_colrv1,
    bench_boolean_autotrace_and_glass
);
criterion_main!(benches);
