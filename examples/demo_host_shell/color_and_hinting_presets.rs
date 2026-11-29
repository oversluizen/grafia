//! `SPEC-018 §2` Domain IV (`Variabele Fonts, Masters & Hinting`) & COLRv1 Gradient Presets.

use super::{DemoPreset, MockFontHost};
use grafia::adapters::{CanvasTool, GrafiaCanvasState};
use grafia::core::{
    CanvasColorSublayer, ColorLayerPaint, CompanionMasterLayer, CustomReferenceFrame, FontPoint,
    GradientSpread, GradientStop, Node, NodeId, PostScriptHint, PostScriptHintAxis, RectUpm,
    TrueTypeInstructionKind, TrueTypeRoundingGrid, TrueTypeVisualInstruction, WritingDirection,
};
use grafia::tokens::GlyphArchetype;

const COLR_SHADOW_DX_UPM: f64 = 18.0;
const COLR_SHADOW_DY_UPM: f64 = -14.0;
const COLR_GRAD_P0_X_UPM: f64 = 80.0;
const COLR_GRAD_P0_Y_UPM: f64 = 50.0;
const COLR_GRAD_P1_X_UPM: f64 = 520.0;
const COLR_GRAD_P1_Y_UPM: f64 = 680.0;
const COLR_RADIAL_CX_UPM: f64 = 300.0;
const COLR_RADIAL_CY_UPM: f64 = 360.0;
const COLR_RADIAL_R0_UPM: f64 = 30.0;
const COLR_RADIAL_R1_UPM: f64 = 320.0;
const COLR_SHADOW_OPACITY: f32 = 0.88;
const COLR_PRIMARY_OPACITY: f32 = 0.84;
const REF_OUTER_MAX_X_UPM: f64 = 600.0;
const REF_OUTER_MAX_Y_UPM: f64 = 750.0;
const REF_INNER_MIN_X_UPM: f64 = 60.0;
const REF_INNER_MIN_Y_UPM: f64 = 50.0;
const REF_INNER_MAX_X_UPM: f64 = 540.0;
const REF_INNER_MAX_Y_UPM: f64 = 700.0;
const REF_KEYLINE_R1_UPM: f64 = 180.0;
const REF_KEYLINE_R2_UPM: f64 = 260.0;
const REF_GRID_SUBDIV: u8 = 3;
const PS_STEM_Y_UPM: f64 = 0.0;
const PS_STEM_WIDTH_UPM: f64 = 68.0;
const PS_GHOST_TOP_Y_UPM: f64 = 700.0;
const DEMO_TT_PPEM: u16 = 16;
const HOI_SHIFT_M0_DX_UPM: f64 = -28.0;
const HOI_SHIFT_M0_DY_UPM: f64 = -16.0;
const HOI_SHIFT_M1_DX_UPM: f64 = 22.0;
const HOI_SHIFT_M1_DY_UPM: f64 = 18.0;

impl MockFontHost {
    pub fn apply_masters_and_hinting_case(
        &mut self,
        preset: DemoPreset,
        state: &mut GrafiaCanvasState,
    ) {
        match preset {
            DemoPreset::MultiMasterCompatAndAutoMatch => self.apply_master_compat_preset(state),
            DemoPreset::CurvedMasterTrajectories => {
                self.apply_curved_master_trajectories_case(state);
            }
            DemoPreset::HigherOrderInterpolationHoi => {
                self.ensure_letter_glyph(state, GlyphArchetype::O);
                Self::populate_demo_hoi_layers(state);
                state.activate_tool(CanvasTool::Hoi);
                self.push_log("Case 21: Hogere-Orde Interpolatie (HOI) niet-lineaire diamanten");
            }
            DemoPreset::TrueTypeVisualInstructor16Ppem => {
                self.ensure_letter_glyph(state, GlyphArchetype::A);
                Self::populate_demo_truetype_instructions(state);
                state.activate_tool(CanvasTool::TrueTypeInstructor);
                self.push_log("Case 22: TrueType Visual Instructor & 16 PPEM Pixel-Raster");
            }
            DemoPreset::PostScriptStemAndGhostHints => {
                self.ensure_letter_glyph(state, GlyphArchetype::A);
                self.apply_postscript_hints_only(state);
            }
            _ => self.apply_auto_trace_bg_image_preset(state),
        }
    }

