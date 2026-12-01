#![allow(clippy::too_many_lines, clippy::cognitive_complexity)]

//! Normative Verification Suite for `SPEC-014` (`grafia v0.9.1` — Senior Architectural Maturity).
//! Covers `TC-MATURITY-001`..`TC-MATURITY-010`.

mod common;

#[path = "../examples/vector_canvas_demo.rs"]
pub mod demo_app;

use grafia::render::canvas_render_cache::get_or_upload_color_sublayers_texture;
use grafia::{
    ActiveMirrorAxis, AnchorId, CanvasAnchor, CanvasColorSublayer, CanvasCurveHarmonyScene,
    CanvasDocumentScene, CanvasGuideSet, CanvasHintingAndHoiScene, CanvasLayerAttachments,
    CanvasTool, ColorLayerPaint, ContourId, CurvedTrajectoryLink, CustomReferenceFrame, FontPoint,
    Glyph, GlyphContour, GlyphMetrics, GradientExtend, GradientStop, GrafiaCanvasState,
    GrafiaTheme, Guide, GuideId, Modifiers, Node, NodeId, NodeType, PostScriptHint,
    PostScriptHintAxis, RectUpm, ReferenceFramePalette, RulerTickRangeUpm, SelectToolState,
    SmartCornerSpec, TrueTypeInstructionKind, TrueTypeRoundingGrid, TrueTypeVisualInstruction,
    WritingDirection, MAX_INTERACTIVE_DRAG_PIXMAP_DIM,
};

fn sample_closed_triangle_contour(id: usize, offset_x: f64, offset_y: f64) -> GlyphContour {
    let mut gc = GlyphContour::new(
        ContourId(id),
        vec![
            Node::new(
                NodeId((id as u64) * 10 + 1),
                100.0 + offset_x,
                100.0 + offset_y,
                NodeType::Corner,
            ),
            Node::new(
                NodeId((id as u64) * 10 + 2),
                400.0 + offset_x,
                100.0 + offset_y,
                NodeType::Corner,
            ),
            Node::new(
                NodeId((id as u64) * 10 + 3),
                250.0 + offset_x,
                500.0 + offset_y,
                NodeType::Corner,
            ),
        ],
    );
    gc.closed = true;
    gc
}

#[test]
fn tc_maturity_001_transient_substructs_and_snapshot_cohesion_undo_redo_roundtrip() {
    let mut state = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());

    // Verify cohesive transient sub-structs exist and start clean
    assert!(state.pen_transients.drag_last_pt.is_none());
    assert!(state.drag_transients.drag_start_font_positions.is_empty());
    assert!(!state.text_transients.suppress_text_stream_sync);

    let c0 = sample_closed_triangle_contour(0, 0.0, 0.0);
    state.glyph.contours = vec![c0.clone()];
    state.contours = vec![c0.nodes];
    state.sync_paths_from_contours();

    let before = state.snapshot();
    assert!(before.layers.anchors.is_empty());
    assert!(before.hinting.postscript_hints.is_empty());

    // Mutate across multiple domains and verify bit-exact Undo -> Redo roundtrip
    state.anchors.push(CanvasAnchor::new(
        AnchorId(1),
        "top",
        FontPoint::new(250.0, 700.0),
    ));
    state.postscript_hints.push(PostScriptHint {
        id: 1,
        axis: PostScriptHintAxis::Horizontal,
        origin_upm: 100.0,
        width_upm: 60.0,
        is_ghost: false,
        top_ghost: false,
        start_node: None,
        end_node: None,
        selected: false,
    });
    state.color_sublayers.push(CanvasColorSublayer {
        id: 1,
        name: "Base".to_string(),
        contours: state.glyph.contours.clone(),
        paint: ColorLayerPaint::Solid {
            rgba: [220, 40, 40, 255],
        },
        opacity: 1.0,
        visible: true,
        locked: false,
    });
    state.record_mutation("Multi-Domain Edit", before.clone());
    let after = state.snapshot();

    assert!(state.undo());
    assert_eq!(state.snapshot(), before);
    assert!(state.redo());
    assert_eq!(state.snapshot(), after);
    assert!(state.validate_invariants().is_ok());
}

#[test]
fn tc_maturity_002_named_domain_parameter_contexts_deterministic() {
    let tick_range = RulerTickRangeUpm {
        start_step: -2,
        end_step: 10,
        minor_step_upm: 50,
        major_step_upm: 200,
    };
    assert_eq!(tick_range.start_step, -2);
    assert_eq!(tick_range.end_step, 10);
    assert_eq!(tick_range.minor_step_upm, 50);
    assert_eq!(tick_range.major_step_upm, 200);

    let theme = GrafiaTheme::sonoma_dark();
    let palette = ReferenceFramePalette::from_theme(&theme);
    assert_eq!(palette.outer, theme.reference_frame_outer.to_color32());
    assert_eq!(palette.inner, theme.reference_frame_inner.to_color32());
}

#[test]
fn tc_maturity_003_live_drag_caps_color_layer_pixmap_at_max_interactive_dim_on_4k() {
    assert_eq!(MAX_INTERACTIVE_DRAG_PIXMAP_DIM, 512);

    let mut state = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
    let c0 = sample_closed_triangle_contour(0, 0.0, 0.0);
    state.glyph.contours = vec![c0.clone()];
    state.contours = vec![c0.nodes];
    state.sync_paths_from_contours();
    state.color_sublayers.push(CanvasColorSublayer {
        id: 1,
        name: "Gradient Fill".to_string(),
        contours: state.glyph.contours.clone(),
        paint: ColorLayerPaint::LinearGradient {
            p0: FontPoint::new(100.0, 100.0),
            p1: FontPoint::new(400.0, 500.0),
            stops: vec![
                GradientStop {
                    offset: 0.0,
                    rgba: [255, 60, 0, 255],
                },
                GradientStop {
                    offset: 1.0,
                    rgba: [0, 120, 255, 255],
                },
            ],
            spread: GradientExtend::Pad,
        },
        opacity: 1.0,
        visible: true,
        locked: false,
    });

    // Simulate active node drag on a 4K (3840 x 2160) canvas
    state.select_state = SelectToolState::DraggingNodes {
        selected: vec![NodeId(1)],
        start_pt: FontPoint::new(100.0, 100.0),
        current_pt: FontPoint::new(120.0, 115.0),
        modifiers: Modifiers::default(),
    };
    assert!(state.is_interactive_drag_active());

    let (eff_w, eff_h, scale) = state.effective_color_layer_pixmap_dimensions(3840, 2160);
    assert_eq!(eff_w, 512);
    assert_eq!(eff_h, 288);
    assert!((scale - (512.0 / 3840.0)).abs() < 1e-5);

    let ctx = egui::Context::default();
    let tex = get_or_upload_color_sublayers_texture(&ctx, &state, 3840, 2160);
    assert_eq!(tex.size(), [512, 288]);
}

#[test]
fn tc_maturity_004_pointer_release_restores_native_4k_pixmap_and_caches_idle_frames() {
    let mut state = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
    let c0 = sample_closed_triangle_contour(0, 0.0, 0.0);
    state.glyph.contours = vec![c0.clone()];
    state.contours = vec![c0.nodes];
    state.sync_paths_from_contours();
    state.color_sublayers.push(CanvasColorSublayer {
        id: 1,
        name: "Solid Fill".to_string(),
        contours: state.glyph.contours.clone(),
        paint: ColorLayerPaint::Solid {
            rgba: [40, 180, 90, 255],
        },
        opacity: 1.0,
        visible: true,
        locked: false,
    });

    let ctx = egui::Context::default();

    // 1. Active drag at 1920 by 1080 -> capped at 512 by 288
    state.select_state = SelectToolState::DraggingNodes {
        selected: vec![NodeId(1)],
        start_pt: FontPoint::new(100.0, 100.0),
        current_pt: FontPoint::new(110.0, 110.0),
        modifiers: Modifiers::default(),
    };
    let drag_tex = get_or_upload_color_sublayers_texture(&ctx, &state, 1920, 1080);
    assert_eq!(drag_tex.size(), [512, 288]);

    // 2. Release pointer -> immediately restores native 1920 by 1080 resolution
    state.select_state = SelectToolState::Idle;
    assert!(!state.is_interactive_drag_active());
    let idle_tex = get_or_upload_color_sublayers_texture(&ctx, &state, 1920, 1080);
    assert_eq!(idle_tex.size(), [1920, 1080]);

    // 3. Subsequent idle frames perform 0 additional GPU texture allocations
    let allocated_after_release = ctx.tex_manager().read().allocated().len();
    for _ in 0..5 {
        let cached = get_or_upload_color_sublayers_texture(&ctx, &state, 1920, 1080);
        assert_eq!(cached.id(), idle_tex.id());
    }
    assert_eq!(
        ctx.tex_manager().read().allocated().len(),
        allocated_after_release
    );
}

fn sample_hinting_and_hoi_scene() -> CanvasHintingAndHoiScene {
    CanvasHintingAndHoiScene {
        postscript_hints: vec![PostScriptHint {
            id: 7,
            axis: PostScriptHintAxis::Vertical,
            origin_upm: 120.0,
            width_upm: 80.0,
            is_ghost: false,
            top_ghost: false,
            start_node: None,
            end_node: None,
            selected: false,
        }],
        truetype_instructions: vec![TrueTypeVisualInstruction {
            id: 3,
            kind: TrueTypeInstructionKind::Anchor,
            source_node: None,
            target_node: NodeId(1),
            ppem: 24,
            round_mode: TrueTypeRoundingGrid::ToGrid,
            stem_index: None,
            zone_index: None,
            delta_pixels: 0.0,
            x_axis: true,
            selected: false,
        }],
        truetype_instructor_ppem: 24,
        hoi_layer_sets: Vec::new(),
        hoi_sibling_contours: None,
        show_pixel_preview_ppem: Some(24),
    }
}

fn sample_layer_attachments() -> CanvasLayerAttachments {
    CanvasLayerAttachments {
        background_contours: vec![sample_closed_triangle_contour(1, 0.0, 0.0)],
        anchors: vec![CanvasAnchor::new(
            AnchorId(10),
            "top",
            FontPoint::new(320.0, 700.0),
        )],
        components: Vec::new(),
        contour_strokes: std::collections::BTreeMap::new(),
        companion_master_layers: Vec::new(),
        smart_handles: Vec::new(),
        background_image: None,
        backdrop_ghost_contours: vec![sample_closed_triangle_contour(2, -50.0, 0.0)],
    }
}

#[test]
fn tc_maturity_005_canvas_document_scene_host_load_and_export_roundtrip() {
    let glyph = Glyph {
        contours: vec![sample_closed_triangle_contour(0, 20.0, 30.0)],
        ..Glyph::default()
    };

    let scene = CanvasDocumentScene {
        glyph,
        metrics: GlyphMetrics {
            advance_width: 640.0,
            ascender: 800.0,
            cap_height: 700.0,
            x_height: 500.0,
            baseline: 0.0,
            descender: -200.0,
            italic_angle_deg: 0.0,
            alignment_zones: Vec::new(),
        },
        guides: CanvasGuideSet {
            local_guides: vec![Guide::new(
                GuideId(1),
                FontPoint::new(0.0, 500.0),
                0.0,
                false,
            )],
            global_guides: vec![Guide::new(
                GuideId(2),
                FontPoint::new(320.0, 0.0),
                90.0,
                true,
            )],
            show_guides: true,
            lock_guides: false,
        },
        layers: sample_layer_attachments(),
        color_layers: vec![CanvasColorSublayer {
            id: 1,
            name: "Primary".to_string(),
            contours: vec![sample_closed_triangle_contour(0, 20.0, 30.0)],
            paint: ColorLayerPaint::Solid {
                rgba: [15, 130, 240, 255],
            },
            opacity: 0.9,
            visible: true,
            locked: false,
        }],
        hinting: sample_hinting_and_hoi_scene(),
        reference_frame: Some(CustomReferenceFrame {
            outer_box: Some(RectUpm::new(0.0, -200.0, 1000.0, 800.0)),
            inner_box: Some(RectUpm::new(100.0, -100.0, 900.0, 700.0)),
            inner_grid_subdivisions: Some((3, 3)),
            center_crosshair: true,
            keyline_circles_radii_upm: vec![250.0, 400.0],
            parallel_lines: Vec::new(),
            ..Default::default()
        }),
        writing_direction: WritingDirection::TopToBottom,
        curve_harmony: CanvasCurveHarmonyScene::default(),
        ..CanvasDocumentScene::default()
    };

    let mut state = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
    state.load_document_scene(scene.clone());

    assert!(state.validate_invariants().is_ok());
    assert_eq!(state.contours.len(), 1);
    assert_eq!(state.paths.len(), 1);
    assert_eq!(
        state.text_stream.writing_direction,
        WritingDirection::TopToBottom
    );

    let exported = state.export_document_scene();
    assert_eq!(exported, scene);
}

#[test]
fn tc_maturity_006_ruler_and_text_stream_theme_tokens_runtime_configurable() {
    let mut theme = GrafiaTheme::sonoma_default();
    assert_eq!(theme.ruler_tokens.thickness_dp, grafia::RULER_THICKNESS_DP);
    assert_eq!(
        theme.text_stream_tokens.caret_color,
        grafia::TEXT_CARET_COLOR_LIGHT
    );

    // Customize ruler & text-stream colors/thickness at runtime on GrafiaTheme
    theme.ruler_tokens.thickness_dp = 24.0;
    theme.ruler_tokens.hairline_color = grafia::RgbaColorToken::new(255, 0, 128, 255);
    theme.text_stream_tokens.kerning_negative_fill = grafia::RgbaColorToken::new(200, 10, 20, 180);
    theme.text_stream_tokens.kerning_positive_fill = grafia::RgbaColorToken::new(10, 200, 80, 180);

    let state = GrafiaCanvasState::new(theme.clone());
    assert_eq!(state.theme.ruler_tokens.thickness_dp, 24.0);
    assert_eq!(
        state.theme.ruler_tokens.hairline_color,
        grafia::RgbaColorToken::new(255, 0, 128, 255)
    );
    assert_eq!(
        state.theme.text_stream_tokens.kerning_negative_fill,
        grafia::RgbaColorToken::new(200, 10, 20, 180)
    );
}

#[test]
fn tc_maturity_007_preferences_hit_radii_kerning_steps_and_ghost_hint_widths_configurable() {
    let mut state = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
    let c0 = sample_closed_triangle_contour(0, 0.0, 0.0);
    state.glyph.contours = vec![c0.clone()];
    state.contours = vec![c0.nodes];
    state.sync_paths_from_contours();

    // 1. Custom `hit_test_radius_dp` and `segment_hit_tolerance_dp` on `state.preferences`
    state.preferences.hit_test_radius_dp = 14.0;
    state.preferences.segment_hit_tolerance_dp = 9.0;
    assert!((state.effective_pen_node_hit_radius_dp() - 14.0).abs() < 1e-5);
    assert!((state.effective_segment_hit_tolerance_dp() - 9.0).abs() < 1e-5);

    // 2. Custom keyboard kerning/spacing increments on `state.preferences`
    state.preferences.kerning_increment_low_upm = 2.5;
    state.preferences.kerning_increment_high_upm = 25.0;
    assert!((state.effective_kerning_step_upm(false) - 2.5).abs() < 1e-6);
    assert!((state.effective_kerning_step_upm(true) - 25.0).abs() < 1e-6);

    // 3. PostScript ghost hint respects custom positive `width_upm` and falls back to 20/21 only when `width_upm <= 0.0`
    let default_ghost = PostScriptHint {
        id: 1,
        axis: PostScriptHintAxis::Horizontal,
        origin_upm: 700.0,
        width_upm: 0.0,
        is_ghost: true,
        top_ghost: true,
        start_node: None,
        end_node: None,
        selected: false,
    };
    assert!((default_ghost.effective_width_upm() - 20.0).abs() < 1e-6);

    let custom_ghost = PostScriptHint {
        width_upm: 15.0,
        ..default_ghost
    };
    assert!((custom_ghost.effective_width_upm() - 15.0).abs() < 1e-6);
}

