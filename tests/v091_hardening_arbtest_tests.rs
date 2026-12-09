//! Normative Zero-Panic & `arbtest` Boundary Hardening Suite for `SPEC-014 §4` (`grafia v0.9.1`).
//! Verifies `TC-MATURITY-008` (`REQ-V091-HARDEN-001`): zero panics, bounded memory, and finite
//! outputs across `NaN`, `±Inf`, subnormal, `i64::MIN..=i64::MAX`, and degenerate inputs.

use arbtest::arbtest;
use grafia::{
    apply_gradient_handle_drag, apply_gradient_spread, bresenham_pixel_cells,
    compute_measurement_typographic_angle_deg, constrain_knife_endpoint,
    evaluate_color_layer_paint_at_upm, grid_fit_contour_nodes, grid_fit_coord_upm,
    pixel_cell_bounds_upm, project_pointer_onto_smart_handle, sample_gradient_stops,
    snap_to_pixel_cell, snap_vector_45_degrees, CanvasSmartHandle, ColorLayerPaint, ComponentId,
    FontPoint, GradientHandleKind, GradientSpread, GradientStop, GrafiaCanvasState,
    GrafiaCanvasWidget, GrafiaTheme, Node, NodeId, NodeType, PostScriptHint, PostScriptHintAxis,
    ScreenPoint, TrueTypeInstructionKind, TrueTypeRoundingGrid, TrueTypeVisualInstruction,
    ViewportTransform,
};

#[test]
fn tc_maturity_008a_viewport_bezier_and_color_non_finite_guards() {
    let nan_node = Node::new(NodeId(1), f64::NAN, f64::INFINITY, NodeType::Corner);
    assert!(nan_node.point.x.0.is_finite() && nan_node.point.y.0.is_finite());

    for &(dx, dy) in &[
        (f64::NAN, 10.0),
        (10.0, f64::NEG_INFINITY),
        (f64::MAX, f64::MAX),
    ] {
        let (sx, sy) = snap_vector_45_degrees(dx, dy);
        assert!(sx.is_finite() && sy.is_finite());
    }

    let mut bad_vp = ViewportTransform {
        zoom: f32::NAN,
        pan_offset: ScreenPoint::new(f32::NAN, f32::INFINITY),
        upm: 0,
    };
    let scr = bad_vp.to_screen(FontPoint::new(f64::NAN, f64::INFINITY));
    assert!(scr.x.0.is_finite() && scr.y.0.is_finite());
    let fnt = bad_vp.to_font(ScreenPoint::new(f32::NAN, f32::INFINITY));
    assert!(fnt.x.0.is_finite() && fnt.y.0.is_finite());
    bad_vp.zoom_at_cursor(ScreenPoint::new(f32::NAN, 100.0), f32::NAN);
    assert!(bad_vp.zoom.is_finite() && bad_vp.pan_offset.x.0.is_finite());

    let stop = GradientStop::new(f64::NAN, [255, 128, 64, 255]);
    assert!(stop.offset.is_finite());
    for spread in [
        GradientSpread::Pad,
        GradientSpread::Repeat,
        GradientSpread::Reflect,
    ] {
        assert!(apply_gradient_spread(f64::NAN, spread).is_finite());
        assert!(apply_gradient_spread(f64::INFINITY, spread).is_finite());
    }
    let stops = [stop, GradientStop::new(1.0, [0, 0, 0, 255])];
    let _rgba = sample_gradient_stops(&stops, f64::NAN);
    let mut paint = ColorLayerPaint::LinearGradient {
        p0: FontPoint::new(0.0, 0.0),
        p1: FontPoint::new(100.0, 100.0),
        stops: stops.to_vec(),
        spread: GradientSpread::Pad,
    };
    assert_eq!(
        evaluate_color_layer_paint_at_upm(&paint, FontPoint::new(f64::NAN, 0.0), 1.0),
        [0, 0, 0, 0]
    );
    assert!(!apply_gradient_handle_drag(
        &mut paint,
        GradientHandleKind::StartEndpoint,
        FontPoint::new(f64::NAN, 0.0),
    ));
}

