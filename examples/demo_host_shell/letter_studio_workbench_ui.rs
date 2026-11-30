//! `SPEC-019` Fase 3 (`M3.1`..`M3.4`): Volwaardige Letter Studio Workflows —
//! Multi-Master Switcher (`[ Light | Regular | Bold ]` + Live `wght` `100..900`),
//! Interactieve PostScript/TrueType Hinting-Editor (`12/16/24/32 PPEM`),
//! Parameter-Gestuurde Scan Auto-Trace (`Threshold` & `Fit Error`), en Live Kerning-Tabel.

use super::inspector_ui::icon_tile;
use super::sonoma_top_bar::section_header_text;
use super::MockFontHost;
use egui::{Grid, Slider, Ui};
use egui_macview::{MacSegmentedControl, MacTheme};
use grafia::adapters::{CanvasTool, GrafiaCanvasState};
use grafia::core::{
    AutoTraceConfig, AutoTraceThresholdMode, CompanionMasterLayer, Node, NodeId, PostScriptHint,
    PostScriptHintAxis, TrueTypeInstructionKind, TrueTypeRoundingGrid, TrueTypeVisualInstruction,
};

const MASTER_LABELS: [&str; 3] = ["Light", "Regular", "Bold"];
const PPEM_CHOICES: [u16; 4] = [12, 16, 24, 32];
const PPEM_LABELS: [&str; 4] = ["12px", "16px", "24px", "32px"];
const LIGHT_SHIFT_DX_UPM: f64 = -14.0;
const LIGHT_SHIFT_DY_UPM: f64 = -10.0;
const BOLD_SHIFT_DX_UPM: f64 = 18.0;
const BOLD_SHIFT_DY_UPM: f64 = 14.0;
const WGHT_MIN: f64 = 100.0;
const WGHT_REG: f64 = 400.0;
const WGHT_MAX: f64 = 900.0;
const KERN_STEP_UPM: i32 = 5;
const DEFAULT_PS_STEM_W_UPM: f64 = 68.0;

#[rustfmt::skip]
fn shift_contours(src: &[Vec<Node>], dx: f64, dy: f64) -> Vec<Vec<Node>> {
    src.iter().map(|c| c.iter().map(|n| {
        let mut copy = n.clone();
        (copy.point.x.0, copy.point.y.0) = (copy.point.x.0 + dx, copy.point.y.0 + dy);
        copy
    }).collect()).collect()
}

#[rustfmt::skip]
fn lerp_contour_sets(a: &[Vec<Node>], b: &[Vec<Node>], t: f64) -> Vec<Vec<Node>> {
    a.iter().enumerate().map(|(ci, ca)| {
        b.get(ci).map_or_else(|| ca.clone(), |cb| {
            ca.iter().enumerate().map(|(ni, na)| {
                let mut out = na.clone();
                if let Some(nb) = cb.get(ni) {
                    out.point.x.0 = na.point.x.0 + (nb.point.x.0 - na.point.x.0) * t;
                    out.point.y.0 = na.point.y.0 + (nb.point.y.0 - na.point.y.0) * t;
                }
                out
            }).collect()
        })
    }).collect()
}

impl MockFontHost {
    #[rustfmt::skip]
    pub fn ensure_three_master_layers(&mut self, state: &mut GrafiaCanvasState) {
        let compatible = state.companion_master_layers.len() == 3
            && state.companion_master_layers.iter().all(|m| m.contours.len() == state.contours.len());
        if !compatible {
            self.copy_active_contours_to_all_masters(state);
            (self.active_master_index, self.master_weight_axis) = (1, WGHT_REG);
        }
    }