#[test]
fn tc_maturity_008_wasm32_browser_canvas_entrypoint_and_fs_guards() {
    let options = demo_app::build_native_options();
    assert_eq!(options.renderer, eframe::Renderer::Glow);
    assert!(!options.system_font_fallback);
    assert!(!options.persist_window);

    let mut state =
        common::canvas_with_closed_contour(&[(100.0, 100.0), (400.0, 100.0), (250.0, 500.0)]);
    let out = common::run_headless_canvas_frame(&mut state, 640.0, 480.0);
    assert!(!out.shapes.is_empty());
}

#[test]
fn tc_maturity_009_canvas_document_scene_v010_to_v012_curve_harmony_roundtrip() {
    let mut state =
        common::canvas_with_closed_contour(&[(100.0, 100.0), (400.0, 100.0), (250.0, 500.0)]);

    state.set_node_genius(NodeId(1), true);
    state.set_node_g3_lock(NodeId(2), true);
    common::assert_mutation_undo_redo_roundtrip(&mut state, |s| {
        s.set_smart_corner(SmartCornerSpec {
            node_id: NodeId(3),
            radius_upm: 24.0,
        });
    });
    state.set_reference_stems(vec![84.0, 68.0], 6.0);
    state.set_curved_trajectory_link(CurvedTrajectoryLink {
        node_id: NodeId(1),
        companion_layer_index: 0,
        control1: FontPoint::new(150.0, 260.0),
        control2: Some(FontPoint::new(220.0, 310.0)),
    });
    state.set_active_mirror_axis(ActiveMirrorAxis::Vertical { x_upm: 300.0 });
    state.set_round_overshoot_upm(Some(14.0));

    let scene = state.export_document_scene();
    assert!(scene.curve_harmony.genius_nodes.contains(&NodeId(1)));
    assert!(scene.curve_harmony.g3_nodes.contains(&NodeId(2)));
    assert_eq!(
        scene.curve_harmony.smart_corners,
        vec![SmartCornerSpec {
            node_id: NodeId(3),
            radius_upm: 24.0
        }]
    );
    assert_eq!(scene.curve_harmony.reference_stems_upm, vec![84.0, 68.0]);
    assert_eq!(scene.curve_harmony.curved_trajectories.len(), 1);
    assert_eq!(
        scene.curve_harmony.active_mirror_axis,
        ActiveMirrorAxis::Vertical { x_upm: 300.0 }
    );
    assert_eq!(scene.curve_harmony.round_overshoot_upm, Some(14.0));

    let mut restored = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
    restored.load_document_scene(scene.clone());
    assert!(restored.validate_invariants().is_ok());
    assert_eq!(
        restored.smart_corners(),
        &restored.curve_harmony.smart_corners
    );
    assert_eq!(restored.export_document_scene(), scene);
}

#[test]
fn tc_maturity_010_guided_showcase_chapters_and_dutch_coach_cards_complete() {
    use demo_app::demo_host_shell::{coach_card, tool_dutch_guide, DemoPreset, ShowcaseChapter};

    assert_eq!(ShowcaseChapter::ALL.len(), 6);
    assert_eq!(DemoPreset::ALL.len(), 36);
    assert_eq!(demo_app::TOOL_ICON_SPECS.len(), 20);
    for ch in ShowcaseChapter::ALL {
        assert!(!ch.tab_label().is_empty());
        assert!(!ch.summary().is_empty());
    }
    for (preset, _) in DemoPreset::ALL {
        let card = coach_card(preset);
        assert!(!card.short_button.is_empty());
        assert!(!card.title.is_empty());
        assert!(!card.what_is_it.is_empty());
        assert!(!card.why_host_plug.is_empty());
        assert!(!card.try_it_yourself.is_empty());
    }
    for (tool, _, _) in demo_app::TOOL_ICON_SPECS {
        let (nl_name, nl_how) = tool_dutch_guide(tool);
        assert!(!nl_name.is_empty() && !nl_how.is_empty());
    }

    let mut app = demo_app::GrafiaVectorCanvasDemo::new();
    assert_eq!(app.host.tour_index, 0);
    app.host.step_tour_next(&mut app.state, &mut app.theme);
    assert_eq!(app.host.tour_index, 1);
    app.host.step_tour_prev(&mut app.state, &mut app.theme);
    assert_eq!(app.host.tour_index, 0);
    let _ = CanvasTool::Select;
}

fn verify_mark_cloud_and_stroke_id_monotonicity(state: &GrafiaCanvasState) {
    use grafia::core::{
        compute_mark_cloud_contours, expand_stroked_contours_preview, AnchorId, CanvasAnchor,
        ContourStrokeStyle, GhostMarkPath, LineCapStyle, LineJoinStyle, StrokePosition,
    };
    use std::collections::HashSet;

    let anchors = vec![CanvasAnchor {
        id: AnchorId(1),
        name: "top".to_string(),
        position: FontPoint::new(250.0, 600.0),
        selected: true,
    }];
    let mark_a = GhostMarkPath {
        anchor_name: "_top".to_string(),
        contours: state.glyph.contours.clone(),
    };
    let mark_b = GhostMarkPath {
        anchor_name: "_top".to_string(),
        contours: state.glyph.contours.clone(),
    };
    let cloud = compute_mark_cloud_contours(&anchors, &[mark_a, mark_b], true);
    assert_eq!(cloud.len(), 2);
    let mut cloud_node_ids = HashSet::new();
    for c in &cloud {
        for n in &c.nodes {
            assert!(
                cloud_node_ids.insert(n.id),
                "Duplicate NodeId {:?} across mark cloud contours",
                n.id
            );
        }
    }

    let mut high_contour = state.glyph.contours[0].clone();
    for (i, n) in high_contour.nodes.iter_mut().enumerate() {
        n.id = NodeId(25_000 + i as u64);
    }
    let mut strokes = std::collections::BTreeMap::new();
    strokes.insert(
        high_contour.id,
        ContourStrokeStyle {
            width: 20.0,
            height: 20.0,
            position: StrokePosition::Center,
            cap_start: LineCapStyle::Round,
            cap_end: LineCapStyle::Round,
            join: LineJoinStyle::Miter,
        },
    );
    let preview = expand_stroked_contours_preview(&[high_contour], &strokes);
    assert!(!preview.is_empty());
    for c in &preview {
        for n in &c.nodes {
            assert!(n.id.0 > 25_002);
        }
    }
}

fn verify_dirty_scene_sanitization(state: &mut GrafiaCanvasState, c0: grafia::core::GlyphContour) {
    use grafia::core::{CanvasColorSublayer, ColorLayerPaint, GradientStop};
    use grafia::snapping::{Guide, GuideId};

    let mut dirty_scene = state.export_document_scene();
    dirty_scene.guides.local_guides = vec![
        Guide::new(GuideId(7), FontPoint::new(100.0, 200.0), 0.0, false),
        Guide::new(GuideId(7), FontPoint::new(f64::NAN, 200.0), 0.0, false),
    ];
    dirty_scene.color_layers = vec![CanvasColorSublayer {
        id: 1,
        name: "External".to_string(),
        contours: vec![c0],
        paint: ColorLayerPaint::LinearGradient {
            p0: FontPoint::new(0.0, 0.0),
            p1: FontPoint::new(100.0, 100.0),
            stops: vec![GradientStop {
                offset: 1.75,
                rgba: [255, 0, 0, 255],
            }],
            spread: grafia::core::GradientSpread::Pad,
        },
        opacity: 2.5,
        visible: true,
        locked: false,
    }];
    dirty_scene.hinting = sample_hinting_and_hoi_scene();
    dirty_scene.hinting.truetype_instructor_ppem = 0;
    dirty_scene.hinting.show_pixel_preview_ppem = Some(0);
    dirty_scene.hinting.postscript_hints[0].origin_upm = f64::NAN;
    dirty_scene.hinting.truetype_instructions[0].ppem = 0;
    dirty_scene.hinting.truetype_instructions[0].delta_pixels = f64::INFINITY;
    dirty_scene.curve_harmony.smart_corners = vec![
        SmartCornerSpec {
            node_id: NodeId(1),
            radius_upm: 20.0,
        },
        SmartCornerSpec {
            node_id: NodeId(1),
            radius_upm: f64::NAN,
        },
    ];
    state.load_document_scene(dirty_scene);
    assert!(state.validate_invariants().is_ok());
}

#[test]
fn tc_maturity_011_pre_flight_production_robustness_and_battery_pan_hardening() {
    use grafia::adapters::headless::rasterize_canvas_subregion;
    use grafia::core::{
        ContourStrokeStyle, LineCapStyle, LineJoinStyle, ScreenPoint, StrokePosition,
    };

    let theme = GrafiaTheme::sonoma_default();
    let mut state =
        common::canvas_with_closed_contour(&[(100.0, 100.0), (400.0, 100.0), (250.0, 500.0)]);

    let pix = rasterize_canvas_subregion(&state, &theme, 0, 0);
    assert_eq!((pix.width(), pix.height()), (1, 1));

    verify_mark_cloud_and_stroke_id_monotonicity(&state);

    let c0 = state.glyph.contours[0].clone();
    let mut c1 = c0.clone();
    c1.id = ContourId(1);
    for (i, n) in c1.nodes.iter_mut().enumerate() {
        n.id = NodeId(100 + i as u64);
        n.point.x.0 += 350.0;
    }
    state.contours = vec![c0.nodes.clone(), c1.nodes.clone()];
    state.glyph.contours = vec![c0.clone(), c1.clone()];
    state.sync_paths_from_contours();
    let style = ContourStrokeStyle {
        width: 16.0,
        height: 16.0,
        position: StrokePosition::Center,
        cap_start: LineCapStyle::Butt,
        cap_end: LineCapStyle::Butt,
        join: LineJoinStyle::Bevel,
    };
    state.set_contour_stroke(ContourId(0), style);
    state.set_contour_stroke(ContourId(1), style);
    state.selected_nodes = vec![c0.nodes[0].id];
    assert!(state.expand_selected_strokes());
    assert_eq!(state.glyph.contours.len(), 3);
    assert!(state.contour_strokes.contains_key(&ContourId(2)));

    state.select_state = SelectToolState::PanningViewport {
        last_screen: ScreenPoint::new(100.0, 100.0),
    };
    assert!(state.is_interactive_drag_active());
    let (eff_w, eff_h, scale) = state.effective_color_layer_pixmap_dimensions(3840, 2160);
    assert_eq!(eff_w, MAX_INTERACTIVE_DRAG_PIXMAP_DIM);
    assert!(eff_h < 2160 && scale < 1.0);
    state.select_state = SelectToolState::Idle;

    verify_dirty_scene_sanitization(&mut state, c0);
}

#[test]
fn tc_maturity_012_fase7_thumbnail_cache_clean_json_and_boot_download_bridge() {
    let mut app = demo_app::GrafiaVectorCanvasDemo::new();

    // 1. M7.2: O(1) Vector-Thumbnail Polyline Cache in `[ ▦ Overzicht ]`
    let (builds1, hits1) = app.host.ensure_all_grid_thumbnails_cached();
    assert!(builds1 >= 44 && hits1 == 0);
    let (builds2, hits2) = app.host.ensure_all_grid_thumbnails_cached();
    assert_eq!((builds2, hits2), (0, builds1));
    if let Some(g_a) = app.host.glyph_library.get_mut("A") {
        g_a.contours[0].nodes[0].point.x.0 += 15.0;
    }
    let (builds3, hits3) = app.host.ensure_all_grid_thumbnails_cached();
    assert_eq!((builds3, hits3), (1, builds1 - 1));

    // 2. M7.3 & M7.4: Clean structured `.grafia.json` (zero double-escaping) + File-Download Artifact + Boot Restore
    let custom_key = app
        .host
        .create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    let json = app.host.export_project_to_grafia_json(&app.state);
    assert!(
        json.contains("\"payload\":{") && !json.contains("\\\"glyph_library\\\""),
        "M7.3: .grafia.json must store structured payload object without double-escaped inner JSON string"
    );
    assert_eq!(
        app.host
            .last_downloaded_artifact
            .as_ref()
            .map(|(name, mime, len)| (name.as_str(), mime.as_str(), *len > 100)),
        Some(("studio-project.grafia.json", "application/json", true))
    );

    let _svg = app.host.export_active_to_svg_buffer(&app.state);
    assert_eq!(
        app.host
            .last_downloaded_artifact
            .as_ref()
            .map(|(_, mime, len)| (mime.as_str(), *len > 20)),
        Some(("image/svg+xml", true))
    );

    let mut boot_app = demo_app::GrafiaVectorCanvasDemo::new();
    assert!(!boot_app.host.try_restore_from_storage_json(
        Some("{corrupt_boot_payload"),
        &mut boot_app.state,
        &mut boot_app.theme
    ));
    assert!(boot_app.host.try_restore_from_storage_json(
        Some(&json),
        &mut boot_app.state,
        &mut boot_app.theme
    ));
    assert!(boot_app.host.glyph_library.contains_key(&custom_key));
}

fn verify_glyphs4_surface_profile_arbtest(
    state: &mut GrafiaCanvasState,
    pin0_scr: grafia::ScreenPoint,
    pin0_pt: FontPoint,
) {
    use grafia::adapters::keyboard::dispatch_keyboard_event;
    use grafia::CanvasViewMode;

    let all_tools = [
        CanvasTool::Select,
        CanvasTool::Pen,
        CanvasTool::Rotate,
        CanvasTool::Scale,
        CanvasTool::Lasso,
        CanvasTool::Zoom,
        CanvasTool::Knife,
        CanvasTool::Primitives,
        CanvasTool::Measurement,
        CanvasTool::Annotation,
        CanvasTool::Pencil,
        CanvasTool::Pixel,
        CanvasTool::Text,
        CanvasTool::TrueTypeInstructor,
        CanvasTool::Hoi,
        CanvasTool::Stem,
        CanvasTool::CurvedTrajectory,
        CanvasTool::Trowel,
        CanvasTool::Cleaner,
        CanvasTool::ShapeBuilder,
    ];
    arbtest::arbtest(|u| {
        match u.int_in_range(0..=4)? {
            0 => state.activate_tool(all_tools[u.int_in_range(0..=19)?]),
            1 => {
                let k = [
                    egui::Key::C,
                    egui::Key::H,
                    egui::Key::OpenBracket,
                    egui::Key::CloseBracket,
                    egui::Key::V,
                    egui::Key::P,
                ][u.int_in_range(0..=5)?];
                let (sh, cmd) = (u.arbitrary::<bool>()?, u.arbitrary::<bool>()?);
                let ev = egui::Event::Key {
                    key: k,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers {
                        command: cmd,
                        shift: sh,
                        ..Default::default()
                    },
                };
                let _ = dispatch_keyboard_event(state, &ev, sh, cmd, false, egui::Rect::EVERYTHING);
            }
            2 => {
                let mut scene = state.export_document_scene();
                scene.curve_harmony.genius_nodes.insert(NodeId(1));
                state.load_document_scene(scene);
            }
            3 => {
                let _ = state.try_begin_smart_corner_pin_drag(pin0_scr, pin0_pt);
            }
            _ => {
                let _ = state.undo();
                let _ = state.redo();
            }
        }
        assert!(state.validate_invariants().is_ok());
        assert!(state.compute_smart_corner_radius_pins().is_empty());
        assert!(!state.show_smart_corner_pins && !state.power_nudge_enabled);
        assert_ne!(state.view_mode, CanvasViewMode::LiquidGlass);
        Ok(())
    })
    .budget_ms(120);
}