    pub fn apply_color_layers_colrv1_preset(&mut self, state: &mut GrafiaCanvasState) {
        self.ensure_letter_glyph(state, GlyphArchetype::O);
        let mut shadow_contours = state.glyph.contours.clone();
        for c in &mut shadow_contours {
            for n in &mut c.nodes {
                n.point.x.0 += COLR_SHADOW_DX_UPM;
                n.point.y.0 += COLR_SHADOW_DY_UPM;
            }
        }
        let layers = vec![
            CanvasColorSublayer {
                id: 1,
                name: "ShadowRadial".into(),
                contours: shadow_contours,
                paint: ColorLayerPaint::RadialGradient {
                    c0: FontPoint::new(COLR_RADIAL_CX_UPM, COLR_RADIAL_CY_UPM),
                    r0: COLR_RADIAL_R0_UPM,
                    c1: FontPoint::new(COLR_RADIAL_CX_UPM, COLR_RADIAL_CY_UPM),
                    r1: COLR_RADIAL_R1_UPM,
                    stops: vec![
                        GradientStop::new(0.0, [214, 134, 58, 210]),
                        GradientStop::new(1.0, [164, 58, 118, 185]),
                    ],
                    spread: GradientSpread::Pad,
                },
                opacity: COLR_SHADOW_OPACITY,
                visible: true,
                locked: false,
            },
            CanvasColorSublayer {
                id: 2,
                name: "PrimaryLinear".into(),
                contours: state.glyph.contours.clone(),
                paint: ColorLayerPaint::LinearGradient {
                    p0: FontPoint::new(COLR_GRAD_P0_X_UPM, COLR_GRAD_P0_Y_UPM),
                    p1: FontPoint::new(COLR_GRAD_P1_X_UPM, COLR_GRAD_P1_Y_UPM),
                    stops: vec![
                        GradientStop::new(0.0, [52, 116, 178, 228]),
                        GradientStop::new(0.5, [64, 152, 138, 228]),
                        GradientStop::new(1.0, [198, 78, 92, 228]),
                    ],
                    spread: GradientSpread::Pad,
                },
                opacity: COLR_PRIMARY_OPACITY,
                visible: true,
                locked: false,
            },
        ];
        state.set_color_sublayers(layers);
        state.select_color_sublayer(Some(1));
        state.select_gradient_stop(Some((1, 1)));
        self.push_log("Case 29: COLRv1 Multi-Stop Gradiënten met on-canvas verloop-handles");
    }

    pub fn apply_vertical_text_and_ref_frame_preset(&mut self, state: &mut GrafiaCanvasState) {
        self.ensure_letter_glyph(state, GlyphArchetype::A);
        self.text_buffer = "AOVA".to_owned();
        let slots = self.build_slots_for_text(&self.text_buffer);
        state.activate_tool(CanvasTool::Text);
        state.set_text_stream_slots_with_caret(slots, 1, 2);
        state.set_writing_direction(WritingDirection::TopToBottom);
        state.set_custom_reference_frame(Some(CustomReferenceFrame {
            outer_box: Some(RectUpm::new(
                0.0,
                0.0,
                REF_OUTER_MAX_X_UPM,
                REF_OUTER_MAX_Y_UPM,
            )),
            inner_box: Some(RectUpm::new(
                REF_INNER_MIN_X_UPM,
                REF_INNER_MIN_Y_UPM,
                REF_INNER_MAX_X_UPM,
                REF_INNER_MAX_Y_UPM,
            )),
            inner_grid_subdivisions: Some((REF_GRID_SUBDIV, REF_GRID_SUBDIV)),
            center_crosshair: true,
            keyline_circles_radii_upm: vec![REF_KEYLINE_R1_UPM, REF_KEYLINE_R2_UPM],
            parallel_lines: Vec::new(),
            ..Default::default()
        }));
        self.fit_canvas_viewport(state);
        self.push_log(
            "Case 04: Verticale CJK Tekststroom (Top-to-Bottom) & 3×3 Ideografisch Kader",
        );
    }

