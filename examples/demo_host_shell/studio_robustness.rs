//! `SPEC-019` Fase 2B (`R1.0`..`R1.5`): NASA/Apple/Oracle/Sun/Linux/Microsoft/Meta Zero-Crash Hardening,
//! `O(1)` Idle-Frame Generation Guard, Canonical `export_glyph()` Writeback, Complete Attachment
//! Isolation (`IconStudioLayerBundle` incl. Multi-Master & Components) & Adversarial `arbtest` Fuzzing.

use super::sonoma_top_bar::{StudioSubWorkspace, StudioWorkspaceMode};
use super::{DemoPreset, MockFontHost};
use grafia::adapters::{CanvasTool, GrafiaCanvasState};
use grafia::core::{
    CanvasColorSublayer, CanvasComponent, CompanionMasterLayer, ContourId, ContourStrokeStyle,
    Glyph, SmartCornerSpec, SymbolLayerTag, VariableWidthStrokeSpec,
};
use grafia::interaction::CommandHistory;
use grafia::tokens::GrafiaTheme;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct IconStudioLayerBundle {
    pub color_sublayers: Vec<CanvasColorSublayer>,
    pub contour_strokes: BTreeMap<ContourId, ContourStrokeStyle>,
    pub symbol_layer_tags: Vec<SymbolLayerTag>,
    pub smart_corners: Vec<SmartCornerSpec>,
    pub variable_width_strokes: Vec<VariableWidthStrokeSpec>,
    pub companion_master_layers: Vec<CompanionMasterLayer>,
    pub components: Vec<CanvasComponent>,
}

impl IconStudioLayerBundle {
    #[must_use]
    pub fn has_attachments(&self) -> bool {
        !self.color_sublayers.is_empty()
            || !self.contour_strokes.is_empty()
            || !self.symbol_layer_tags.is_empty()
            || !self.smart_corners.is_empty()
            || !self.variable_width_strokes.is_empty()
            || !self.companion_master_layers.is_empty()
            || !self.components.is_empty()
    }
}

impl MockFontHost {
    /// O(1) generation-guarded canonical `export_glyph()` writeback (`R1.0`, `R1.1` & `R1.3`):
    /// zero heap allocations on idle frames or unmutated tab switches!
    #[rustfmt::skip]
    pub fn sync_active_glyph_to_library(&mut self, state: &GrafiaCanvasState) {
        let gen = state.content_generation();
        if self.last_synced_generation == gen {
            return;
        }
        self.last_synced_generation = gen;
        let exported = state.export_glyph();
        if state.text_stream.slots.len() > 1 {
            for slot in &state.text_stream.slots {
                if !slot.glyph.name.is_empty() && slot.glyph.name != exported.name {
                    self.glyph_library.insert(slot.glyph.name.clone(), slot.glyph.clone());
                }
            }
            if !exported.name.is_empty() {
                self.glyph_library.insert(exported.name.clone(), exported);
            }
            return;
        }
        if !exported.name.is_empty() {
            let key = exported.name.clone();
            self.glyph_library.insert(key.clone(), exported);
            let bundle = IconStudioLayerBundle {
                color_sublayers: state.color_sublayers.clone(),
                contour_strokes: state.contour_strokes.clone(),
                symbol_layer_tags: state.icon_studio.symbol_layer_tags.clone(),
                smart_corners: state.smart_corners().to_vec(),
                variable_width_strokes: state.icon_studio.variable_width_strokes.clone(),
                companion_master_layers: state.companion_master_layers.clone(),
                components: state.components.clone(),
            };
            if key.contains('.') || bundle.has_attachments() {
                self.icon_layer_bundles.insert(key, bundle);
            } else {
                self.icon_layer_bundles.remove(&key);
            }
        }
    }