#[test]
fn tc_maturity_013_fase8_glyphs4_surface_profile_smart_corner_isolation_and_arbtest() {
    use grafia::adapters::headless::rasterize_canvas_subregion;
    use grafia::adapters::keyboard::dispatch_keyboard_event;
    use grafia::{CanvasSurfaceProfile, CanvasViewMode};

    let theme = GrafiaTheme::sonoma_default();
    let mut state = GrafiaCanvasState::init_glyph_a();
    state.fit_viewport_to_glyph(480.0, 360.0);

    assert!(!state.show_smart_corner_pins);
    state.select_all_nodes();
    assert!(!state.selected_nodes.is_empty());
    assert!(state.compute_smart_corner_radius_pins().is_empty());
    let pix_clean = rasterize_canvas_subregion(&state, &theme, 480, 360);

    state.show_smart_corner_pins = true;
    let pins_when_enabled = state.compute_smart_corner_radius_pins();
    assert!(!pins_when_enabled.is_empty());
    let pin0 = pins_when_enabled[0];
    let pix_with_pins = rasterize_canvas_subregion(&state, &theme, 480, 360);
    assert_ne!(pix_clean.data(), pix_with_pins.data());

    state.show_smart_corner_pins = false;
    let pin0_scr = state.viewport.to_screen(pin0.pin_pt);
    assert!(!state.try_begin_smart_corner_pin_drag(pin0_scr, pin0.pin_pt));

    state.show_smart_corner_pins = true;
    state.apply_surface_profile(CanvasSurfaceProfile::Glyphs4Typography);
    assert_eq!(
        state.surface_profile,
        CanvasSurfaceProfile::Glyphs4Typography
    );
    assert!(!state.show_smart_corner_pins && state.compute_smart_corner_radius_pins().is_empty());

    for forbidden_tool in [
        CanvasTool::Stem,
        CanvasTool::CurvedTrajectory,
        CanvasTool::Trowel,
        CanvasTool::Cleaner,
        CanvasTool::ShapeBuilder,
    ] {
        state.activate_tool(forbidden_tool);
        assert_eq!(state.active_tool, CanvasTool::Select);
    }

    for (k, sh, cmd) in [(egui::Key::C, false, false), (egui::Key::H, true, true)] {
        let ev = egui::Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                command: cmd,
                shift: sh,
                ..Default::default()
            },
        };
        let _ = dispatch_keyboard_event(&mut state, &ev, sh, cmd, false, egui::Rect::EVERYTHING);
    }
    assert!(
        !state.power_nudge_enabled
            && state.curve_harmony.genius_nodes.is_empty()
            && state.curve_harmony.g3_nodes.is_empty()
    );

    state.show_smart_corner_pins = true;
    assert!(state.validate_invariants().is_err());
    state.show_smart_corner_pins = false;
    state.view_mode = CanvasViewMode::LiquidGlass;
    assert!(state.validate_invariants().is_err());
    state.enforce_active_surface_profile();
    assert!(state.validate_invariants().is_ok());

    verify_glyphs4_surface_profile_arbtest(&mut state, pin0_scr, pin0.pin_pt);
}

#[test]
fn tc_maturity_014_fase9_colrv1_pin_isolation_deep_bundle_checksum_and_invariants() {
    use grafia::CanvasSurfaceProfile;

    // 1. M9.1: COLRv1 color_sublayers on a letter in FullVectorStudio must NOT auto-enable SmartCornerRadiusPins
    let mut st = GrafiaCanvasState::init_glyph_a();
    assert_eq!(st.surface_profile, CanvasSurfaceProfile::FullVectorStudio);
    assert!(!st.show_smart_corner_pins);
    st.set_color_sublayers(vec![CanvasColorSublayer {
        id: 1,
        name: "ColrV1GlyphLayer".to_owned(),
        contours: st.glyph.contours.clone(),
        paint: ColorLayerPaint::Solid {
            rgba: [220, 50, 47, 255],
        },
        opacity: 1.0,
        visible: true,
        locked: false,
    }]);
    st.select_all_nodes();
    assert!(
        st.compute_smart_corner_radius_pins().is_empty(),
        "M9.1: COLRv1 color_sublayers must NOT auto-spawn corner-radius pins when show_smart_corner_pins is false"
    );

    // When a single node has an explicit SmartCornerSpec and show_smart_corner_pins is false,
    // ONLY that single node gets a pin (other selected corner nodes must stay clean):
    let first_corner_id = st.contours[0][0].id;
    st.set_smart_corner(SmartCornerSpec {
        node_id: first_corner_id,
        radius_upm: 18.0,
    });
    let explicit_pins = st.compute_smart_corner_radius_pins();
    assert_eq!(
        explicit_pins.len(),
        1,
        "M9.1: Only the node with an explicit SmartCornerSpec may show a pin when show_smart_corner_pins is false"
    );
    assert_eq!(explicit_pins[0].node_id, first_corner_id);

    // 2. M9.2: Deep zero-allocation FNV-1a checksum over IconStudioLayerBundle RGBA / opacity / stroke contents
    let mut app = demo_app::GrafiaVectorCanvasDemo::new();
    let _ic = app
        .host
        .create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    let _ = app
        .host
        .add_color_sublayer_from_active_contours(&mut app.state);
    assert!(app
        .host
        .set_selected_sublayer_swatch_rgba([52, 116, 178, 240], &mut app.state));
    let json = app.host.export_project_to_grafia_json(&app.state);
    let tampered_rgba = json.replacen("[52,116,178,240]", "[52,116,179,240]", 1);
    assert_ne!(tampered_rgba, json);
    assert_eq!(
        app.host
            .import_project_from_grafia_json(&tampered_rgba, &mut app.state, &mut app.theme),
        Err("FNV-1a checksum mismatch"),
        "M9.2: Mutating a single RGBA byte inside icon_layer_bundles must be rejected by FNV-1a checksum"
    );

    // 3. M9.3: Complete Glyphs4Typography field reset & validate_invariants coverage
    st.curve_harmony.round_overshoot_upm = Some(14.0);
    st.curve_harmony.quick_preview_on_drag = true;
    st.apply_surface_profile(CanvasSurfaceProfile::Glyphs4Typography);
    assert!(
        st.curve_harmony.round_overshoot_upm.is_none() && !st.curve_harmony.quick_preview_on_drag
    );
    assert!(st.validate_invariants().is_ok());

    st.curve_harmony.smart_corners.push(SmartCornerSpec {
        node_id: first_corner_id,
        radius_upm: 12.0,
    });
    assert!(st.validate_invariants().is_err());
    st.enforce_active_surface_profile();
    assert!(st.validate_invariants().is_ok());

    st.icon_studio.radial_symmetry.fold_count = 4;
    assert!(st.validate_invariants().is_err());
    st.enforce_active_surface_profile();
    assert!(st.validate_invariants().is_ok());
}

#[test]
fn tc_maturity_015_fase10_security_svg_xss_recursion_and_coord_bounds_hardening() {
    use grafia::core::{export_w3c_icon_svg, import_w3c_icon_svg};
    use std::collections::BTreeMap;

    // 1. M10.1: XML attribute injection / Stored XSS in sublayer.name must be sanitized on SVG export
    let st = GrafiaCanvasState::init_glyph_a();
    let xss_sublayers = vec![CanvasColorSublayer {
        id: 1,
        name: "bad\" onload=\"alert(1)\"><script href=\"evil.js\"/>".to_owned(),
        contours: st.glyph.contours.clone(),
        paint: ColorLayerPaint::Solid {
            rgba: [20, 40, 80, 255],
        },
        opacity: 1.0,
        visible: true,
        locked: false,
    }];
    let exported_svg = export_w3c_icon_svg(&xss_sublayers, &[], &BTreeMap::new());
    assert!(
        !exported_svg.contains("onload=\"alert(1)\"") && !exported_svg.contains("<script"),
        "M10.1: SVG export must sanitize sublayer id/name attributes against XML injection: {exported_svg}"
    );
    assert!(
        import_w3c_icon_svg(&exported_svg).is_ok(),
        "M10.1: Exported SVG with sanitized id must remain 100% valid parseable XML"
    );

    // Also test symbol-pack export with malicious glyph_library key & download filename/MIME guard
    let mut app = demo_app::GrafiaVectorCanvasDemo::new();
    let sample_glyph = app.state.glyph.clone();
    app.host
        .glyph_library
        .insert("sym\" onload=\"evil()\"><script/>".to_owned(), sample_glyph);
    let pack_svg = app.host.export_complete_svg_symbol_pack(&app.state);
    assert!(
        !pack_svg.contains("onload=\"evil()\"") && !pack_svg.contains("<script"),
        "M10.1: SVG symbol pack export must sanitize symbol id against XML attribute injection"
    );
    app.host.last_downloaded_artifact = None;
    app.host
        .record_download_artifact("../etc/passwd", "text/html", "<script/>");
    assert!(
        app.host.last_downloaded_artifact.is_none(),
        "M10.1: record_download_artifact must reject path-traversal filenames and disallowed MIME types"
    );

    // 2. M10.2a: Deeply nested <g> bomb (e.g. 64 nested <g> elements) must be rejected cleanly without stack overflow
    let mut deep_svg =
        String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\">");
    for _ in 0..64 {
        deep_svg.push_str("<g>");
    }
    deep_svg.push_str("<rect x=\"10\" y=\"10\" width=\"100\" height=\"100\"/>");
    for _ in 0..64 {
        deep_svg.push_str("</g>");
    }
    deep_svg.push_str("</svg>");
    assert!(
        import_w3c_icon_svg(&deep_svg).is_err(),
        "M10.2: SVG with >32 nested <g> groups must be rejected to prevent recursion stack overflow"
    );

    // 3. M10.2b: Extreme finite coordinate (1e250) in .grafia.json must be rejected by coordinate bounds check
    let mut app2 = demo_app::GrafiaVectorCanvasDemo::new();
    if let Some(g) = app2.host.glyph_library.get_mut("O") {
        g.contours[0].nodes[0].point.x.0 = 1.0e250;
    }
    let extreme_json = app2.host.export_project_to_grafia_json(&app2.state);
    assert_eq!(
        app2.host
            .import_project_from_grafia_json(&extreme_json, &mut app2.state, &mut app2.theme),
        Err("Archive contains invalid geometry"),
        "M10.2: Extreme coordinates (|x| > 100_000 UPM) must be rejected before flatten/rasterization"
    );
}

#[test]
fn tc_maturity_016_fase11_bg_image_bounds_svg_node_cap_bundle_nan_and_history_cap() {
    use grafia::core::import_w3c_icon_svg;
    use grafia::tokens::CanvasBackgroundImage;
    use std::fmt::Write as _;

    // 1. M11.1: Truncated CanvasBackgroundImage rgba_pixels buffer must be caught by validate_invariants()
    // and must NEVER panic when uploaded through get_or_upload_background_texture:
    let mut st = GrafiaCanvasState::init_glyph_a();
    st.background_image = Some(CanvasBackgroundImage::new(vec![255, 0, 0, 255], 100, 100));
    assert!(
        st.validate_invariants().is_err(),
        "M11.1: validate_invariants must reject CanvasBackgroundImage with truncated rgba_pixels"
    );
    let ctx = egui::Context::default();
    let _tex = grafia::render::get_or_upload_background_texture(
        &ctx,
        1,
        st.background_image.as_ref().expect("bg"),
        [0, 0, 100, 100],
    );

    // 2. M11.2a: SVG polygon with > 4096 vertices in a single contour must be rejected against O(N^2) DoS
    let mut huge_poly_svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\"><polygon points=\"",
    );
    for i in 0..4200 {
        let _ = write!(huge_poly_svg, "{} {} ", i % 900, (i * 7) % 900);
    }
    huge_poly_svg.push_str("\"/></svg>");
    assert!(
        import_w3c_icon_svg(&huge_poly_svg).is_err(),
        "M11.2: SVG contour exceeding MAX_SVG_CONTOUR_NODES (4096) must be rejected cleanly"
    );

    // 3. M11.2b: Extreme coordinate (1e250) inside icon_layer_bundles sublayer contour in .grafia.json must be rejected
    let mut app = demo_app::GrafiaVectorCanvasDemo::new();
    let ic_key = app
        .host
        .create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    let _ = app
        .host
        .add_color_sublayer_from_active_contours(&mut app.state);
    app.host.sync_active_glyph_to_library(&app.state);
    app.host.open_or_activate_tab(
        demo_app::demo_host_shell::StudioCanvasTab::glyph("A"),
        &mut app.state,
        &mut app.theme,
    );
    if let Some(b) = app.host.icon_layer_bundles.get_mut(&ic_key) {
        b.color_sublayers[0].contours[0].nodes[0].point.x.0 = 1.0e250;
    }
    let bad_bundle_json = app.host.export_project_to_grafia_json(&app.state);
    assert_eq!(
        app.host
            .import_project_from_grafia_json(&bad_bundle_json, &mut app.state, &mut app.theme),
        Err("Archive contains invalid geometry"),
        "M11.2: Extreme coordinates inside icon_layer_bundles must be rejected by import_project_from_grafia_json"
    );

    // 4. M11.3: Bounded CommandHistory ring-cap (MAX_UNDO_HISTORY_LEN = 256)
    let mut st_hist = GrafiaCanvasState::init_glyph_a();
    st_hist.select_all_nodes();
    for _ in 0..300 {
        let before = st_hist.snapshot();
        st_hist.record_drag_start();
        st_hist.apply_node_displacement(1.0, 0.0, false);
        st_hist.record_mutation("Nudge", before);
    }
    let mut undo_count = 0_usize;
    while st_hist.undo() {
        undo_count += 1;
    }
    assert_eq!(
        undo_count, 256,
        "M11.3: CommandHistory must cap undo_stack at MAX_UNDO_HISTORY_LEN (256) per NASA JPL Rule 3"
    );
}