    fn apply_postscript_hints_only(&mut self, state: &mut GrafiaCanvasState) {
        state.set_postscript_hints(vec![
            PostScriptHint {
                id: 1,
                axis: PostScriptHintAxis::Horizontal,
                origin_upm: PS_STEM_Y_UPM,
                width_upm: PS_STEM_WIDTH_UPM,
                is_ghost: false,
                top_ghost: false,
                start_node: None,
                end_node: None,
                selected: true,
            },
            PostScriptHint {
                id: 2,
                axis: PostScriptHintAxis::Horizontal,
                origin_upm: PS_GHOST_TOP_Y_UPM,
                width_upm: 0.0,
                is_ghost: true,
                top_ghost: true,
                start_node: None,
                end_node: None,
                selected: false,
            },
        ]);
        self.push_log("Case 23: PostScript Horizontale Stam-Hint (68 UPM) & Top Ghost-Hint (700)");
    }

    #[rustfmt::skip]
    fn populate_demo_truetype_instructions(state: &mut GrafiaCanvasState) {
        let all_ids: Vec<NodeId> = state.contours.iter().flat_map(|c| c.iter().map(|n| n.id)).collect();
        if let Some(&n0) = all_ids.first() {
            let n1 = all_ids.get(1).copied().unwrap_or(n0);
            state.set_truetype_instructions(vec![
                TrueTypeVisualInstruction { id: 1, kind: TrueTypeInstructionKind::Anchor, source_node: None, target_node: n0, ppem: DEMO_TT_PPEM, round_mode: TrueTypeRoundingGrid::ToGrid, stem_index: None, zone_index: Some(0), delta_pixels: 0.0, x_axis: false, selected: false },
                TrueTypeVisualInstruction { id: 2, kind: TrueTypeInstructionKind::Stem, source_node: Some(n0), target_node: n1, ppem: DEMO_TT_PPEM, round_mode: TrueTypeRoundingGrid::ToGrid, stem_index: Some(0), zone_index: None, delta_pixels: 0.0, x_axis: false, selected: true },
            ]);
        }
        state.set_truetype_instructor_ppem(DEMO_TT_PPEM);
        state.set_pixel_preview_ppem(Some(DEMO_TT_PPEM));
    }

    #[rustfmt::skip]
    fn populate_demo_hoi_layers(state: &mut GrafiaCanvasState) {
        let shift = |dx: f64, dy: f64| -> Vec<Vec<Node>> {
            let mut copy = state.contours.clone();
            for c in &mut copy {
                for n in c { (n.point.x.0, n.point.y.0) = (n.point.x.0 + dx, n.point.y.0 + dy); }
            }
            copy
        };
        let flags: Vec<bool> = state.glyph.contours.iter().map(|c| c.closed).collect();
        state.set_companion_master_layers(vec![
            CompanionMasterLayer { id: 1, name: "M0".into(), color_rgba: [52, 116, 178, 190], contours: shift(HOI_SHIFT_M0_DX_UPM, HOI_SHIFT_M0_DY_UPM), closed_flags: flags.clone(), anchors: Vec::new(), editable: true },
            CompanionMasterLayer { id: 2, name: "M1".into(), color_rgba: [64, 152, 138, 190], contours: shift(HOI_SHIFT_M1_DX_UPM, HOI_SHIFT_M1_DY_UPM), closed_flags: flags, anchors: Vec::new(), editable: true },
        ]);
        state.set_show_hoi_diamonds(true);
    }