    #[rustfmt::skip]
    pub fn load_tab_onto_canvas(&mut self, idx: usize, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) {
        let Some(tab) = self.open_tabs.get(idx).cloned() else {
            return;
        };
        state.icon_studio.kinetic.playing = false;
        state.icon_studio.radial_symmetry.fold_count = 1;
        if tab.is_word_stream {
            (self.studio_mode, self.active_workspace, self.text_buffer) = (StudioWorkspaceMode::LetterStudio, StudioSubWorkspace::LetterContourAndSpacing, tab.glyph_key);
            let slots = self.build_slots_for_text(&self.text_buffer);
            let act = state.text_stream.active_slot_index.min(slots.len().saturating_sub(1));
            state.activate_tool(CanvasTool::Text);
            state.set_text_stream_slots_with_caret(slots, act, act + 1);
            (state.show_text_measurement_line, self.initial_canvas_fitted) = (true, false);
            state.history = CommandHistory::new();
            self.fit_canvas_viewport(state);
            self.last_synced_generation = state.content_generation();
            return;
        }
        if tab.is_icon {
            self.studio_mode = StudioWorkspaceMode::IconStudio;
            if self.active_workspace.studio_mode() != StudioWorkspaceMode::IconStudio {
                self.active_workspace = StudioSubWorkspace::IconVectorAndGlass;
            }
            if let (Some(g), Some(b)) = (self.glyph_library.get(&tab.glyph_key).cloned(), self.icon_layer_bundles.get(&tab.glyph_key).cloned()) {
                self.load_library_glyph_and_bundle(g, Some(b), true, state);
            } else {
                let preset = match tab.glyph_key.as_str() {
                    "mic.slash" => Some(DemoPreset::KineticMicrophoneKnockoutHalo),
                    "play.circle" => Some(DemoPreset::IconKeylineArtboardAndOpticalPlay),
                    "orbit.sensor" => Some(DemoPreset::KineticOrbitMotionPathAndSensor),
                    "rosette.glass" => Some(DemoPreset::IconRadialSymmetryAndOblique),
                    "wifi.signal" => Some(DemoPreset::KineticWifiBounceAndColorModes),
                    _ => None,
                };
                if let Some(p) = preset {
                    self.apply_preset(p, state, theme);
                    state.glyph.name = tab.glyph_key;
                    self.last_synced_generation = 0;
                    self.sync_active_glyph_to_library(state);
                } else if let Some(g) = self.glyph_library.get(&tab.glyph_key).cloned() {
                    self.load_library_glyph_and_bundle(g, None, true, state);
                }
            }
        } else if let Some(g) = self.glyph_library.get(&tab.glyph_key).cloned() {
            self.studio_mode = StudioWorkspaceMode::LetterStudio;
            if self.active_workspace.studio_mode() != StudioWorkspaceMode::LetterStudio {
                self.active_workspace = StudioSubWorkspace::LetterContourAndSpacing;
            }
            let b = self.icon_layer_bundles.get(&tab.glyph_key).cloned();
            self.load_library_glyph_and_bundle(g, b, false, state);
        }
        state.history = CommandHistory::new();
        self.initial_canvas_fitted = false;
        self.last_synced_generation = state.content_generation();
    }