#[test]
fn tc_maturity_017_fase12_core_nan_guards_legacy_svg_caps_and_extreme_arbtest_torture_suite() {
    use grafia::adapters::{
        rasterize_canvas_subregion, CanvasSurfaceProfile, CanvasTool, CanvasViewMode,
    };
    use grafia::core::{
        compute_radial_symmetry_contours, compute_shape_builder_regions,
        evaluate_hobby_chain_to_cubics, evaluate_smart_corner_contours,
        evaluate_variable_width_at_t, export_kinetic_symbol_svg, import_w3c_icon_svg,
        intersect_contours, remove_overlap_in_contours, subtract_contours, trace_background_image,
        AutoTraceConfig, AutoTraceThresholdMode, CanvasColorSublayer, ColorLayerPaint, ContourId,
        FontPoint, GradientSpread, GradientStop, LineCapStyle, LiquidGlassRenderConfig, Node,
        NodeId, NodeType, RadialSymmetrySpec, ShapeBuilderOp, SmartCornerSpec, SymbolLayerTag,
        VariableWidthStrokeSpec, WidthNodeSample,
    };
    use grafia::render::{rasterize_color_sublayers_rgba, rasterize_liquid_glass_rgba};
    use grafia::tokens::{CanvasBackgroundImage, GrafiaTheme};
    use std::fmt::Write as _;

    // 1. M12.1a: Non-finite transform parameters (NaN / ±Infinity) must be rejected without poisoning contours
    let mut st = GrafiaCanvasState::init_glyph_a();
    st.select_all_nodes();
    assert!(
        !st.scale_by_factor(f64::NAN, 1.0),
        "M12.1: scale_by_factor(NaN, 1.0) must return false"
    );
    assert!(
        !st.scale_by_factor(1.0, f64::INFINITY),
        "M12.1: scale_by_factor(1.0, Inf) must return false"
    );
    assert!(
        !st.rotate_by_degrees(f64::NAN),
        "M12.1: rotate_by_degrees(NaN) must return false"
    );
    assert!(
        !st.rotate_by_degrees(f64::NEG_INFINITY),
        "M12.1: rotate_by_degrees(-Inf) must return false"
    );
    assert!(
        !st.slant_by_degrees(f64::NAN, true),
        "M12.1: slant_by_degrees(NaN) must return false"
    );
    assert!(
        st.validate_invariants().is_ok(),
        "M12.1: canvas state invariants must remain 100% intact after non-finite transform calls"
    );

    // 2. M12.1b: validate_invariants() must reject non-finite or out-of-bounds node coordinates in main contours & color_sublayers,
    // and load_glyph / load_document_scene must sanitize injected NaN / extreme coordinates
    let mut st_nan = GrafiaCanvasState::init_glyph_a();
    st_nan.contours[0][0].point.x.0 = f64::NAN;
    st_nan.glyph.contours[0].nodes[0].point.x.0 = f64::NAN;
    assert!(
        st_nan.validate_invariants().is_err(),
        "M12.1: validate_invariants must reject NaN node coordinates"
    );

    let mut dirty_glyph = st.export_glyph();
    dirty_glyph.contours[0].nodes[0].point.x.0 = f64::NAN;
    dirty_glyph.contours[0].nodes[1].point.y.0 = 1.0e250;
    let mut st_loaded = GrafiaCanvasState::init_glyph_a();
    st_loaded.load_glyph(dirty_glyph, st.metrics.clone());
    assert!(
        st_loaded.validate_invariants().is_ok(),
        "M12.1: load_glyph must sanitize external NaN / extreme coordinates into finite bounds"
    );

    // 3. M12.1c: Legacy kinetic SVG path route (" CS " / " O " / " S ") must enforce MAX_SVG_CONTOUR_NODES (4096)
    // and post-transform coordinate bounds (|coord| <= 100_000.0)
    let mut legacy_huge_svg = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 800\"><g><path d=\"M 10 10 S 20 20",
    );
    for i in 0..4150 {
        let _ = write!(legacy_huge_svg, " L {} {}", i % 700, (i * 3) % 700);
    }
    legacy_huge_svg.push_str(" Z\"/></g></svg>");
    assert!(
        import_w3c_icon_svg(&legacy_huge_svg).is_err(),
        "M12.1: Legacy kinetic SVG path exceeding MAX_SVG_CONTOUR_NODES (4096) must be rejected"
    );

    let legacy_extreme_tf_svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 800\"><g transform=\"scale(100000)\"><path d=\"M 10 10 S 20 20 L 30 10 Z\"/></g></svg>";
    assert!(
        import_w3c_icon_svg(legacy_extreme_tf_svg).is_err(),
        "M12.1: Legacy kinetic SVG path whose affine transform pushes coordinates beyond 100_000 UPM must be rejected"
    );

    // 4. M12.5: Extreme Multi-Domain Full-Codebase `arbtest` Torture-Suite
    let theme = GrafiaTheme::sonoma_default();
    let mut app = demo_app::GrafiaVectorCanvasDemo::new();
    let all_tools = [
        CanvasTool::Select,
        CanvasTool::Pen,
        CanvasTool::Rotate,
        CanvasTool::Scale,
        CanvasTool::Lasso,
        CanvasTool::Zoom,
        CanvasTool::Knife,
        CanvasTool::Primitives,
        CanvasTool::Measurement,
        CanvasTool::Annotation,
        CanvasTool::Pencil,
        CanvasTool::Pixel,
        CanvasTool::Text,
        CanvasTool::TrueTypeInstructor,
        CanvasTool::Hoi,
        CanvasTool::Stem,
        CanvasTool::CurvedTrajectory,
        CanvasTool::Trowel,
        CanvasTool::Cleaner,
        CanvasTool::ShapeBuilder,
    ];

    arbtest::arbtest(|u| {
        let domain = u.int_in_range(0..=5)?;
        match domain {
            // Domain 0: Extreme IEEE-754 Float, Affine Transforms, CAGD G2/G3, Hobby/Euler Splines & Variable-Width Hermite
            0 => {
                let raw_vals = [
                    0.0,
                    -0.0,
                    1.0,
                    -1.0,
                    0.5,
                    1.0e-12,
                    -1.0e-12,
                    750.0,
                    -750.0,
                    99_999.0,
                    1.0e250,
                    -1.0e250,
                    f64::NAN,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                ];
                let v1 = raw_vals[u.int_in_range(0..=raw_vals.len() - 1)?];
                let v2 = raw_vals[u.int_in_range(0..=raw_vals.len() - 1)?];
                let _ = app.state.scale_by_factor(v1, v2);
                let _ = app.state.rotate_by_degrees(v1);
                let _ = app.state.slant_by_degrees(v1, u.arbitrary()?);
                if u.arbitrary()? {
                    let _ = app.state.flip_horizontal();
                } else {
                    let _ = app.state.flip_vertical();
                }
                let hobby_nodes = vec![
                    Node::new(NodeId(1), 0.0, 0.0, NodeType::Corner),
                    Node::new(
                        NodeId(2),
                        120.0,
                        180.0,
                        NodeType::HobbyStar {
                            tension_in: v1,
                            tension_out: v2,
                            dir_constraint: grafia::core::HobbyDirConstraint::default(),
                        },
                    ),
                    Node::new(
                        NodeId(3),
                        200.0,
                        120.0,
                        NodeType::EulerSpiro {
                            dir_constraint: grafia::core::HobbyDirConstraint::default(),
                        },
                    ),
                    Node::new(NodeId(4), 260.0, 40.0, NodeType::Corner),
                ];
                let _ = evaluate_hobby_chain_to_cubics(&hobby_nodes, true, 0.0, &[]);
                let _ = grafia::core::evaluate_euler_spiro_chain_to_cubics(
                    &hobby_nodes,
                    true,
                    0.0,
                    &[],
                );
                let closed_flags = app.state.closed_flags();
                let selected_copy = app.state.selected_nodes.clone();
                let mut tmp_contours = app.state.contours.clone();
                let _ = grafia::core::power_nudge_contours(
                    &mut tmp_contours,
                    &closed_flags,
                    &selected_copy,
                    FontPoint::new(v1, v2),
                );
                let _ = grafia::core::servo_translate_node_in_contours(
                    &mut tmp_contours,
                    &closed_flags,
                    NodeId(1),
                    FontPoint::new(v1, v2),
                );
                let _ = grafia::core::audit_contours_outlines(&app.state.glyph.contours, v1);
                let _ = grafia::core::compute_pair_optical_whitespace(
                    &app.state.glyph.contours,
                    v1,
                    &app.state.glyph.contours,
                    v2,
                    &grafia::core::OpticalPairConfig {
                        y_min_upm: v1,
                        y_max_upm: v2,
                        sample_count: 8,
                        max_cavity_depth_upm: v1,
                        italic_angle_deg: v2,
                    },
                );
                let mut brush_c = app.state.contours.clone();
                let mut brush_nid = 5000_u64;
                let _ = grafia::core::apply_trowel_brush_in_contours(
                    &mut brush_c,
                    &app.state.closed_flags(),
                    FontPoint::new(150.0, 200.0),
                    v1,
                    v2,
                    &mut brush_nid,
                );
                let _ = grafia::core::apply_cleaner_brush_in_contours(
                    &mut brush_c,
                    &app.state.closed_flags(),
                    FontPoint::new(150.0, 200.0),
                    v1,
                    v2,
                );
                let vw_spec = VariableWidthStrokeSpec {
                    contour_id: ContourId(0),
                    cap_style: LineCapStyle::Round,
                    samples: vec![
                        WidthNodeSample {
                            arc_ratio_t: v1,
                            width_left_upm: v2,
                            width_right_upm: v1,
                        },
                        WidthNodeSample {
                            arc_ratio_t: 0.5,
                            width_left_upm: 18.0,
                            width_right_upm: 24.0,
                        },
                    ],
                };
                let (wl, wr) = evaluate_variable_width_at_t(&vw_spec, v1);
                assert!(wl.is_finite() && wr.is_finite() && wl >= 0.0 && wr >= 0.0);
            }
            // Domain 1: Topological Boolean Path Engine, ShapeBuilder, SmartCorners & RadialSymmetry
            1 => {
                let dx = f64::from(u.int_in_range(-180..=180_i32)?);
                let dy = f64::from(u.int_in_range(-180..=180_i32)?);
                let c_a = vec![
                    Node::new(NodeId(10), 100.0, 100.0, NodeType::Corner),
                    Node::new(NodeId(11), 320.0, 100.0, NodeType::Corner),
                    Node::new(NodeId(12), 320.0, 320.0, NodeType::Corner),
                    Node::new(NodeId(13), 100.0, 320.0, NodeType::Corner),
                ];
                let c_b = vec![
                    Node::new(NodeId(20), 160.0 + dx, 160.0 + dy, NodeType::Corner),
                    Node::new(NodeId(21), 380.0 + dx, 160.0 + dy, NodeType::Corner),
                    Node::new(NodeId(22), 380.0 + dx, 380.0 + dy, NodeType::Corner),
                    Node::new(NodeId(23), 160.0 + dx, 380.0 + dy, NodeType::Corner),
                ];
                let mut next_nid = 100_u64;
                let inter = intersect_contours(
                    std::slice::from_ref(&c_a),
                    std::slice::from_ref(&c_b),
                    &mut next_nid,
                );
                let diff = subtract_contours(
                    std::slice::from_ref(&c_a),
                    std::slice::from_ref(&c_b),
                    &mut next_nid,
                );
                for n in inter.iter().chain(diff.iter()).flatten() {
                    assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
                }
                let mut pair = vec![c_a.clone(), c_b.clone()];
                let mut closed = vec![true, true];
                let _ = remove_overlap_in_contours(&mut pair, &mut closed, &[], &mut next_nid);
                let gcs = vec![
                    grafia::core::GlyphContour::new(ContourId(0), c_a),
                    grafia::core::GlyphContour::new(ContourId(1), c_b),
                ];
                let regs = compute_shape_builder_regions(&gcs);
                if !regs.is_empty() {
                    let op = if u.arbitrary()? {
                        ShapeBuilderOp::Merge
                    } else {
                        ShapeBuilderOp::Erase
                    };
                    let _ = grafia::core::apply_shape_builder_regions_to_contours(
                        &gcs,
                        &[regs[0].region_id],
                        op,
                        &mut next_nid,
                    );
                }
                let sc = [SmartCornerSpec {
                    node_id: NodeId(10),
                    radius_upm: f64::from(u.int_in_range(-50..=500_i32)?),
                }];
                let cornered = evaluate_smart_corner_contours(&gcs, &sc, &mut next_nid);
                let sym = RadialSymmetrySpec {
                    fold_count: u.int_in_range(1..=12_u8)?,
                    dihedral_mirror: u.arbitrary()?,
                    center: FontPoint::new(240.0, 240.0),
                };
                let sym_out = compute_radial_symmetry_contours(&cornered, &sym, &mut next_nid);
                for n in sym_out.iter().flat_map(|c| &c.nodes) {
                    assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
                }
                let mut knife_c = pair.clone();
                let _ = grafia::core::knife_add_nodes_in_layer(
                    &mut knife_c,
                    &closed,
                    FontPoint::new(50.0, 200.0),
                    FontPoint::new(420.0, 220.0),
                    &mut next_nid,
                );
                let mr = grafia::core::interpolate_magic_replace_contour_pair(
                    &gcs[0],
                    &gcs[1],
                    f64::from(u.int_in_range(-10..=110_i32)?) * 0.01,
                    ContourId(77),
                );
                for n in &mr.nodes {
                    assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
                }
                let halo = grafia::core::build_expanded_knockout_halo_nodes(
                    &gcs,
                    f64::from(u.int_in_range(-10..=40_i32)?),
                    &mut next_nid,
                );
                for n in halo.iter().flatten() {
                    assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
                }
            }
            // Domain 2: Adversarial W3C/Kinetic SVG & .grafia.json / CanvasDocumentScene Roundtrip & Tamper Fuzzing
            2 => {
                let evil_names = [
                    "layer\" onload=\"alert(1)",
                    "g'><script>evil()</script>",
                    "normal_layer_1",
                    "laag\u{0000}\u{0007}ctrl",
                ];
                let chosen_name = evil_names[u.int_in_range(0..=evil_names.len() - 1)?];
                let sub = CanvasColorSublayer {
                    id: 1,
                    name: chosen_name.to_owned(),
                    contours: app.state.glyph.contours.clone(),
                    paint: ColorLayerPaint::Solid {
                        rgba: [40, 120, 220, 255],
                    },
                    opacity: 0.85,
                    visible: true,
                    locked: false,
                };
                let svg_out = export_kinetic_symbol_svg(&[sub], &[SymbolLayerTag::default()]);
                assert!(!svg_out.contains("<script>"));
                assert!(!svg_out.contains("onload=\"alert"));
                if !app.state.glyph.contours.is_empty() {
                    let parsed = import_w3c_icon_svg(&svg_out);
                    assert!(parsed.is_ok());
                }
                let scene = app.state.export_document_scene();
                app.state.load_document_scene(scene);
            }
            // Domain 3: All 20 Tools x In-Flight Drag Cancel x Undo/Redo Time-Travel x Glyphs4Typography Lock
            3 => {
                let lock_g4 = u.arbitrary()?;
                app.state.apply_surface_profile(if lock_g4 {
                    CanvasSurfaceProfile::Glyphs4Typography
                } else {
                    CanvasSurfaceProfile::FullVectorStudio
                });
                let tool = all_tools[u.int_in_range(0..=all_tools.len() - 1)?];
                app.state.activate_tool(tool);
                if u.arbitrary()? {
                    app.state.view_mode = CanvasViewMode::LiquidGlass;
                    app.state.show_smart_corner_pins = true;
                    app.state.enforce_active_surface_profile();
                }
                let before = app.state.snapshot();
                app.state.select_all_nodes();
                app.state.record_drag_start();
                let dx = f64::from(u.int_in_range(-25..=25_i32)?);
                let dy = f64::from(u.int_in_range(-25..=25_i32)?);
                app.state.apply_node_displacement(dx, dy, false);
                app.state.record_mutation("Fuzz Nudge", before);
                if u.arbitrary()? {
                    let _ = app.state.undo();
                }
                if u.arbitrary()? {
                    let _ = app.state.redo();
                }
                if lock_g4 {
                    assert!(app.state.active_tool.is_glyphs4_typography_tool());
                    assert_ne!(app.state.view_mode, CanvasViewMode::LiquidGlass);
                    assert!(!app.state.show_smart_corner_pins);
                    assert!(app.state.compute_smart_corner_radius_pins().is_empty());
                }
                app.state
                    .apply_surface_profile(CanvasSurfaceProfile::FullVectorStudio);
            }
            // Domain 4: Headless Rasterizers (tiny-skia, COLRv1 Gradients/Masks, vitrea Liquid Glass & Sauvola Auto-Trace)
            4 => {
                let w = u.int_in_range(0..=48_u32)?;
                let h = u.int_in_range(0..=48_u32)?;
                let pix = rasterize_canvas_subregion(&app.state, &theme, w, h);
                assert_eq!(pix.width(), w.max(1));
                assert_eq!(pix.height(), h.max(1));

                let stops = vec![
                    GradientStop::new(0.0, [255, 0, 0, 255]),
                    GradientStop::new(0.5, [0, 255, 0, 200]),
                    GradientStop::new(1.0, [0, 0, 255, 255]),
                ];
                let subs = vec![
                    CanvasColorSublayer {
                        id: 1,
                        name: "Mask".into(),
                        contours: app.state.glyph.contours.clone(),
                        paint: ColorLayerPaint::ClippingMask,
                        opacity: 1.0,
                        visible: true,
                        locked: false,
                    },
                    CanvasColorSublayer {
                        id: 2,
                        name: "Grad".into(),
                        contours: app.state.glyph.contours.clone(),
                        paint: ColorLayerPaint::LinearGradient {
                            p0: FontPoint::new(0.0, 0.0),
                            p1: FontPoint::new(500.0, 500.0),
                            stops,
                            spread: GradientSpread::Reflect,
                        },
                        opacity: 0.9,
                        visible: true,
                        locked: false,
                    },
                ];
                let vp = app.state.active_slot_viewport();
                let col_buf = rasterize_color_sublayers_rgba(&subs, &vp, 24, 24);
                assert_eq!(col_buf.len(), 24 * 24 * 4);

                let lg_cfg = LiquidGlassRenderConfig {
                    dome_radius_upm: f64::from(u.int_in_range(-20..=200_i32)?),
                    smooth_union_k_upm: f64::from(u.int_in_range(-10..=150_i32)?),
                    ior_base: if u.arbitrary()? { f32::NAN } else { 1.52 },
                    chromatic_dispersion: 0.03,
                    specular_intensity: 1.1,
                    tint_rgba: [120, 180, 255, 180],
                };
                let lg_buf = rasterize_liquid_glass_rgba(
                    &app.state.glyph.contours,
                    &lg_cfg,
                    &vp,
                    Some(FontPoint::new(250.0, 350.0)),
                    true,
                    16,
                    16,
                );
                assert_eq!(lg_buf.len(), 16 * 16 * 4);

                let mut bg_px = vec![255_u8; 16 * 16 * 4];
                for y in 4..12 {
                    for x in 4..12 {
                        let idx = (y * 16 + x) * 4;
                        bg_px[idx..idx + 4].copy_from_slice(&[20, 20, 20, 255]);
                    }
                }
                let bg = CanvasBackgroundImage::new(bg_px, 16, 16);
                let trace_cfg = AutoTraceConfig {
                    threshold_mode: if u.arbitrary()? {
                        AutoTraceThresholdMode::GlobalLuminance(128)
                    } else {
                        AutoTraceThresholdMode::AdaptiveLocal {
                            window_radius_px: 4,
                            bias_k: 0.15,
                        }
                    },
                    ..Default::default()
                };
                let traced = trace_background_image(&bg, &trace_cfg);
                for n in traced.iter().flat_map(|c| &c.nodes) {
                    assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
                }
            }
            // Domain 5: Studio Host Tab Switching, S-Pen 6-DoF & Auto-Save Debounce
            _ => {
                let tab_idx = u.int_in_range(0..=app.host.open_tabs.len().saturating_sub(1))?;
                app.host
                    .load_tab_onto_canvas(tab_idx, &mut app.state, &mut app.theme);
                let spen = demo_app::demo_host_shell::studio_persistence_io::SPen6DofSample {
                    pressure: if u.arbitrary()? { f64::NAN } else { 0.75 },
                    tilt_x_deg: f64::from(u.int_in_range(-90..=90_i32)?),
                    tilt_y_deg: f64::from(u.int_in_range(-90..=90_i32)?),
                    timestamp_sec: 12.5,
                };
                let _ = app
                    .host
                    .apply_spen_6dof_to_active_stroke(spen, &mut app.state);
                let _ = app.host.poll_debounced_autosave(&app.state);
            }
        }
        assert!(
            app.state.validate_invariants().is_ok(),
            "Full-Codebase arbtest Torture-Suite invariant breach: {:?}",
            app.state.validate_invariants()
        );
        Ok(())
    })
    .budget_ms(350);
}