    #[rustfmt::skip]
    pub fn set_selected_sublayer_paint_kind(&mut self, kind_idx: usize, st: &mut GrafiaCanvasState) -> bool {
        let Some(sel) = st.selected_color_sublayer_index().filter(|&i| i < st.color_sublayers.len()) else {
            return false;
        };
        let (_, primary) = paint_kind_and_primary(&st.color_sublayers[sel].paint);
        let before = st.snapshot();
        st.color_sublayers[sel].paint = build_paint_of_kind(kind_idx, primary);
        st.bump_content_generation();
        st.record_mutation("Set Sublayer Paint Kind", before);
        self.push_log(format!("M4.2: Sublaag L{} ingesteld op {}", sel + 1, PAINT_KIND_LABELS[kind_idx.min(2)]));
        true
    }

    #[rustfmt::skip]
    pub fn set_selected_sublayer_swatch_rgba(&mut self, rgba: [u8; 4], st: &mut GrafiaCanvasState) -> bool {
        if st.color_sublayers.is_empty() {
            let _ = self.add_color_sublayer_from_active_contours(st);
        }
        let sel = st.selected_color_sublayer_index().unwrap_or(0);
        if sel >= st.color_sublayers.len() { return false; }
        let before = st.snapshot();
        st.icon_studio.liquid_glass.tint_rgba = rgba;
        let (kind, _) = paint_kind_and_primary(&st.color_sublayers[sel].paint);
        st.color_sublayers[sel].paint = build_paint_of_kind(kind, rgba);
        st.bump_content_generation();
        st.record_mutation("Set Sublayer Color Swatch", before);
        true
    }

    #[rustfmt::skip]
    pub fn set_liquid_glass_params(&mut self, ior: f32, dome_upm: f64, specular: f32, st: &mut GrafiaCanvasState) {
        let before = st.snapshot();
        let lg = &mut st.icon_studio.liquid_glass;
        (lg.ior_base, lg.dome_radius_upm, lg.specular_intensity) = (ior, dome_upm, specular);
        *lg = lg.sanitized();
        st.bump_content_generation();
        st.record_mutation("Update Liquid Glass Params", before);
    }
}

pub(crate) const PAINT_KIND_LABELS: [&str; 3] = ["Vlak", "Lineair", "Radiaal"];
pub(crate) const SWATCH_PALETTE: [([u8; 4], &str); 6] = [
    ([52, 116, 178, 240], "Kobaltblauw"),
    ([46, 148, 126, 240], "Smaragdgroen"),
    ([198, 78, 92, 240], "Karmozijnrood"),
    ([218, 142, 48, 240], "Amber-Goud"),
    ([124, 88, 196, 240], "Violet-Indigo"),
    ([118, 128, 142, 240], "Grafiet-Zilver"),
];

#[rustfmt::skip]
pub(crate) fn paint_kind_and_primary(paint: &ColorLayerPaint) -> (usize, [u8; 4]) {
    match paint {
        ColorLayerPaint::Solid { rgba } => (0, *rgba),
        ColorLayerPaint::LinearGradient { stops, .. } => (1, stops.first().map_or(SWATCH_PALETTE[0].0, |s| s.rgba)),
        ColorLayerPaint::RadialGradient { stops, .. } => (2, stops.first().map_or(SWATCH_PALETTE[0].0, |s| s.rgba)),
        _ => (0, SWATCH_PALETTE[0].0),
    }
}

#[rustfmt::skip]
pub(crate) fn build_paint_of_kind(kind_idx: usize, primary: [u8; 4]) -> ColorLayerPaint {
    let accent = [primary[0].saturating_add(38), primary[1].saturating_sub(24), primary[2].saturating_add(28), primary[3]];
    let stops = vec![GradientStop::new(0.0, primary), GradientStop::new(1.0, accent)];
    match kind_idx {
        1 => ColorLayerPaint::LinearGradient { p0: FontPoint::new(160.0, 160.0), p1: FontPoint::new(640.0, 640.0), stops, spread: GradientSpread::Pad },
        2 => ColorLayerPaint::RadialGradient { c0: FontPoint::new(400.0, 400.0), r0: 36.0, c1: FontPoint::new(400.0, 400.0), r1: 320.0, stops, spread: GradientSpread::Pad },
        _ => ColorLayerPaint::Solid { rgba: primary },
    }
}