#[test]
fn tc_maturity_008b_hinting_pixel_knife_and_smart_handle_guards() {
    let hint = PostScriptHint {
        id: 1,
        axis: PostScriptHintAxis::Horizontal,
        origin_upm: f64::NAN,
        width_upm: f64::INFINITY,
        is_ghost: false,
        top_ghost: false,
        start_node: None,
        end_node: None,
        selected: false,
    };
    let (lo, hi) = hint.span_upm();
    assert!(lo.is_finite() && hi.is_finite() && lo <= hi);
    assert!(!hint.telemetry_pill_label().is_empty());
    assert!(!hint.hit_test_upm(FontPoint::new(0.0, f64::NAN), f64::NAN));
    assert!(grid_fit_coord_upm(f64::NAN, 1000, 16, TrueTypeRoundingGrid::ToGrid).is_finite());

    let nan_node = Node::new(NodeId(1), f64::NAN, f64::INFINITY, NodeType::Corner);
    let fitted = grid_fit_contour_nodes(
        &[nan_node],
        1000,
        0,
        true,
        &[TrueTypeVisualInstruction {
            id: 1,
            kind: TrueTypeInstructionKind::Anchor,
            source_node: None,
            target_node: NodeId(1),
            ppem: 16,
            round_mode: TrueTypeRoundingGrid::ToGrid,
            stem_index: None,
            zone_index: None,
            delta_pixels: f64::INFINITY,
            x_axis: true,
            selected: false,
        }],
    );
    assert!(fitted[0].point.x.0.is_finite() && fitted[0].point.y.0.is_finite());

    let cells = bresenham_pixel_cells((i64::MIN, i64::MIN), (i64::MAX, i64::MAX));
    assert!(!cells.is_empty() && cells.len() <= 8192);
    assert_eq!(
        snap_to_pixel_cell(FontPoint::new(f64::NAN, 10.0), f64::NAN),
        (0, 0)
    );
    let (bx0, by0, bx1, by1) = pixel_cell_bounds_upm((i64::MAX, i64::MIN), f64::MAX);
    assert!(bx0.is_finite() && by0.is_finite() && bx1.is_finite() && by1.is_finite());

    let knife_end = constrain_knife_endpoint(
        FontPoint::new(f64::NAN, 0.0),
        FontPoint::new(50.0, 50.0),
        true,
    );
    assert!(knife_end.x.0.is_finite() && knife_end.y.0.is_finite());
    assert!(compute_measurement_typographic_angle_deg(
        FontPoint::new(f64::NAN, 0.0),
        FontPoint::new(100.0, 100.0),
    )
    .is_finite());

    let handle = CanvasSmartHandle {
        component_id: ComponentId(1),
        axis_id: "wght".to_owned(),
        axis_name: "Weight".to_owned(),
        anchor_upm: FontPoint::new(f64::NAN, 0.0),
        direction_unit: (f64::NAN, 0.0),
        scale_upm_per_unit: f64::NAN,
        min_val: f64::NAN,
        default_val: 0.0,
        max_val: -100.0,
        current_val: f64::INFINITY,
    };
    let clean_vp = ViewportTransform::new(1.0, ScreenPoint::new(0.0, 0.0), 1000);
    assert!(project_pointer_onto_smart_handle(
        &handle,
        FontPoint::new(f64::NAN, f64::INFINITY),
        &clean_vp,
    )
    .is_finite());
}

#[test]
fn tc_maturity_008c_arbtest_core_and_input_dispatcher_fuzz_gauntlet() {
    arbtest(|u| {
        let ax: f64 = u.arbitrary()?;
        let ay: f64 = u.arbitrary()?;
        let bx: f64 = u.arbitrary()?;
        let by: f64 = u.arbitrary()?;
        let t: f64 = u.arbitrary()?;
        let shift: bool = u.arbitrary()?;

        let (sx, sy) = snap_vector_45_degrees(ax, ay);
        assert!(sx.is_finite() && sy.is_finite());

        let vp = ViewportTransform {
            zoom: t as f32,
            pan_offset: ScreenPoint::new(ax as f32, ay as f32),
            upm: 1000,
        };
        let sp = vp.to_screen(FontPoint::new(ax, ay));
        assert!(sp.x.0.is_finite() && sp.y.0.is_finite());
        let fp = vp.to_font(sp);
        assert!(fp.x.0.is_finite() && fp.y.0.is_finite());

        let stops = [
            GradientStop::new(ax, [20, 40, 60, 255]),
            GradientStop::new(bx, [200, 220, 240, 255]),
        ];
        let _ = sample_gradient_stops(&stops, t);
        assert!(compute_measurement_typographic_angle_deg(
            FontPoint::new(ax, ay),
            FontPoint::new(bx, by)
        )
        .is_finite());
        let ke = constrain_knife_endpoint(FontPoint::new(ax, ay), FontPoint::new(bx, by), shift);
        assert!(ke.x.0.is_finite() && ke.y.0.is_finite());
        Ok(())
    })
    .budget_ms(200);

    let ctx = egui::Context::default();
    let theme = GrafiaTheme::sonoma_default();
    let mut state = GrafiaCanvasState::init_glyph_a();
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::Vec2::new(800.0, 600.0),
        )),
        events: vec![
            egui::Event::Zoom(f32::NAN),
            egui::Event::Zoom(-5.0),
            egui::Event::PointerMoved(egui::Pos2::new(f32::NAN, f32::INFINITY)),
            egui::Event::PointerButton {
                pos: egui::Pos2::new(f32::NAN, 10.0),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| {
        GrafiaCanvasWidget::new(&mut state, &theme)
            .with_size(ui.available_size())
            .show(ui);
    });
    out.textures_delta.clear();
    assert!(state.validate_invariants().is_ok());
}