const TORTURE_FLOATS: [f64; 15] = [
    0.0,
    -0.0,
    1.0,
    -1.0,
    0.5,
    1.0e-12,
    -1.0e-12,
    350.0,
    -350.0,
    99_999.0,
    1.0e250,
    -1.0e250,
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
];

fn pick_f64(u: &mut arbtest::arbitrary::Unstructured<'_>) -> arbtest::arbitrary::Result<f64> {
    Ok(TORTURE_FLOATS[u.int_in_range(0..=TORTURE_FLOATS.len() - 1)?])
}

fn pick_f32(u: &mut arbtest::arbitrary::Unstructured<'_>) -> arbtest::arbitrary::Result<f32> {
    let vals = [
        0.0_f32,
        -0.0,
        1.0,
        -1.0,
        40.0,
        240.0,
        640.0,
        -1.0e6,
        1.0e6,
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
    ];
    Ok(vals[u.int_in_range(0..=vals.len() - 1)?])
}

fn pick_finite_f32(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<f32> {
    let vals = [0.0_f32, -0.0, 1.0, -1.0, 40.0, 240.0, 640.0, -1.0e5, 1.0e5];
    Ok(vals[u.int_in_range(0..=vals.len() - 1)?])
}

fn chamber_1_egui_events_and_dispatcher(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
    ctx: &egui::Context,
    sim_time: &mut f64,
    state: &mut GrafiaCanvasState,
    theme: &GrafiaTheme,
) -> arbtest::arbitrary::Result<()> {
    use egui::{Event, Key, Modifiers as EMods, PointerButton, Pos2, RawInput, Rect, TouchPhase};
    use grafia::adapters::{GrafiaCanvasWidget, InputDispatcher};

    let keys = [
        Key::Escape,
        Key::Enter,
        Key::Tab,
        Key::Backspace,
        Key::Delete,
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::V,
        Key::P,
        Key::C,
        Key::E,
        Key::Z,
        Key::A,
    ];
    let mut events = Vec::new();
    let count = u.int_in_range(1..=6_usize)?;
    for _ in 0..count {
        let mods = EMods {
            alt: u.arbitrary()?,
            ctrl: u.arbitrary()?,
            shift: u.arbitrary()?,
            mac_cmd: u.arbitrary()?,
            command: u.arbitrary()?,
        };
        let pos = Pos2::new(pick_finite_f32(u)?, pick_finite_f32(u)?);
        match u.int_in_range(0..=6)? {
            0 => events.push(Event::PointerButton {
                pos,
                button: if u.arbitrary()? {
                    PointerButton::Primary
                } else {
                    PointerButton::Secondary
                },
                pressed: u.arbitrary()?,
                modifiers: mods,
            }),
            1 => events.push(Event::PointerMoved(pos)),
            2 => events.push(Event::Key {
                key: keys[u.int_in_range(0..=keys.len() - 1)?],
                physical_key: None,
                pressed: u.arbitrary()?,
                repeat: false,
                modifiers: mods,
            }),
            3 => events.push(Event::Zoom(pick_finite_f32(u)?)),
            4 => events.push(Event::Touch {
                device_id: egui::TouchDeviceId(1),
                id: egui::TouchId(u.int_in_range(0..=2_u64)?),
                phase: match u.int_in_range(0..=3)? {
                    0 => TouchPhase::Start,
                    1 => TouchPhase::Move,
                    2 => TouchPhase::End,
                    _ => TouchPhase::Cancel,
                },
                pos,
                force: Some(pick_finite_f32(u)?),
            }),
            5 => events.push(if u.arbitrary()? {
                Event::Copy
            } else {
                Event::Paste("A".into())
            }),
            _ => events.push(Event::Text("O".into())),
        }
    }
    *sim_time += f64::from(u.int_in_range(1..=60_u32)?) * 0.016;
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))),
        events,
        time: Some(*sim_time),
        ..Default::default()
    };
    let nan_events = [
        Event::Zoom(f32::NAN),
        Event::Zoom(f32::INFINITY),
        Event::Zoom(-2.0),
        Event::PointerMoved(Pos2::new(f32::NAN, f32::INFINITY)),
        Event::PointerButton {
            pos: Pos2::new(f32::NAN, 100.0),
            button: PointerButton::Primary,
            pressed: true,
            modifiers: EMods::NONE,
        },
        Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(9),
            phase: TouchPhase::Start,
            pos: Pos2::new(f32::NAN, f32::NEG_INFINITY),
            force: Some(f32::NAN),
        },
    ];
    let mut out = ctx.run_ui(raw, |ui| {
        let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(720.0, 520.0));
        let mut disp = InputDispatcher::for_canvas(state, rect);
        let _ = disp.dispatch_events(&nan_events, ui);
        let _ = GrafiaCanvasWidget::new(state, theme)
            .with_size(egui::vec2(720.0, 520.0))
            .show(ui);
    });
    out.textures_delta.clear();
    let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
    assert!(
        state.viewport.zoom.is_finite()
            && state.viewport.pan_offset.x.0.is_finite()
            && state.viewport.pan_offset.y.0.is_finite(),
        "Viewport must remain finite after NaN/extreme events"
    );
    Ok(())
}

fn chamber_2_cagd_curve_surgery(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        add_extremes_to_contours, add_inflection_points_to_contours, add_offcurve_in_contour,
        apply_cubic_segment_belly_drag, apply_cubic_segment_belly_drag_with_alt,
        compute_contours_curvature_comb_spines, compute_contours_curvature_heatmap_envelopes,
        convert_contour_to_cubic, convert_contour_to_quadratic, convert_cubic_to_hobby_in_contour,
        convert_hobby_or_euler_in_contour, cut_open_delete_nodes, extract_segments,
        find_cubic_inflection_points, heal_delete_nodes, remove_offcurve_in_contour,
        slide_on_curve_node_along_contour, split_contour_segment,
    };

    let v1 = pick_f64(u)?;
    let v2 = pick_f64(u)?;
    let mut base = vec![
        Node::new(NodeId(1), 100.0, 100.0, NodeType::Smooth),
        Node::new(NodeId(2), 180.0, 320.0, NodeType::OffCurve),
        Node::new(NodeId(3), 360.0, 320.0, NodeType::OffCurve),
        Node::new(NodeId(4), 440.0, 100.0, NodeType::Smooth),
        Node::new(NodeId(5), 360.0, -80.0, NodeType::OffCurve),
        Node::new(NodeId(6), 180.0, -80.0, NodeType::OffCurve),
    ];
    let closed = u.arbitrary()?;
    let mut next_nid = 500_u64;

    let mut q_nodes = base.clone();
    let _ = convert_contour_to_quadratic(&mut q_nodes, closed, v1, &[], &mut next_nid);
    let _ = convert_contour_to_cubic(&mut q_nodes, closed, v1, &[], &mut next_nid);
    let _ = convert_cubic_to_hobby_in_contour(&mut q_nodes, closed, &[]);
    let _ = convert_hobby_or_euler_in_contour(
        &mut q_nodes,
        closed,
        &[],
        (true, true),
        v1,
        &[0.0, 500.0, 700.0],
        &mut next_nid,
    );

    let segs = extract_segments(&base, closed);
    if let Some(&seg) = segs.first() {
        let mut drag_c = base.clone();
        let init_h = (FontPoint::new(180.0, 320.0), FontPoint::new(360.0, 320.0));
        apply_cubic_segment_belly_drag(&mut drag_c, closed, seg, v1, init_h, (v2, v1));
        apply_cubic_segment_belly_drag_with_alt(
            &mut drag_c,
            closed,
            seg,
            v1,
            init_h,
            (v2, v1),
            u.arbitrary()?,
        );
        let mut split_c = base.clone();
        let t_safe = if v1.is_finite() {
            v1.clamp(0.05, 0.95)
        } else {
            0.5
        };
        let _ = split_contour_segment(&mut split_c, seg, t_safe, &mut next_nid);
    }

    let mut deg_c = base.clone();
    let _ = add_offcurve_in_contour(&mut deg_c, closed, &[NodeId(1)], &mut next_nid);
    let _ = remove_offcurve_in_contour(&mut deg_c, closed, &[NodeId(2)]);
    let _ =
        slide_on_curve_node_along_contour(&mut deg_c, closed, NodeId(1), FontPoint::new(v1, v2));
    let mut heal_c = base.clone();
    heal_delete_nodes(&mut heal_c, closed, &[NodeId(4)], &mut next_nid);
    let mut cut_c = base.clone();
    cut_open_delete_nodes(&mut cut_c, &[NodeId(4)]);

    let mut cs = vec![base.clone()];
    let mut cfs = vec![closed];
    let _ = add_extremes_to_contours(&mut cs, &mut cfs, &[], u.arbitrary()?, &mut next_nid, v1);
    let _ = add_inflection_points_to_contours(&mut cs, &cfs, &[], &mut next_nid, v1);
    let gcs = vec![GlyphContour::new(ContourId(0), std::mem::take(&mut base))];
    let _ = compute_contours_curvature_comb_spines(&gcs, 16, v1);
    let _ = compute_contours_curvature_heatmap_envelopes(&gcs, 16, v1);
    let _ = find_cubic_inflection_points(
        0,
        0,
        FontPoint::new(0.0, 0.0),
        FontPoint::new(v1, v2),
        FontPoint::new(v2, v1),
        FontPoint::new(300.0, 0.0),
    );
    Ok(())
}