    #[rustfmt::skip]
    pub fn switch_active_master_layer(&mut self, target_idx: usize, state: &mut GrafiaCanvasState) {
        let idx = target_idx.min(2);
        self.ensure_three_master_layers(state);
        let cur = self.active_master_index.min(2);
        let (cur_c, cur_f) = (state.contours.clone(), state.closed_flags());
        if let Some(m_cur) = state.companion_master_layers.get_mut(cur) {
            (m_cur.contours, m_cur.closed_flags) = (cur_c, cur_f);
        }
        if let Some(m_target) = state.companion_master_layers.get(idx).cloned() {
            let before = state.snapshot();
            state.contours = m_target.contours;
            state.sync_paths_from_contours();
            state.record_mutation("Switch Active Master Layer", before);
        }
        self.active_master_index = idx;
        self.master_weight_axis = match idx { 0 => WGHT_MIN, 1 => WGHT_REG, _ => WGHT_MAX };
        state.show_master_compatibility = true;
        self.push_log(format!("M3.1: Master '{}' geactiveerd (wght={:.0})", MASTER_LABELS[idx], self.master_weight_axis));
    }

    #[rustfmt::skip]
    pub fn copy_active_contours_to_all_masters(&mut self, state: &mut GrafiaCanvasState) {
        let (reg, flags) = (state.contours.clone(), state.closed_flags());
        let light = shift_contours(&reg, LIGHT_SHIFT_DX_UPM, LIGHT_SHIFT_DY_UPM);
        let bold = shift_contours(&reg, BOLD_SHIFT_DX_UPM, BOLD_SHIFT_DY_UPM);
        state.set_companion_master_layers(vec![
            CompanionMasterLayer { id: 1, name: "Light".into(), color_rgba: [52, 116, 178, 185], contours: light, closed_flags: flags.clone(), anchors: state.anchors.clone(), editable: true },
            CompanionMasterLayer { id: 2, name: "Regular".into(), color_rgba: [64, 152, 138, 185], contours: reg, closed_flags: flags.clone(), anchors: state.anchors.clone(), editable: true },
            CompanionMasterLayer { id: 3, name: "Bold".into(), color_rgba: [198, 78, 92, 185], contours: bold, closed_flags: flags, anchors: state.anchors.clone(), editable: true },
        ]);
        state.show_master_compatibility = true;
        self.push_log("M3.1: Contouren gekopieerd over Light / Regular / Bold");
    }

    #[rustfmt::skip]
    pub fn apply_live_weight_interpolation(&mut self, wght: f64, state: &mut GrafiaCanvasState) {
        let w = wght.clamp(WGHT_MIN, WGHT_MAX);
        self.master_weight_axis = w;
        self.ensure_three_master_layers(state);
        let (m0, m1, m2) = (&state.companion_master_layers[0].contours, &state.companion_master_layers[1].contours, &state.companion_master_layers[2].contours);
        let interp = if w <= WGHT_REG {
            lerp_contour_sets(m0, m1, (w - WGHT_MIN) / (WGHT_REG - WGHT_MIN))
        } else {
            lerp_contour_sets(m1, m2, (w - WGHT_REG) / (WGHT_MAX - WGHT_REG))
        };
        let before = state.snapshot();
        state.contours = interp;
        state.sync_paths_from_contours();
        state.record_mutation("Interpolate Master Weight", before);
    }

    #[rustfmt::skip]
    pub fn add_interactive_postscript_hint(&mut self, horizontal: bool, state: &mut GrafiaCanvasState) -> u64 {
        let mut coords: Vec<(NodeId, f64)> = state.selected_nodes.iter().filter_map(|&id| {
            state.find_node(id).map(|n| (id, if horizontal { n.point.y.0 } else { n.point.x.0 }))
        }).collect();
        coords.sort_by(|a, b| a.1.total_cmp(&b.1));
        let (origin_upm, width_upm, start_node, end_node) = match coords.as_slice() {
            [(id0, c0), .., (id1, c1)] if (*c1 - *c0).abs() > 1.0 => (*c0, *c1 - *c0, Some(*id0), Some(*id1)),
            [(id0, c0)] => (*c0, DEFAULT_PS_STEM_W_UPM, Some(*id0), None),
            _ => (0.0, DEFAULT_PS_STEM_W_UPM, None, None),
        };
        let next_id = state.postscript_hints.iter().map(|h| h.id).max().unwrap_or(0) + 1;
        state.add_postscript_hint(PostScriptHint {
            id: next_id, axis: if horizontal { PostScriptHintAxis::Horizontal } else { PostScriptHintAxis::Vertical },
            origin_upm, width_upm, is_ghost: false, top_ghost: false, start_node, end_node, selected: true,
        });
        state.select_postscript_hint(Some(next_id));
        self.push_log(format!("M3.2: PostScript {}-Hint #{next_id} ({origin_upm:.0} + {width_upm:.0} UPM)", if horizontal { "H" } else { "V" }));
        next_id
    }