    #[rustfmt::skip]
    pub(crate) fn load_library_glyph_and_bundle(&self, g: Glyph, bundle: Option<IconStudioLayerBundle>, is_icon: bool, state: &mut GrafiaCanvasState) {
        if state.active_tool == CanvasTool::Text {
            state.activate_tool(CanvasTool::Select);
        }
        state.show_text_measurement_line = false;
        state.text_stream = grafia::core::CanvasTextStream::new();
        state.select_color_sublayer(None);
        state.color_sublayers.clear();
        state.contour_strokes.clear();
        state.companion_master_layers.clear();
        state.components.clear();
        state.icon_studio.symbol_layer_tags.clear();
        state.icon_studio.variable_width_strokes.clear();
        state.show_metrics = !is_icon;
        state.show_smart_corner_pins = is_icon;
        state.set_icon_keyline_grid_enabled(is_icon);
        let metrics = state.metrics.clone();
        state.load_glyph(g, metrics);
        if let Some(b) = bundle {
            state.set_color_sublayers(b.color_sublayers);
            state.contour_strokes = b.contour_strokes;
            state.icon_studio.symbol_layer_tags = b.symbol_layer_tags;
            state.icon_studio.variable_width_strokes = b.variable_width_strokes;
            state.set_companion_master_layers(b.companion_master_layers);
            state.set_components(b.components);
            for sc in b.smart_corners {
                state.set_smart_corner(sc);
            }
        }
        state.show_selection_info_hud = true;
        state.bump_content_generation();
        self.fit_canvas_viewport(state);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
pub fn verify_r1_zero_crash_and_arbtest_stress() {
    use super::super::GrafiaVectorCanvasDemo;
    use super::StudioCanvasTab;
    use grafia::core::{ColorLayerPaint, LineCapStyle, LineJoinStyle, PostScriptHint, PostScriptHintAxis, StrokePosition};

    let mut app = GrafiaVectorCanvasDemo::new();
    // 1. R1.1: 2-Way Multi-Slot Word ("AOVA", repeated "A" at slots 0 & 3) <-> Single Letter ("/A") Sync
    app.host.open_or_activate_tab(StudioCanvasTab::word_stream("AOVA"), &mut app.state, &mut app.theme);
    assert_eq!(app.state.text_stream.slots.len(), 4);
    assert_eq!(app.state.glyph.name, "A");
    app.state.select_all_nodes();
    app.state.scale_by_factor(1.15, 1.15);
    let mutated_pt0 = app.state.contours[0][0].point;
    app.host.open_or_activate_tab(StudioCanvasTab::glyph("A"), &mut app.state, &mut app.theme);
    assert_eq!(app.state.glyph.name, "A");
    assert_eq!(app.state.contours[0][0].point, mutated_pt0);
    app.state.add_postscript_hint(PostScriptHint {
        id: 77, axis: PostScriptHintAxis::Horizontal, origin_upm: 0.0, width_upm: 64.0,
        is_ghost: false, top_ghost: false, start_node: None, end_node: None, selected: false,
    });
    app.state.select_all_nodes();
    app.state.flip_horizontal();
    let flipped_pt0 = app.state.contours[0][0].point;
    app.host.open_or_activate_tab(StudioCanvasTab::word_stream("AOVA"), &mut app.state, &mut app.theme);
    assert_eq!(app.state.text_stream.slots[0].glyph.contours[0].nodes[0].point, flipped_pt0);
    assert_eq!(app.state.text_stream.slots[3].glyph.contours[0].nodes[0].point, flipped_pt0);
    assert_eq!(app.state.text_stream.slots[0].glyph.postscript_hints.len(), 1);

    // 2. R1.2: Empty-Glyph Resilience (Delete all nodes -> 0 contours -> switch tabs -> recover)
    app.host.open_or_activate_tab(StudioCanvasTab::glyph("O"), &mut app.state, &mut app.theme);
    assert!(app.state.postscript_hints.is_empty());
    app.state.select_all_nodes();
    let del_ev = egui::Event::Key {
        key: egui::Key::Delete, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE,
    };
    let _ = grafia::adapters::keyboard::dispatch_keyboard_event(&mut app.state, &del_ev, false, false, false, egui::Rect::EVERYTHING);
    assert!(app.state.contours.is_empty());
    app.host.open_or_activate_tab(StudioCanvasTab::glyph("A"), &mut app.state, &mut app.theme);
    assert_eq!(app.state.postscript_hints.len(), 1);
    app.host.open_or_activate_tab(StudioCanvasTab::glyph("O"), &mut app.state, &mut app.theme);
    assert!(app.state.contours.is_empty() && app.state.validate_invariants().is_ok());

    // 3. R1.3 & R1.4: Custom Icon ColorSublayer & Stroke Bundle Persistence + Clean Undo/Kinetic Isolation
    let custom_ic = app.host.create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    let sub_c = app.state.glyph.contours.clone();
    app.state.set_color_sublayers(vec![CanvasColorSublayer {
        id: 1, name: "CustomGlass".into(), contours: sub_c,
        paint: ColorLayerPaint::Solid { rgba: [52, 116, 178, 240] },
        opacity: 0.9, visible: true, locked: false,
    }]);
    app.state.set_contour_stroke(ContourId(1), ContourStrokeStyle {
        width: 28.0, height: 28.0, position: StrokePosition::Center,
        cap_start: LineCapStyle::Round, cap_end: LineCapStyle::Round, join: LineJoinStyle::Round,
    });
    app.state.icon_studio.kinetic.playing = true;
    app.host.open_or_activate_tab(StudioCanvasTab::glyph("A"), &mut app.state, &mut app.theme);
    assert!(!app.state.icon_studio.kinetic.playing && !app.state.history.can_undo() && app.state.color_sublayers.is_empty());
    app.host.open_or_activate_tab(StudioCanvasTab::glyph(&custom_ic), &mut app.state, &mut app.theme);
    assert_eq!(app.state.color_sublayers.len(), 1);
    assert_eq!(app.state.color_sublayers[0].name, "CustomGlass");
    assert_eq!(app.state.contour_strokes.get(&ContourId(1)).map(|s| s.width), Some(28.0));

    verify_r15_idle_guard_and_arbtest_fuzz(&mut app);
    super::letter_studio_workbench_ui::verify_m3_letter_studio_workflows();
    verify_m4_icon_studio_workflows();
    super::studio_persistence_io::verify_m5_persistence_and_bundle_io();
}

#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
fn verify_m4_icon_studio_workflows() {
    use super::super::GrafiaVectorCanvasDemo;
    use grafia::core::ColorLayerPaint;

    let mut app = GrafiaVectorCanvasDemo::new();
    let ic = app.host.create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    assert!(ic.contains('.'));
    // M4.1: Sublayer CRUD (+L, Duplicate, Delete)
    let idx0 = app.host.add_color_sublayer_from_active_contours(&mut app.state);
    assert_eq!((idx0, app.state.color_sublayers.len()), (0, 1));
    let idx1 = app.host.duplicate_selected_color_sublayer(&mut app.state);
    assert_eq!((idx1, app.state.color_sublayers.len()), (Some(1), 2));
    assert!(app.host.delete_selected_color_sublayer(&mut app.state));
    assert_eq!(app.state.color_sublayers.len(), 1);
    // M4.2: Frosted Color Swatch & Solid / Linear / Radial Gradient Picker
    assert!(app.host.set_selected_sublayer_swatch_rgba([198, 78, 92, 240], &mut app.state));
    assert!(app.host.set_selected_sublayer_paint_kind(1, &mut app.state));
    assert!(matches!(app.state.color_sublayers[0].paint, ColorLayerPaint::LinearGradient { .. }));
    assert!(app.host.set_selected_sublayer_paint_kind(2, &mut app.state));
    assert!(matches!(app.state.color_sublayers[0].paint, ColorLayerPaint::RadialGradient { .. }));
    // M4.3: Vitrea Liquid Glass Physics (IOR, Bevel/Dome, Fresnel) -> Bake COLRv1
    app.host.set_liquid_glass_params(1.75, 42.0, 1.45, &mut app.state);
    assert!((app.state.icon_studio.liquid_glass.ior_base - 1.75).abs() < 1.0e-4);
    assert!((app.state.icon_studio.liquid_glass.dome_radius_upm - 42.0).abs() < 1.0e-4);
    assert!(app.state.bake_liquid_glass_to_colrv1());
    assert!(app.state.color_sublayers.len() >= 3);
    // M4.4: 16px / 24px / 32px Multi-Size Pixel-Crispness RGBA Rasterization
    for px in [16_u32, 24, 32] {
        assert_eq!(app.state.render_icon_crispness_preview_rgba(px).len(), (px * px * 4) as usize);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
fn verify_r15_idle_guard_and_arbtest_fuzz(app: &mut super::super::GrafiaVectorCanvasDemo) {
    use super::StudioSubWorkspace as W;
    let gen_before = app.host.last_synced_generation;
    app.host.sync_active_glyph_to_library(&app.state);
    assert_eq!(app.host.last_synced_generation, gen_before);
    arbtest::arbtest(|u| {
        match u.int_in_range(0..=6)? {
            0 => {
                let idx = u.int_in_range(0..=app.host.open_tabs.len().saturating_sub(1))?;
                app.host.load_tab_onto_canvas(idx, &mut app.state, &mut app.theme);
            }
            1 => {
                let ws = [W::LetterContourAndSpacing, W::LetterCagdAndStems, W::LetterMastersAndHinting, W::IconVectorAndGlass, W::IconKineticAndTouch][u.int_in_range(0..=4)?];
                app.host.activate_sub_workspace(ws, &mut app.state, &mut app.theme);
            }
            2 => {
                app.state.select_all_nodes();
                app.state.rotate_by_degrees(15.0);
            }
            3 => { let _ = app.state.remove_overlap(); }
            4 => { app.host.sync_active_glyph_to_library(&app.state); }
            5 => { let _ = app.state.undo(); }
            _ => { let _ = app.state.redo(); }
        }
        assert!(app.state.validate_invariants().is_ok());
        Ok(())
    }).budget_ms(120);
}