fn chamber_3_multi_master_and_stems(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        adjust_structural_stem_in_contours, auto_match_contours_to_companion,
        compute_icon_optical_balance, compute_master_compatibility_report,
        compute_master_kinks_and_crossings_for_layers, compute_measurement_rainbow_quads,
        detect_structural_stems_in_contours, evaluate_curved_master_contour_nodes,
        CompanionMasterLayer, StemAdjustmentMode,
    };

    let t_val = pick_f64(u)?;
    let dx = f64::from(u.int_in_range(-80..=80_i32)?);
    let c0 = vec![
        Node::new(NodeId(1), 50.0, 0.0, NodeType::Corner),
        Node::new(NodeId(2), 140.0, 0.0, NodeType::Corner),
        Node::new(NodeId(3), 140.0, 600.0, NodeType::Corner),
        Node::new(NodeId(4), 50.0, 600.0, NodeType::Corner),
    ];
    let mut c1 = vec![
        Node::new(NodeId(11), 60.0 + dx, 0.0, NodeType::Corner),
        Node::new(NodeId(12), 190.0 + dx, 0.0, NodeType::Corner),
        Node::new(NodeId(13), 190.0 + dx, 620.0, NodeType::Corner),
        Node::new(NodeId(14), 60.0 + dx, 620.0, NodeType::Corner),
    ];
    if u.arbitrary()? {
        c1.reverse();
    }
    let comp = CompanionMasterLayer {
        id: 2,
        name: "Bold".into(),
        color_rgba: [120, 140, 220, 180],
        contours: vec![c1.clone()],
        closed_flags: vec![true],
        anchors: Vec::new(),
        editable: true,
    };
    let active_gc = vec![GlyphContour::new(ContourId(0), c0.clone())];
    let _ = compute_master_compatibility_report(&active_gc, &[], std::slice::from_ref(&comp));
    let _ = compute_master_kinks_and_crossings_for_layers(&active_gc, std::slice::from_ref(&comp));
    let mut match_gc = active_gc.clone();
    let _ = auto_match_contours_to_companion(&mut match_gc, &comp);

    let link = CurvedTrajectoryLink {
        node_id: NodeId(1),
        companion_layer_index: 0,
        control1: FontPoint::new(100.0, 120.0),
        control2: if u.arbitrary()? {
            Some(FontPoint::new(120.0, 180.0))
        } else {
            None
        },
    };
    if let Some(interp) = evaluate_curved_master_contour_nodes(&c0, &c1, 0, &[link], t_val) {
        for n in interp {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    let stems = detect_structural_stems_in_contours(&active_gc);
    if let Some(st) = stems.first() {
        let mut sc = vec![c0];
        let mode = match u.int_in_range(0..=2)? {
            0 => StemAdjustmentMode::SymmetricCenter,
            1 => StemAdjustmentMode::LockLeft,
            _ => StemAdjustmentMode::LockRight,
        };
        let _ = adjust_structural_stem_in_contours(&mut sc, &[true], st, pick_f64(u)?, mode, 0.0);
    }
    let _ = compute_measurement_rainbow_quads(&active_gc);
    let _ = compute_icon_optical_balance(&active_gc);
    Ok(())
}

fn chamber_4_hinting_hoi_and_brushes(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        bresenham_pixel_cells, compute_hoi_overlay_geometry, compute_pixel_preview_cells_upm,
        fit_calligraphic_brush_stroke, fit_freehand_contour_nodes, grid_fit_contour_nodes,
        grid_fit_coord_upm, simplify_polyline_rdp, CalligraphicNibSpec, CalligraphicSample,
        HoiSiblingContours,
    };

    let v1 = pick_f64(u)?;
    let v2 = pick_f64(u)?;
    let hint = PostScriptHint {
        id: 1,
        axis: if u.arbitrary()? {
            PostScriptHintAxis::Horizontal
        } else {
            PostScriptHintAxis::Vertical
        },
        origin_upm: v1,
        width_upm: v2,
        is_ghost: u.arbitrary()?,
        top_ghost: u.arbitrary()?,
        start_node: None,
        end_node: None,
        selected: false,
    };
    let w = hint.effective_width_upm();
    let (lo, hi) = hint.span_upm();
    assert!(w.is_finite() && lo.is_finite() && hi.is_finite());
    let _ = hint.telemetry_pill_label();
    let _ = hint.hit_test_upm(FontPoint::new(v1, v2), v2.abs());

    let ppem = u.int_in_range(0..=256_u16)?;
    let mode = match u.int_in_range(0..=5)? {
        0 => TrueTypeRoundingGrid::ToGrid,
        1 => TrueTypeRoundingGrid::ToHalfGrid,
        2 => TrueTypeRoundingGrid::ToDoubleGrid,
        3 => TrueTypeRoundingGrid::DownToGrid,
        4 => TrueTypeRoundingGrid::UpToGrid,
        _ => TrueTypeRoundingGrid::Off,
    };
    let fitted = grid_fit_coord_upm(v1, u.int_in_range(0..=2048_u16)?, ppem, mode);
    assert!(fitted.is_finite());

    let nodes = vec![
        Node::new(NodeId(1), 50.0, 0.0, NodeType::Corner),
        Node::new(NodeId(2), 200.0, 0.0, NodeType::Corner),
        Node::new(NodeId(3), 200.0, 500.0, NodeType::Corner),
        Node::new(NodeId(4), 50.0, 500.0, NodeType::Corner),
    ];
    let tt_ins = TrueTypeVisualInstruction {
        id: 1,
        kind: TrueTypeInstructionKind::Delta,
        source_node: None,
        target_node: NodeId(1),
        ppem,
        round_mode: mode,
        stem_index: None,
        zone_index: None,
        delta_pixels: v2,
        x_axis: u.arbitrary()?,
        selected: false,
    };
    let gf = grid_fit_contour_nodes(&nodes, 1000, ppem, true, &[tt_ins]);
    for n in &gf {
        assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
    }
    let gcs = vec![GlyphContour::new(ContourId(0), nodes)];
    let _ = compute_pixel_preview_cells_upm(&gcs, 1000, ppem);

    let hoi_sib = HoiSiblingContours {
        layer_names: vec!["L0".into(), "L1".into()],
        contours_per_layer: vec![gcs.clone(), gcs],
    };
    let _ = compute_hoi_overlay_geometry(&[], Some(&hoi_sib));

    let _ = bresenham_pixel_cells(
        (0, 0),
        (u.int_in_range(-20..=20)?, u.int_in_range(-20..=20)?),
    );
    let pts = vec![
        FontPoint::new(0.0, 0.0),
        FontPoint::new(50.0, 120.0),
        FontPoint::new(140.0, 80.0),
        FontPoint::new(220.0, 190.0),
    ];
    let _ = simplify_polyline_rdp(&pts, v1);
    let mut next_nid = 900_u64;
    let _ = fit_freehand_contour_nodes(&pts, u.arbitrary()?, &mut next_nid);
    let nib = CalligraphicNibSpec {
        min_width_upm: v1,
        max_width_upm: v2,
        base_angle_deg: v1,
        tilt_influence: v2,
    };
    let samples = vec![
        CalligraphicSample {
            pos: FontPoint::new(0.0, 0.0),
            pressure: v1,
            tilt_x: v2,
            tilt_y: v1,
        },
        CalligraphicSample {
            pos: FontPoint::new(120.0, 180.0),
            pressure: 0.8,
            tilt_x: 15.0,
            tilt_y: -10.0,
        },
        CalligraphicSample {
            pos: FontPoint::new(260.0, 60.0),
            pressure: 0.4,
            tilt_x: -20.0,
            tilt_y: 25.0,
        },
    ];
    if let Some(c) = fit_calligraphic_brush_stroke(nib, &samples) {
        for n in &c.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    Ok(())
}

fn chamber_5_kinetic_effects_and_baker(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        bake_liquid_glass_to_colrv1_sublayers, evaluate_kinetic_glyph_contours,
        evaluate_motion_path_pose_at_ratio, trim_contour_by_arc_ratio, BounceDirection,
        KineticLayerScope, KineticPlaybackMode, KineticSymbolEffect, KineticTimelineState,
        LiquidGlassRenderConfig, ReplaceFallback, ScaleDirection, SymbolLayerTag, WiggleAxis,
    };

    let v1 = pick_f64(u)?;
    let v2 = pick_f64(u)?;
    let c0 = GlyphContour::new(
        ContourId(0),
        vec![
            Node::new(NodeId(1), 100.0, 100.0, NodeType::Corner),
            Node::new(NodeId(2), 400.0, 100.0, NodeType::Corner),
            Node::new(NodeId(3), 400.0, 400.0, NodeType::Corner),
            Node::new(NodeId(4), 100.0, 400.0, NodeType::Corner),
        ],
    );
    let scope = if u.arbitrary()? {
        KineticLayerScope::ByLayer
    } else {
        KineticLayerScope::WholeSymbol
    };
    let effects = [
        KineticSymbolEffect::Pulse { scope },
        KineticSymbolEffect::Bounce {
            direction: BounceDirection::Up,
            scope,
        },
        KineticSymbolEffect::VariableColor {
            cumulative: u.arbitrary()?,
            reversing: u.arbitrary()?,
            dim_inactive: u.arbitrary()?,
        },
        KineticSymbolEffect::Scale {
            direction: ScaleDirection::Down,
            scope,
        },
        KineticSymbolEffect::Appear {
            direction: BounceDirection::Up,
            draw_on: u.arbitrary()?,
            scope,
        },
        KineticSymbolEffect::Disappear {
            direction: BounceDirection::Down,
            draw_off: u.arbitrary()?,
            scope,
        },
        KineticSymbolEffect::Wiggle {
            axis: WiggleAxis::CustomAngle(v1),
            scope,
        },
        KineticSymbolEffect::Rotate {
            clockwise: u.arbitrary()?,
            scope,
        },
        KineticSymbolEffect::Breathe {
            pulse_opacity: u.arbitrary()?,
            scope,
        },
        KineticSymbolEffect::MagicReplace {
            fallback: ReplaceFallback::DownUp,
            scope,
            target_contours: vec![c0.clone()],
        },
    ];
    let eff = effects[u.int_in_range(0..=effects.len() - 1)?].clone();
    let modes = [
        KineticPlaybackMode::OneShot,
        KineticPlaybackMode::Repeating {
            repeat_delay_phase: v2,
        },
        KineticPlaybackMode::Continuous,
        KineticPlaybackMode::VariableValue(v1),
    ];
    let mode = modes[u.int_in_range(0..=modes.len() - 1)?];
    let t_eff = mode.effective_phase(v1);
    assert!(t_eff.is_finite() && (0.0..=1.0).contains(&t_eff));
    let timeline = KineticTimelineState {
        effect: eff,
        phase_t: t_eff,
        speed_multiplier: 1.0,
        playing: true,
        looping: true,
        playback_mode: mode,
    };
    let evaluated = evaluate_kinetic_glyph_contours(
        std::slice::from_ref(&c0),
        &[SymbolLayerTag::default()],
        &[],
        &timeline,
    );
    for (gc, alpha) in &evaluated {
        assert!(alpha.is_finite());
        for n in &gc.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    let trimmed = trim_contour_by_arc_ratio(&c0, v1, v2, u.arbitrary()?);
    for n in &trimmed.nodes {
        assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
    }
    if let Some((pt, ang)) = evaluate_motion_path_pose_at_ratio(&c0, v1) {
        assert!(pt.x.0.is_finite() && pt.y.0.is_finite() && ang.is_finite());
    }
    let baked = bake_liquid_glass_to_colrv1_sublayers(
        std::slice::from_ref(&c0),
        &LiquidGlassRenderConfig {
            dome_radius_upm: v1,
            smooth_union_k_upm: v2,
            ior_base: pick_f32(u)?,
            chromatic_dispersion: pick_f32(u)?,
            specular_intensity: pick_f32(u)?,
            tint_rgba: [120, 200, 255, 220],
        },
    );
    for sub in &baked {
        assert!(sub.opacity.is_finite());
    }
    Ok(())
}

fn chamber_6_and_7_text_rulers_and_controllers(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
    state: &mut GrafiaCanvasState,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        compute_ruler_tick_steps_upm, import_w3c_icon_svg, snap_vector_45_degrees, CanvasIntent,
        CanvasIntentMask, CanvasRotaryChannel, ScreenPoint, StylusAccessoryEvent,
    };

    let zoom = pick_f32(u)?;
    let (minor, major) = compute_ruler_tick_steps_upm(zoom);
    assert!(minor.is_finite() && major.is_finite() && minor > 0.0 && major >= minor);

    let (sdx, sdy) = snap_vector_45_degrees(pick_f64(u)?, pick_f64(u)?);
    assert!(sdx.is_finite() && sdy.is_finite());

    let dir = if u.arbitrary()? {
        WritingDirection::TopToBottom
    } else {
        WritingDirection::LeftToRight
    };
    state.set_writing_direction(dir);
    let _ = state.adjust_left_kerning(match u.int_in_range(0..=3)? {
        0 => i32::MIN,
        1 => i32::MAX,
        2 => -50,
        _ => 50,
    });

    // Mutational adversarial SVG & JSON byte fuzzing
    let raw_len = u.int_in_range(0..=64_usize)?;
    let mut fuzz_bytes = vec![0_u8; raw_len];
    u.fill_buffer(&mut fuzz_bytes)?;
    let fuzz_str = String::from_utf8_lossy(&fuzz_bytes);
    let _ = import_w3c_icon_svg(&fuzz_str);
    let wrapped_svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{fuzz_str}\"><g transform=\"{fuzz_str}\"><path d=\"{fuzz_str}\"/></g></svg>"
    );
    let _ = import_w3c_icon_svg(&wrapped_svg);
    let _ = serde_json::from_str::<CanvasDocumentScene>(&fuzz_str);

    for ch in CanvasRotaryChannel::ALL {
        let _ = state.step_rotary_encoder(ch, pick_f64(u)?);
    }
    let intent = CanvasIntent::ALL[u.int_in_range(0..=CanvasIntent::ALL.len() - 1)?];
    state.set_intent_latched(intent, u.arbitrary()?);
    state.set_external_intents(CanvasIntentMask::from_intent(intent));
    let _ = state.dispatch_stylus_accessory_event(match u.int_in_range(0..=2)? {
        0 => StylusAccessoryEvent::DoubleTap,
        1 => StylusAccessoryEvent::Squeeze {
            pos: ScreenPoint::new(pick_f32(u)?, pick_f32(u)?),
        },
        _ => StylusAccessoryEvent::BarrelHold(u.arbitrary()?),
    });
    let tel = state.controller_telemetry();
    assert!(tel.primary_rotary.normalized_ratio.is_finite());
    state.clear_external_intents();
    Ok(())
}

fn chamber_8_full_overlay_multiview_stress(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
    ctx: &egui::Context,
    sim_time: &mut f64,
    state: &mut GrafiaCanvasState,
    theme: &GrafiaTheme,
) -> arbtest::arbitrary::Result<()> {
    use grafia::adapters::{CanvasViewMode, GrafiaCanvasWidget};

    let all_on = u.arbitrary()?;
    state.show_master_compatibility = all_on;
    state.show_extra_nodes = all_on;
    state.show_node_coordinates = all_on;
    state.show_background_nodes = all_on;
    state.show_component_piece_frames = all_on;
    state.show_hoi_diamonds = all_on;
    state.show_tunni_lines = all_on;
    state.show_selection_info_hud = all_on;
    state.show_smart_corner_pins = all_on;
    state.curve_harmony.show_curvature_comb = all_on;
    state.curve_harmony.show_outline_audit = all_on;
    state.curve_harmony.show_measurement_rainbow = all_on;
    state.curve_harmony.show_optical_rhythm_fill = all_on;
    state.curve_harmony.show_stem_gauge = all_on;
    state.curve_harmony.show_visual_centroid = all_on;
    state.show_mark_cloud = all_on;
    state.show_rulers = all_on;
    state.show_guides = all_on;
    state.show_grid = all_on;
    state.show_bounding_box = all_on;
    state.show_bounding_box_slanted = all_on;
    state.show_pixel_preview_ppem = if all_on {
        Some(u.int_in_range(8..=48_u16)?)
    } else {
        None
    };
    state.view_mode = match u.int_in_range(0..=3)? {
        0 => CanvasViewMode::EditWireframe,
        1 => CanvasViewMode::PreviewFilled,
        2 => CanvasViewMode::ShapeThumbnail,
        _ => CanvasViewMode::LiquidGlass,
    };
    *sim_time += 0.016;
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(640.0, 480.0),
        )),
        time: Some(*sim_time),
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| {
        let _ = GrafiaCanvasWidget::new(state, theme)
            .with_size(egui::vec2(600.0, 440.0))
            .show(ui);
    });
    out.textures_delta.clear();
    let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
    let pix = grafia::adapters::rasterize_canvas_subregion(state, theme, 96, 72);
    assert_eq!((pix.width(), pix.height()), (96, 72));
    let preview_pix = grafia::render::rasterize_preview_panel(
        state,
        &grafia::render::PreviewPanelConfig::default(),
        120,
        48,
    );
    assert_eq!((preview_pix.width(), preview_pix.height()), (120, 48));
    Ok(())
}

#[test]
fn tc_maturity_018_fase13_eight_chamber_full_codebase_arbtest_torture_harvester() {
    let theme = GrafiaTheme::sonoma_default();

    arbtest::arbtest(|u| {
        let ctx = egui::Context::default();
        let mut sim_time = 1.0_f64;
        let mut state = match u.int_in_range(0..=2)? {
            0 => GrafiaCanvasState::init_glyph_o(),
            1 => GrafiaCanvasState::init_glyph_a(),
            _ => GrafiaCanvasState::new(theme.clone()),
        };
        let steps = u.int_in_range(1..=4_usize)?;
        for _ in 0..steps {
            match u.int_in_range(0..=6)? {
                0 => chamber_1_egui_events_and_dispatcher(
                    u,
                    &ctx,
                    &mut sim_time,
                    &mut state,
                    &theme,
                )?,
                1 => chamber_2_cagd_curve_surgery(u)?,
                2 => chamber_3_multi_master_and_stems(u)?,
                3 => chamber_4_hinting_hoi_and_brushes(u)?,
                4 => chamber_5_kinetic_effects_and_baker(u)?,
                5 => chamber_6_and_7_text_rulers_and_controllers(u, &mut state)?,
                _ => chamber_8_full_overlay_multiview_stress(
                    u,
                    &ctx,
                    &mut sim_time,
                    &mut state,
                    &theme,
                )?,
            }
            assert!(
                state.validate_invariants().is_ok(),
                "Fase 13 8-Chamber arbtest invariant breach: {:?}",
                state.validate_invariants()
            );
        }
        Ok(())
    })
    .budget_ms(1500);
}