    #[rustfmt::skip]
    pub fn add_interactive_truetype_instruction(&mut self, state: &mut GrafiaCanvasState) -> Option<u64> {
        let all_ids: Vec<NodeId> = if !state.selected_nodes.is_empty() {
            state.selected_nodes.clone()
        } else {
            state.contours.iter().flat_map(|c| c.iter().map(|n| n.id)).take(2).collect()
        };
        let &n0 = all_ids.first()?;
        let n1_opt = all_ids.get(1).copied().filter(|&id| id != n0);
        let next_id = state.truetype_instructions.iter().map(|i| i.id).max().unwrap_or(0) + 1;
        let ppem = state.truetype_instructor_ppem.max(12);
        state.add_truetype_instruction(TrueTypeVisualInstruction {
            id: next_id, kind: if n1_opt.is_some() { TrueTypeInstructionKind::Stem } else { TrueTypeInstructionKind::Anchor },
            source_node: n1_opt.map(|_| n0), target_node: n1_opt.unwrap_or(n0), ppem,
            round_mode: TrueTypeRoundingGrid::ToGrid, stem_index: Some(0), zone_index: Some(0),
            delta_pixels: 0.0, x_axis: false, selected: true,
        });
        state.select_truetype_instruction(Some(next_id));
        state.set_pixel_preview_ppem(Some(ppem));
        self.push_log(format!("M3.2: TrueType Instructie #{next_id} op {ppem} PPEM"));
        Some(next_id)
    }

    #[rustfmt::skip]
    pub fn delete_active_hint_or_instruction(&mut self, state: &mut GrafiaCanvasState) -> bool {
        if state.delete_selected_postscript_hint() { return true; }
        if let Some(id) = state.selected_truetype_instruction {
            let kept: Vec<TrueTypeVisualInstruction> = state.truetype_instructions.iter().filter(|i| i.id != id).cloned().collect();
            state.selected_truetype_instruction = None;
            state.set_truetype_instructions(kept);
            return true;
        }
        false
    }

    #[rustfmt::skip]
    pub fn set_hinting_ppem(&mut self, ppem: u16, state: &mut GrafiaCanvasState) {
        let safe = ppem.clamp(8, 128);
        state.set_truetype_instructor_ppem(safe);
        state.set_pixel_preview_ppem(Some(safe));
        self.push_log(format!("M3.2: Hinting & Pixel-Preview ingesteld op {safe} PPEM"));
    }

    #[rustfmt::skip]
    pub fn run_parameterized_auto_trace(&mut self, state: &mut GrafiaCanvasState) -> bool {
        if state.background_image.is_none() { self.apply_auto_trace_bg_image_preset(state); }
        let cfg = AutoTraceConfig {
            threshold_mode: AutoTraceThresholdMode::GlobalLuminance(self.trace_threshold_u8),
            fit_error_upm: self.trace_tolerance_upm, ..AutoTraceConfig::default()
        };
        let ok = state.trace_active_background_image(&cfg);
        self.push_log(format!("M3.3: Auto-Trace uitgevoerd (thr={}, err={:.1} UPM, ok={ok})", self.trace_threshold_u8, self.trace_tolerance_upm));
        ok
    }

    #[rustfmt::skip]
    pub fn adjust_kerning_pair_delta(&mut self, left: &str, right: &str, delta_upm: i32, state: &mut GrafiaCanvasState) -> i32 {
        let val = self.kerning_pairs.entry((left.to_owned(), right.to_owned())).or_insert(0);
        *val = (*val + delta_upm).clamp(-400, 400);
        let new_k = *val;
        if state.text_stream.slots.len() > 1 {
            for i in 1..state.text_stream.slots.len() {
                if state.text_stream.slots[i - 1].glyph.name == left && state.text_stream.slots[i].glyph.name == right {
                    state.text_stream.slots[i].kern_with_prev = new_k;
                }
            }
            state.text_stream.recompute_origins();
            state.bump_content_generation();
        }
        self.push_log(format!("M3.4: Kerning ({left}, {right}) = {new_k} UPM"));
        new_k
    }

    #[rustfmt::skip]
    pub fn render_ws3_interactive_workbench(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState, tm: &MacTheme) {
        ui.separator();
        ui.label(section_header_text("M3.1 MULTI-MASTER & WGHT-AS (100–900)", tm));
        ui.horizontal(|ui| {
            MacSegmentedControl::new(&MASTER_LABELS, self.active_master_index.min(2)).id_salt("ws3_master_layer_seg").theme(tm).show(ui, |idx| {
                self.switch_active_master_layer(idx, state);
            });
            if icon_tile(ui, "\u{f77e}", "Kopieer & Synchroniseer actieve contouren naar Light / Regular / Bold") {
                self.copy_active_contours_to_all_masters(state);
            }
        });
        let mut wght = self.master_weight_axis;
        ui.spacing_mut().slider_width = 128.0;
        if ui.add(Slider::new(&mut wght, WGHT_MIN..=WGHT_MAX).text("wght")).on_hover_text("Live lineaire interpolatie tussen Light (100), Regular (400) en Bold (900)").changed() {
            self.apply_live_weight_interpolation(wght, state);
        }
        ui.separator();
        ui.label(section_header_text("M3.2 HINTING EDITOR & PPEM RASTER", tm));
        let cur_p = PPEM_CHOICES.iter().position(|&p| p == state.truetype_instructor_ppem).unwrap_or(1);
        MacSegmentedControl::new(&PPEM_LABELS, cur_p).id_salt("ws3_ppem_seg").theme(tm).show(ui, |idx| {
            self.set_hinting_ppem(PPEM_CHOICES[idx], state);
        });
        Grid::new("ws3_hinting_actions_4col").num_columns(4).spacing([4.0, 4.0]).show(ui, |g_ui| {
            if icon_tile(g_ui, "+H", "PostScript Horizontale Stam-Hint toevoegen vanuit selectie") { let _ = self.add_interactive_postscript_hint(true, state); }
            if icon_tile(g_ui, "+V", "PostScript Verticale Stam-Hint toevoegen vanuit selectie") { let _ = self.add_interactive_postscript_hint(false, state); }
            if icon_tile(g_ui, "+TT", "TrueType Anker/Stam-Instructie toevoegen op actief PPEM-raster") { let _ = self.add_interactive_truetype_instruction(state); }
            if icon_tile(g_ui, "−", "Geselecteerde PostScript of TrueType Hint verwijderen") { let _ = self.delete_active_hint_or_instruction(state); }
            g_ui.end_row();
        });
        ui.separator();
        ui.label(section_header_text("M3.3 SCAN AUTO-TRACE & M3.4 KERNING", tm));
        ui.horizontal(|ui| {
            ui.add(Slider::new(&mut self.trace_threshold_u8, 32..=224).text("Luma")).on_hover_text("Helderheids-drempelwaarde (32..224) voor Scan Auto-Trace");
            if icon_tile(ui, "\u{f804}", "Voer Scan Auto-Trace uit met deze Luma & Tolerantie") { let _ = self.run_parameterized_auto_trace(state); }
        });
        ui.add(Slider::new(&mut self.trace_tolerance_upm, 1.0..=25.0).text("Tol UPM")).on_hover_text("Bézier curve-fit fouttolerantie in UPM");
        self.render_compact_kerning_table(ui, state);
    }