fn chamber_9_autotrace_strokes_symmetry_knockout_and_shapebuilder(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        apply_knockout_halo_masks_to_sublayers, apply_shape_builder_regions_to_contours,
        audit_and_normalize_icon_contours, build_expanded_knockout_halo_nodes,
        compute_optical_oblique_contours, compute_radial_symmetry_contours,
        compute_shape_builder_regions, compute_variable_width_handle_pins,
        expand_single_contour_stroke, expand_variable_width_contour,
        resolve_sublayers_for_color_mode, trace_background_image, AutoTraceConfig,
        AutoTraceThresholdMode, ContourStrokeStyle, LineCapStyle, LineJoinStyle,
        RadialSymmetrySpec, ShapeBuilderOp, StrokePosition, SymbolColorRenderingMode,
        SymbolHierarchyLevel, SymbolLayerTag, VariableWidthStrokeSpec, WidthNodeSample,
    };
    use grafia::tokens::CanvasBackgroundImage;

    let v1 = pick_f64(u)?;
    let v2 = pick_f64(u)?;
    let mut next_cid = 20_000_usize;
    let mut next_nid = 80_000_u64;

    // 1. Auto-trace with adversarial RGBA dimensions, truncated buffers, NaN Sauvola & collinear/NaN homography
    let (w, h) = match u.int_in_range(0..=4)? {
        0 => (0_u32, 0_u32),
        1 => (1_u32, 1_u32),
        2 => (2_u32, 2_u32),
        3 => (8_u32, 8_u32),
        _ => (12_u32, 8_u32),
    };
    let expected_len = (w as usize) * (h as usize) * 4;
    let pixels = if u.arbitrary()? && expected_len >= 4 {
        // Deliberately truncated or checkerboard RGBA buffer
        if u.arbitrary()? {
            vec![0_u8; 4]
        } else {
            (0..expected_len)
                .map(|i| if (i / 4) % 2 == 0 { 0_u8 } else { 255_u8 })
                .collect()
        }
    } else {
        vec![if u.arbitrary()? { 0_u8 } else { 255_u8 }; expected_len]
    };
    let bg = CanvasBackgroundImage::new(pixels, w, h);
    let quad = match u.int_in_range(0..=3)? {
        0 => None,
        1 => Some([(0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0)]),
        2 => Some([(v1, v2), (v2, v1), (100.0, 100.0), (0.0, 100.0)]),
        _ => Some([(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)]),
    };
    let trace_cfg = AutoTraceConfig {
        threshold_mode: if u.arbitrary()? {
            AutoTraceThresholdMode::GlobalLuminance(u.arbitrary::<u8>()?)
        } else {
            AutoTraceThresholdMode::AdaptiveLocal {
                window_radius_px: match u.int_in_range(0..=2)? {
                    0 => 0,
                    1 => 3,
                    _ => u16::MAX,
                },
                bias_k: pick_f32(u)?,
            }
        },
        perspective_quad_px: quad,
        invert_polarity: u.arbitrary()?,
        min_speckle_area_px2: pick_f64(u)?,
        rdp_tolerance_px: pick_f64(u)?,
        corner_angle_deg: pick_f64(u)?,
        fit_error_upm: pick_f64(u)?,
        snap_extrema: u.arbitrary()?,
    };
    for gc in trace_background_image(&bg, &trace_cfg) {
        for n in &gc.nodes {
            assert!(
                n.point.x.0.is_finite() && n.point.y.0.is_finite(),
                "AutoTrace emitted non-finite node"
            );
        }
    }

    // 2. Stroke expansion & Variable-width stroke with extreme / NaN / negative widths
    let mut rect_a = GlyphContour::new(
        ContourId(0),
        vec![
            Node::new(NodeId(1), 80.0, 80.0, NodeType::Corner),
            Node::new(NodeId(2), 320.0, 80.0, NodeType::Corner),
            Node::new(NodeId(3), 320.0, 320.0, NodeType::Corner),
            Node::new(NodeId(4), 80.0, 320.0, NodeType::Corner),
        ],
    );
    rect_a.closed = u.arbitrary()?;
    let style = ContourStrokeStyle {
        width: v1,
        height: v2,
        position: match u.int_in_range(0..=2)? {
            0 => StrokePosition::Center,
            1 => StrokePosition::InsideLeft,
            _ => StrokePosition::OutsideRight,
        },
        cap_start: match u.int_in_range(0..=2)? {
            0 => LineCapStyle::Butt,
            1 => LineCapStyle::Round,
            _ => LineCapStyle::Square,
        },
        cap_end: LineCapStyle::Round,
        join: match u.int_in_range(0..=2)? {
            0 => LineJoinStyle::Miter,
            1 => LineJoinStyle::Round,
            _ => LineJoinStyle::Bevel,
        },
    };
    for gc in expand_single_contour_stroke(&rect_a, style, &mut next_cid, &mut next_nid) {
        for n in &gc.nodes {
            assert!(
                n.point.x.0.is_finite() && n.point.y.0.is_finite(),
                "expand_single_contour_stroke emitted non-finite node"
            );
        }
    }

    let vw_spec = VariableWidthStrokeSpec {
        contour_id: ContourId(0),
        samples: vec![
            WidthNodeSample {
                arc_ratio_t: v1,
                width_left_upm: v2,
                width_right_upm: v1,
            },
            WidthNodeSample {
                arc_ratio_t: 0.5,
                width_left_upm: 20.0,
                width_right_upm: v2,
            },
            WidthNodeSample {
                arc_ratio_t: 0.0,
                width_left_upm: -10.0,
                width_right_upm: 15.0,
            },
        ],
        cap_style: LineCapStyle::Round,
    };
    let _ = compute_variable_width_handle_pins(
        std::slice::from_ref(&rect_a),
        std::slice::from_ref(&vw_spec),
    );
    for exp_vw in expand_variable_width_contour(&rect_a, &vw_spec, &mut next_nid) {
        for n in &exp_vw.nodes {
            assert!(
                n.point.x.0.is_finite() && n.point.y.0.is_finite(),
                "expand_variable_width_contour emitted non-finite node"
            );
        }
    }

    // 3. Knockout halo, Color modes, Radial symmetry (0..=255), Optical oblique, Clean & ShapeBuilder
    let rect_b = GlyphContour::new(
        ContourId(1),
        vec![
            Node::new(NodeId(11), 200.0, 200.0, NodeType::Corner),
            Node::new(NodeId(12), 440.0, 200.0, NodeType::Corner),
            Node::new(NodeId(13), 440.0, 440.0, NodeType::Corner),
            Node::new(NodeId(14), 200.0, 440.0, NodeType::Corner),
        ],
    );
    let pair = vec![rect_a.clone(), rect_b.clone()];
    for halo in build_expanded_knockout_halo_nodes(&pair, v1, &mut next_nid) {
        for n in &halo {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    let mut subs = vec![
        CanvasColorSublayer {
            id: 1,
            name: "Base".into(),
            contours: vec![rect_a.clone()],
            paint: ColorLayerPaint::Solid {
                rgba: [30, 80, 220, 255],
            },
            opacity: pick_f32(u)?,
            visible: true,
            locked: false,
        },
        CanvasColorSublayer {
            id: 2,
            name: "Top".into(),
            contours: vec![rect_b],
            paint: ColorLayerPaint::Solid {
                rgba: [220, 40, 40, 255],
            },
            opacity: pick_f32(u)?,
            visible: true,
            locked: false,
        },
    ];
    let tags = vec![
        SymbolLayerTag {
            hierarchy_level: SymbolHierarchyLevel::Primary,
            knockout_margin_upm: v1,
            ..Default::default()
        },
        SymbolLayerTag {
            hierarchy_level: SymbolHierarchyLevel::Secondary,
            knockout_margin_upm: v2,
            ..Default::default()
        },
    ];
    apply_knockout_halo_masks_to_sublayers(&mut subs, &tags, &mut next_nid);
    let cmode = match u.int_in_range(0..=3)? {
        0 => SymbolColorRenderingMode::Multicolor,
        1 => SymbolColorRenderingMode::Monochrome {
            tint_rgba: [10, 20, 30, 255],
        },
        2 => SymbolColorRenderingMode::Hierarchical {
            primary_rgba: [40, 120, 240, 255],
        },
        _ => SymbolColorRenderingMode::Palette {
            colors_rgba: [[255, 0, 0, 255], [0, 255, 0, 255], [0, 0, 255, 255]],
        },
    };
    for rs in resolve_sublayers_for_color_mode(&subs, &tags, cmode) {
        assert!(rs.opacity.is_finite() && (0.0..=1.0).contains(&rs.opacity));
    }

    let sym = RadialSymmetrySpec {
        fold_count: u.arbitrary::<u8>()?,
        center: FontPoint::new(v1, v2),
        dihedral_mirror: u.arbitrary()?,
    };
    for gc in compute_radial_symmetry_contours(std::slice::from_ref(&rect_a), &sym, &mut next_nid) {
        for n in &gc.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    for gc in compute_optical_oblique_contours(&pair, v1, u.arbitrary()?, &mut next_nid) {
        for n in &gc.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    for gc in audit_and_normalize_icon_contours(&pair, Some(v1), &mut next_nid) {
        for n in &gc.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    let regions = compute_shape_builder_regions(&pair);
    if !regions.is_empty() {
        let rids: Vec<u32> = regions.iter().take(2).map(|r| r.region_id).collect();
        let op = if u.arbitrary()? {
            ShapeBuilderOp::Merge
        } else {
            ShapeBuilderOp::Erase
        };
        if let Some(res) = apply_shape_builder_regions_to_contours(&pair, &rids, op, &mut next_nid)
        {
            for gc in res {
                for n in &gc.nodes {
                    assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
                }
            }
        }
    }
    Ok(())
}

fn chamber_10_knife_bbox_primitives_bresenham_tidy_and_magic_replace(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{
        align_selected_nodes, audit_contours_outlines, bresenham_pixel_cells,
        build_circle_contour_nodes, build_rectangle_contour_nodes,
        compute_bbox_rotate_or_slant_affine, compute_bbox_rotation_deg_and_affine,
        compute_bbox_scale_affine, compute_bbox_shear_affine,
        compute_measurement_ray_intersections, compute_measurement_typographic_angle_deg,
        compute_tangent_extension_snaps_in_contours, constrain_knife_endpoint,
        correct_path_direction_layer, evaluate_magic_replace_glyph_contours,
        format_measurement_value, harmonize_contour_cubic_segments, intersect_finite_segments,
        knife_add_nodes_in_layer, knife_cut_paths_in_layer, pixel_cell_bounds_upm,
        project_pointer_onto_smart_handle, slant_point, smart_handle_upm_position,
        snap_to_pixel_cell, tidy_up_contours, unslant_point, BBoxAction, CanvasSmartHandle,
        ComponentId, KineticLayerScope, ReplaceFallback, ScreenPoint, SelectionBounds,
        TransformGridAnchor, ViewportTransform,
    };

    let v1 = pick_f64(u)?;
    let v2 = pick_f64(u)?;
    let mut next_nid = 90_000_u64;

    let mut contours = vec![vec![
        Node::new(NodeId(1), 100.0, 100.0, NodeType::Corner),
        Node::new(NodeId(2), 400.0, 100.0, NodeType::Corner),
        Node::new(NodeId(3), 400.0, 400.0, NodeType::Corner),
        Node::new(NodeId(4), 100.0, 400.0, NodeType::Corner),
    ]];
    let mut closed_flags = vec![u.arbitrary()?];

    // 1. Knife, measurement rays, primitives & Bresenham integer/OOM bounds
    let p_a = FontPoint::new(v1, v2);
    let p_b = FontPoint::new(v2, v1);
    let constrained = constrain_knife_endpoint(p_a, p_b, u.arbitrary()?);
    assert!(constrained.x.0.is_finite() && constrained.y.0.is_finite());
    let _ = intersect_finite_segments(
        FontPoint::new(0.0, 0.0),
        FontPoint::new(500.0, 500.0),
        p_a,
        p_b,
    );
    let _ = knife_add_nodes_in_layer(&mut contours, &closed_flags, p_a, p_b, &mut next_nid);
    let _ = knife_cut_paths_in_layer(&mut contours, &mut closed_flags, p_a, p_b, &mut next_nid);
    for c in &contours {
        for n in c {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    let _ =
        compute_measurement_ray_intersections(&contours, &closed_flags, v1, v2, 250.0, p_a, p_b);
    let ang = compute_measurement_typographic_angle_deg(p_a, p_b);
    assert!(ang.is_finite());
    let _ = format_measurement_value(v1);

    let rect_nodes = build_rectangle_contour_nodes(v1, v2, v2, v1, &mut next_nid);
    let circ_nodes = build_circle_contour_nodes(v1, v2, v2, v1, &mut next_nid);
    for n in rect_nodes.iter().chain(circ_nodes.iter()) {
        assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
    }
    let cell = snap_to_pixel_cell(p_a, v2);
    let (bx0, by0, bx1, by1) = pixel_cell_bounds_upm(cell, v2);
    assert!(bx0.is_finite() && by0.is_finite() && bx1.is_finite() && by1.is_finite());

    let (sx, sy, ex, ey) = match u.int_in_range(0..=3)? {
        0 => (0_i64, 0_i64, i64::MAX, 0_i64),
        1 => (i64::MIN, i64::MIN, i64::MAX, i64::MAX),
        2 => (i64::MAX, i64::MIN, i64::MIN, i64::MAX),
        _ => (
            i64::from(u.int_in_range(-50..=50_i32)?),
            i64::from(u.int_in_range(-50..=50_i32)?),
            i64::from(u.int_in_range(-50..=50_i32)?),
            i64::from(u.int_in_range(-50..=50_i32)?),
        ),
    };
    let cells = bresenham_pixel_cells((sx, sy), (ex, ey));
    assert!(
        cells.len() <= 16_384,
        "bresenham_pixel_cells must be strictly bounded against OOM/DoS, got {}",
        cells.len()
    );

    // 2. BBox Affine / Rotate / Shear / Slant with arbitrary handle index k (0..=255) & degenerate bounds
    let bounds = SelectionBounds {
        min_x: if u.arbitrary()? { 100.0 } else { v1 },
        min_y: if u.arbitrary()? { 100.0 } else { v2 },
        max_x: if u.arbitrary()? { 100.0 } else { 400.0 },
        max_y: if u.arbitrary()? { 100.0 } else { 400.0 },
        angle_deg: v1,
        half_x_height: v2,
    };
    let k = u.arbitrary::<u8>()?;
    let aff_scale = compute_bbox_scale_affine(
        &bounds,
        k,
        p_a,
        p_b,
        u.arbitrary()?,
        u.arbitrary()?,
        u.arbitrary()?,
    );
    assert!(
        aff_scale.as_coeffs().iter().all(|c| c.is_finite()),
        "compute_bbox_scale_affine returned non-finite affine: {:?}",
        aff_scale.as_coeffs()
    );
    let action = match u.int_in_range(0..=2)? {
        0 => BBoxAction::Scale(k),
        1 => BBoxAction::Rotate(k),
        _ => BBoxAction::Slant(k),
    };
    let aff_rot_slant = compute_bbox_rotate_or_slant_affine(
        &bounds,
        action,
        p_a,
        p_b,
        u.arbitrary()?,
        u.arbitrary()?,
        u.arbitrary()?,
    );
    assert!(
        aff_rot_slant.as_coeffs().iter().all(|c| c.is_finite()),
        "compute_bbox_rotate_or_slant_affine returned non-finite affine"
    );
    let (rdeg, aff_rot) = compute_bbox_rotation_deg_and_affine(
        FontPoint::new(200.0, 200.0),
        p_a,
        p_b,
        u.arbitrary()?,
    );
    assert!(rdeg.is_finite() && aff_rot.as_coeffs().iter().all(|c| c.is_finite()));
    let aff_shear = compute_bbox_shear_affine(&bounds, k, p_a, p_b);
    assert!(aff_shear.as_coeffs().iter().all(|c| c.is_finite()));
    let u_pt = unslant_point(p_a, v1, v2);
    let s_pt = slant_point(p_a, v1, v2);
    assert!(
        u_pt.x.0.is_finite()
            && u_pt.y.0.is_finite()
            && s_pt.x.0.is_finite()
            && s_pt.y.0.is_finite()
    );

    // 3. Tidy, Correct Path Direction, Align, Smart Handles, Outline Audit, Magic Replace
    let _ = tidy_up_contours(&mut contours, &mut closed_flags, &[], v1);
    let _ = correct_path_direction_layer(&mut contours, &closed_flags, 0.0, 700.0);
    let _ = align_selected_nodes(
        &mut contours,
        &closed_flags,
        &[NodeId(1), NodeId(2)],
        TransformGridAnchor::Center,
        v1,
    );
    let sh = CanvasSmartHandle {
        component_id: ComponentId(1),
        axis_id: "height".into(),
        axis_name: "Height".into(),
        min_val: v1,
        max_val: v2,
        default_val: 0.5,
        current_val: v1,
        anchor_upm: FontPoint::new(100.0, 100.0),
        direction_unit: (v1, v2),
        scale_upm_per_unit: v2,
    };
    let sh_pos = smart_handle_upm_position(&sh);
    assert!(sh_pos.x.0.is_finite() && sh_pos.y.0.is_finite());
    let vp = ViewportTransform::new(1.0, ScreenPoint::new(0.0, 0.0), 1000);
    let proj_v = project_pointer_onto_smart_handle(&sh, p_a, &vp);
    assert!(proj_v.is_finite());

    let gcs: Vec<GlyphContour> = contours
        .into_iter()
        .enumerate()
        .map(|(i, ns)| GlyphContour::new(ContourId(i), ns))
        .collect();
    let _ = audit_contours_outlines(&gcs, v1);
    let _ = compute_tangent_extension_snaps_in_contours(&gcs, p_a, v2);

    if let Some(first_gc) = gcs.first() {
        let harm = harmonize_contour_cubic_segments(
            first_gc,
            u.int_in_range(0..=16_usize)?,
            u.arbitrary()?,
        );
        for n in &harm.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    let mr = evaluate_magic_replace_glyph_contours(
        &gcs,
        &[],
        ReplaceFallback::DownUp,
        KineticLayerScope::ByLayer,
        &[],
        &[],
        v1,
    );
    for (gc, alpha) in mr {
        assert!(alpha.is_finite());
        for n in &gc.nodes {
            assert!(n.point.x.0.is_finite() && n.point.y.0.is_finite());
        }
    }
    Ok(())
}

fn chamber_11_differential_undo_redo_oracle_and_hostile_svg_fuzz(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::core::{import_kinetic_symbol_svg, import_w3c_icon_svg, SelectionInfoAction};

    // 1. NASA/Google/Sun Bit-Exact Differential Undo/Redo Oracle
    let mut state = if u.arbitrary()? {
        GrafiaCanvasState::init_glyph_a()
    } else {
        GrafiaCanvasState::init_glyph_o()
    };
    state.select_all_nodes();
    let steps = u.int_in_range(1..=4_usize)?;
    for _ in 0..steps {
        let before = state.snapshot();
        match u.int_in_range(0..=9)? {
            0 => {
                let _ = state.scale_by_factor(
                    f64::from(u.int_in_range(50..=150_i32)?) / 100.0,
                    f64::from(u.int_in_range(50..=150_i32)?) / 100.0,
                );
            }
            1 => {
                let _ = state.rotate_by_degrees(f64::from(u.int_in_range(-45..=45_i32)?));
            }
            2 => {
                let _ = state
                    .slant_by_degrees(f64::from(u.int_in_range(-20..=20_i32)?), u.arbitrary()?);
            }
            3 => state.set_lsb(f64::from(u.int_in_range(-50..=150_i32)?)),
            4 => state.set_rsb(f64::from(u.int_in_range(-50..=150_i32)?)),
            5 => state.set_advance_width(f64::from(u.int_in_range(100..=1200_i32)?)),
            6 => {
                let _ = state.add_local_guide(
                    FontPoint::new(120.0, 240.0),
                    f64::from(u.int_in_range(-90..=90_i32)?),
                );
            }
            7 => {
                if let Some(first_id) = state.contours.first().and_then(|c| c.first()).map(|n| n.id)
                {
                    state.set_smart_corner(SmartCornerSpec {
                        node_id: first_id,
                        radius_upm: f64::from(u.int_in_range(0..=60_i32)?),
                    });
                }
            }
            8 => {
                let _ = state.insert_primitive(
                    grafia::PrimitiveSubTool::Rectangle,
                    FontPoint::new(50.0, 50.0),
                    120.0,
                    120.0,
                );
            }
            _ => {
                let _ = state.apply_selection_info_action(
                    SelectionInfoAction::SetMultiProportional(u.arbitrary()?),
                );
            }
        }
        assert!(
            state.validate_invariants().is_ok(),
            "Differential Undo/Redo oracle invariant breach after mutation: {:?}",
            state.validate_invariants()
        );
        let after = state.snapshot();
        if after != before {
            assert!(state.undo(), "Undo must succeed after mutating snapshot");
            assert_eq!(
                state.snapshot(),
                before,
                "Bit-exact Undo roundtrip mismatch!"
            );
            assert!(state.validate_invariants().is_ok());
            assert!(state.redo(), "Redo must succeed after Undo");
            assert_eq!(
                state.snapshot(),
                after,
                "Bit-exact Redo roundtrip mismatch!"
            );
            assert!(state.validate_invariants().is_ok());
        }
    }

    // 2. Structured Hostile W3C & Kinetic SVG Fuzzing (zero panic + finite bounds)
    let hostile_svgs = [
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 0 0\"><rect x=\"0\" y=\"0\" width=\"100\" height=\"100\"/></svg>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"NaN Inf -1 0\"><circle cx=\"50\" cy=\"50\" r=\"-10\"/></svg>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\"><g transform=\"matrix(NaN 0 0 Infinity 1e300 -1e300)\"><path d=\"M 0 0 L 100 100 Z\"/></g></svg>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\"><path d=\"M 10 10 A 1e30 1e30 0 1 1 500 500 Z\"/></svg>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\"><defs><linearGradient id=\"g\"><stop offset=\"NaN\" stop-color=\"#ff0000\"/><stop offset=\"Infinity\" stop-color=\"#00ff00\"/></linearGradient></defs><rect x=\"10\" y=\"10\" width=\"100\" height=\"100\" fill=\"url(#g)\"/></svg>",
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1000 1000\"><path d=\"M 10 10 C 1e300 -1e300 NaN Infinity 200 200 Z\" stroke-width=\"-50\"/></svg>",
    ];
    let svg = hostile_svgs[u.int_in_range(0..=hostile_svgs.len() - 1)?];
    if let Ok(doc) = import_w3c_icon_svg(svg) {
        for sub in &doc.sublayers {
            assert!(sub.opacity.is_finite());
            for c in &sub.contours {
                for n in &c.nodes {
                    assert!(
                        n.point.x.0.is_finite()
                            && n.point.y.0.is_finite()
                            && n.point.x.0.abs() <= 100_000.0
                            && n.point.y.0.abs() <= 100_000.0,
                        "Accepted hostile W3C SVG produced out-of-bounds/non-finite node!"
                    );
                }
            }
        }
    }
    let _ = import_kinetic_symbol_svg(svg);
    Ok(())
}

fn chamber_12_full_studio_app_persistence_and_gpu_vertex_oracle(
    u: &mut arbtest::arbitrary::Unstructured<'_>,
) -> arbtest::arbitrary::Result<()> {
    use grafia::adapters::{CanvasSurfaceProfile, CanvasViewMode, GrafiaCanvasWidget};
    use grafia::core::{ScreenPoint, ViewportTransform};

    // 1. Oracle/AWS Full Working Studio App Persistence & Tamper Integrity
    let mut app = demo_app::GrafiaVectorCanvasDemo::new();
    let is_icon = u.arbitrary()?;
    let created_key = app
        .host
        .create_new_glyph_or_icon(is_icon, &mut app.state, &mut app.theme);
    if is_icon {
        let _ = app
            .host
            .add_color_sublayer_from_active_contours(&mut app.state);
    }
    let exported_json = app.host.export_project_to_grafia_json(&app.state);
    assert!(
        app.host
            .import_project_from_grafia_json(&exported_json, &mut app.state, &mut app.theme)
            .is_ok(),
        "Clean studio .grafia.json export must round-trip import without error"
    );
    assert!(app.state.validate_invariants().is_ok());

    // Tamper check on created_key inside JSON payload must ALWAYS be caught by FNV-1a checksum
    let needle = format!("\"{created_key}\"");
    if exported_json.contains(&needle) {
        let tampered = exported_json.replacen(&needle, "\"TAMPERED_KEY\"", 1);
        assert!(
            app.host
                .import_project_from_grafia_json(&tampered, &mut app.state, &mut app.theme)
                .is_err(),
            "Tampered .grafia.json must ALWAYS be rejected by FNV-1a checksum!"
        );
    }
    let pack = app.host.export_complete_svg_symbol_pack(&app.state);
    assert!(!pack.contains("<script") && !pack.contains("onload="));

    // 2. Apple/Meta Dual-Renderer Finite-Vertex GPU Oracle across all 3 themes, 4 view modes & extreme viewports
    let theme = match u.int_in_range(0..=2)? {
        0 => GrafiaTheme::sonoma_default(),
        1 => GrafiaTheme::sonoma_dark(),
        _ => GrafiaTheme::studio_anthracite(),
    };
    let mut state = GrafiaCanvasState::init_glyph_a();
    state.theme = theme.clone();
    state.apply_surface_profile(if u.arbitrary()? {
        CanvasSurfaceProfile::Glyphs4Typography
    } else {
        CanvasSurfaceProfile::FullVectorStudio
    });
    let zoom = match u.int_in_range(0..=4)? {
        0 => 0.001_f32,
        1 => 0.1_f32,
        2 => 1.0_f32,
        3 => 50.0_f32,
        _ => 500.0_f32,
    };
    let pan_x = f32::from(u.int_in_range(-5000..=5000_i16)?) * 10.0;
    let pan_y = f32::from(u.int_in_range(-5000..=5000_i16)?) * 10.0;
    state.viewport = ViewportTransform::new(zoom, ScreenPoint::new(pan_x, pan_y), 1000);
    state.view_mode = match u.int_in_range(0..=3)? {
        0 => CanvasViewMode::EditWireframe,
        1 => CanvasViewMode::PreviewFilled,
        2 => CanvasViewMode::ShapeThumbnail,
        _ => {
            if state.surface_profile == CanvasSurfaceProfile::FullVectorStudio {
                CanvasViewMode::LiquidGlass
            } else {
                CanvasViewMode::PreviewFilled
            }
        }
    };
    let ctx = egui::Context::default();
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(640.0, 480.0),
        )),
        time: Some(1.0),
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| {
        let _ = GrafiaCanvasWidget::new(&mut state, &theme)
            .with_size(egui::vec2(600.0, 440.0))
            .show(ui);
    });
    out.textures_delta.clear();
    for prim in ctx.tessellate(out.shapes, out.pixels_per_point) {
        if let egui::epaint::Primitive::Mesh(mesh) = prim.primitive {
            for v in &mesh.vertices {
                assert!(
                    v.pos.x.is_finite() && v.pos.y.is_finite(),
                    "Apple/Meta GPU oracle: non-finite tessellated vertex emitted: {:?}",
                    v.pos
                );
            }
        }
    }
    let pix = grafia::adapters::rasterize_canvas_subregion(&state, &theme, 96, 72);
    assert_eq!((pix.width(), pix.height()), (96, 72));
    assert!(state.validate_invariants().is_ok());
    Ok(())
}

#[test]
fn tc_maturity_019_fase14_industry_tier_extreme_arbtest_gauntlet() {
    let budget = std::env::var("ARBTEST_BUDGET_MS")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(2500);
    arbtest::arbtest(|u| {
        match u.int_in_range(0..=3)? {
            0 => chamber_9_autotrace_strokes_symmetry_knockout_and_shapebuilder(u)?,
            1 => chamber_10_knife_bbox_primitives_bresenham_tidy_and_magic_replace(u)?,
            2 => chamber_11_differential_undo_redo_oracle_and_hostile_svg_fuzz(u)?,
            _ => chamber_12_full_studio_app_persistence_and_gpu_vertex_oracle(u)?,
        }
        Ok(())
    })
    .budget_ms(budget);
}

#[test]
fn tc_maturity_020_fase15_cold_branch_coverage_and_fuzz_corpus() {
    use grafia::adapters::{rasterize_canvas_subregion, GrafiaCanvasWidget};
    use grafia::core::{
        import_kinetic_symbol_svg, import_w3c_icon_svg, CanvasDocumentScene, GuideAlignment,
        ScreenPoint, SelectionInfoAction,
    };
    use grafia::tokens::{GlyphArchetype, GlyphPointToken, OffCurveHandleShape};
    use std::path::Path;

    // 1. Replay every seed file in fuzz/corpus/svg_and_scene_parser/
    let corpus_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fuzz")
        .join("corpus")
        .join("svg_and_scene_parser");
    let entries: Vec<_> = std::fs::read_dir(&corpus_dir)
        .expect("fuzz corpus dir must exist")
        .filter_map(Result::ok)
        .collect();
    assert!(
        entries.len() >= 5,
        "Expected >= 5 fuzz seed corpus files in {:?}",
        corpus_dir
    );
    for entry in entries {
        let bytes = std::fs::read(entry.path()).expect("read fuzz seed");
        let text = String::from_utf8_lossy(&bytes);
        if let Ok(doc) = import_w3c_icon_svg(&text) {
            for sub in &doc.sublayers {
                assert!(sub.opacity.is_finite());
                for c in &sub.contours {
                    for n in &c.nodes {
                        assert!(
                            n.point.x.0.is_finite()
                                && n.point.y.0.is_finite()
                                && n.point.x.0.abs() <= 100_000.0
                                && n.point.y.0.abs() <= 100_000.0
                        );
                    }
                }
            }
        }
        let _ = import_kinetic_symbol_svg(&text);
        if let Ok(scene) = serde_json::from_str::<CanvasDocumentScene>(&text) {
            let mut st = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
            st.load_document_scene(scene);
            assert!(st.validate_invariants().is_ok());
        }
    }

    // 2. Exercise cold branches in selection_info_controller.rs (guide actions, single/multi node actions, CenterInWidth)
    let mut state = GrafiaCanvasState::init_glyph_o();
    assert!(state.apply_selection_info_action(SelectionInfoAction::CenterInWidth));
    let on_id = state
        .first_oncurve_with_adjacent_offcurve()
        .expect("oncurve");
    state.select_only_node(on_id);
    assert!(
        state.apply_selection_info_action(SelectionInfoAction::SetOnCurvePosition(FontPoint::new(
            305.0, 12.0
        )))
    );
    let off_id = state.contours[0][1].id;
    state.select_only_node(off_id);
    assert!(
        state.apply_selection_info_action(SelectionInfoAction::SetOffCurvePosition(
            FontPoint::new(410.0, 20.0)
        ))
    );
    assert!(state
        .apply_selection_info_action(SelectionInfoAction::SetOffCurveDelta { dx: 5.0, dy: -5.0 }));
    let _ = state.apply_selection_info_action(SelectionInfoAction::SetHandleLength(95.0));

    state.select_all_nodes();
    let _ = state.apply_selection_info_action(SelectionInfoAction::SetMultiOrigin(FontPoint::new(
        50.0, 10.0,
    )));
    let _ = state.apply_selection_info_action(SelectionInfoAction::SetMultiSize {
        width: Some(480.0),
        height: Some(620.0),
    });

    let _gid = state.add_local_guide(FontPoint::new(200.0, 300.0), 15.0);
    assert!(
        state.apply_selection_info_action(SelectionInfoAction::SetGuideOrigin(FontPoint::new(
            220.0, 320.0
        )))
    );
    assert!(state.apply_selection_info_action(SelectionInfoAction::SetGuideAngle(30.0)));
    assert!(
        state.apply_selection_info_action(SelectionInfoAction::SetGuideAlignment(
            GuideAlignment::Center
        ))
    );
    assert!(state.apply_selection_info_action(SelectionInfoAction::SetGuideLockAngle(true)));
    assert!(state.apply_selection_info_action(SelectionInfoAction::SetGuideMeasurement(true)));
    if let Some(g) = state.guides.first_mut() {
        g.thickness = grafia::snapping::GuideThickness::FontUnits(40.0);
    }

    // 3. Exercise cold branches in loupe_pixmap_pass, guide_band_and_loupe_overlays, bbox_and_direction_overlays
    let mut theme = GrafiaTheme::sonoma_default();
    theme.edit_canvas.full_crosshair_cursor = true;
    state.select_all_nodes();
    state.show_bounding_box = true;
    state.show_bounding_box_slanted = true;
    state.selection_angle_deg = 12.0;
    state.show_guides = true;
    state.show_selection_info_hud = true;
    state.preferences.fill_active_glyph_while_editing = true;
    state.preferences.show_touch_precision_loupe = true;
    state.cursor_screen_pos = Some(ScreenPoint::new(240.0, 200.0));

    for shape in [
        OffCurveHandleShape::Circle,
        OffCurveHandleShape::Square,
        OffCurveHandleShape::Cross,
    ] {
        theme.edit_canvas.handle_shape = shape;
        state.theme = theme.clone();
        let pix = rasterize_canvas_subregion(&state, &theme, 320, 240);
        assert_eq!((pix.width(), pix.height()), (320, 240));
        let ctx = egui::Context::default();
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(320.0, 240.0),
            )),
            time: Some(1.0),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
            let _ = GrafiaCanvasWidget::new(&mut state, &theme)
                .with_size(egui::vec2(320.0, 240.0))
                .show(ui);
        });
        out.textures_delta.clear();
        let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
    }

    // 4. Exercise tokens::archetypes_tokens cold helpers
    let pt_tok = GlyphPointToken::from((10.0, 20.0));
    assert_eq!(pt_tok, GlyphPointToken::new(10.0, 20.0));
    for arch in GlyphArchetype::all() {
        assert!(!arch.button_label().is_empty());
    }
    assert!(state.validate_invariants().is_ok());
}