    #[rustfmt::skip]
    pub fn render_compact_kerning_table(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState) {
        let mut pending_delta: Option<(String, String, i32)> = None;
        Grid::new("ws_kerning_pairs_compact_grid").num_columns(4).spacing([6.0, 4.0]).show(ui, |g_ui| {
            for ((l, r), &val) in &self.kerning_pairs {
                g_ui.label(format!("{l}–{r}: {val}"));
                if g_ui.small_button("−5").on_hover_text("Versmal kerning-paar met −5 UPM").clicked() {
                    pending_delta = Some((l.clone(), r.clone(), -KERN_STEP_UPM));
                }
                if g_ui.small_button("+5").on_hover_text("Verbreed kerning-paar met +5 UPM").clicked() {
                    pending_delta = Some((l.clone(), r.clone(), KERN_STEP_UPM));
                }
                if g_ui.small_button("T").on_hover_text("Toon dit paar direct in de tekststroom op het canvas").clicked() {
                    state.activate_tool(CanvasTool::Text);
                }
                g_ui.end_row();
            }
        });
        if let Some((l, r, d)) = pending_delta {
            let _ = self.adjust_kerning_pair_delta(&l, &r, d, state);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
pub fn verify_m3_letter_studio_workflows() {
    use super::super::GrafiaVectorCanvasDemo;
    use super::StudioCanvasTab;

    let mut app = GrafiaVectorCanvasDemo::new();
    app.host.open_or_activate_tab(StudioCanvasTab::glyph("A"), &mut app.state, &mut app.theme);
    let reg_pt0 = app.state.contours[0][0].point;
    app.host.switch_active_master_layer(0, &mut app.state);
    assert_eq!(app.host.active_master_index, 0);
    assert_ne!(app.state.contours[0][0].point, reg_pt0);
    app.host.switch_active_master_layer(2, &mut app.state);
    assert_eq!(app.host.active_master_index, 2);
    let bold_pt0 = app.state.contours[0][0].point;
    app.host.apply_live_weight_interpolation(650.0, &mut app.state);
    let mid_pt0 = app.state.contours[0][0].point;
    assert!(mid_pt0.x.0 > reg_pt0.x.0 && mid_pt0.x.0 < bold_pt0.x.0);

    app.host.set_hinting_ppem(24, &mut app.state);
    assert_eq!(app.state.truetype_instructor_ppem, 24);
    assert_eq!(app.state.show_pixel_preview_ppem, Some(24));
    let ps_id = app.host.add_interactive_postscript_hint(true, &mut app.state);
    assert_eq!(app.state.selected_postscript_hint, Some(ps_id));
    assert!(app.host.delete_active_hint_or_instruction(&mut app.state));
    assert!(app.state.postscript_hints.is_empty());
    let tt_id = app.host.add_interactive_truetype_instruction(&mut app.state);
    assert!(tt_id.is_some());
    assert!(app.host.delete_active_hint_or_instruction(&mut app.state));
    assert!(app.state.truetype_instructions.is_empty());

    (app.host.trace_threshold_u8, app.host.trace_tolerance_upm) = (110, 6.0);
    assert!(app.host.run_parameterized_auto_trace(&mut app.state));

    app.host.open_or_activate_tab(StudioCanvasTab::word_stream("AOVA"), &mut app.state, &mut app.theme);
    let orig_o_x = app.state.text_stream.slots[1].origin_x_upm;
    let new_k = app.host.adjust_kerning_pair_delta("A", "O", -15, &mut app.state);
    assert_eq!((new_k, app.state.text_stream.slots[1].kern_with_prev), (-50, -50));
    assert!((app.state.text_stream.slots[1].origin_x_upm - (orig_o_x - 15.0)).abs() < 1.0e-6);
}
