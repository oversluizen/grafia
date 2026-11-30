//! `SPEC-017 §2.9`, `SPEC-018` & `SPEC-019` Fase 4 (`M4.1`..`M4.4`): Apple HIG Icon Studio Workflows —
//! Sublaag-Beheer (`+L`, `⎘`, `−L`), Ronde macOS Color Wells & `COLRv1` Gradiënt-Kiezer (`Vlak`, `Lineair`, `Radiaal`),
//! Geordende `Vitrea` Liquid Glass Fysica (`IOR`, `Bevel`, `Fresnel`), en Gekaderde `16px / 24px / 32px` Crispness Wells.

use super::color_and_hinting_presets::{paint_kind_and_primary, PAINT_KIND_LABELS, SWATCH_PALETTE};
use super::icon_studio_showcase::{
    DEMO_DT_MAX_SEC, DEMO_DT_MIN_SEC, DEMO_OBLIQUE_DEG, DEMO_SYMMETRY_CENTER,
};
use super::inspector_ui::{icon_tile, icon_tile_toggle};
use super::sonoma_top_bar::section_header_text;
use super::toolbar_specs::GRID_SPACING_DP;
use super::{DemoPreset, MockFontHost, ShowcaseChapter};
use egui::{
    Color32, ColorImage, CornerRadius, Grid, Image, Sense, Slider, Stroke, StrokeKind,
    TextureOptions, Ui, Vec2,
};
use egui_macview::{MacSegmentedControl, MacSymbol};
use grafia::adapters::{CanvasTool, CanvasViewMode, GrafiaCanvasState};
use grafia::core::{
    CanvasColorSublayer, ColorLayerPaint, ContourStrokeStyle, DrawDirection, LineCapStyle,
    LineJoinStyle, StrokePosition, SymbolColorRenderingMode, SymbolHierarchyLevel, SymbolLayerTag,
};

const CRISPNESS_SIZES_PX: [u32; 3] = [16, 24, 32];
const CRISPNESS_DISPLAY_DP: [f32; 3] = [16.0, 22.0, 28.0];
const STROKE_CYCLE_WIDTHS_UPM: [f64; 3] = [0.0, 24.0, 40.0];
const KNOCKOUT_SLIDER_MAX_UPM: f64 = 48.0;

impl MockFontHost {
    #[rustfmt::skip]
    pub fn add_color_sublayer_from_active_contours(&mut self, st: &mut GrafiaCanvasState) -> usize {
        let before = st.snapshot();
        let next_idx = st.color_sublayers.len();
        let next_id = st.color_sublayers.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        let picked: Vec<_> = st.glyph.contours.iter().filter(|c| c.nodes.iter().any(|n| st.selected_nodes.contains(&n.id))).cloned().collect();
        let contours = if picked.is_empty() { st.glyph.contours.clone() } else { picked };
        let (rgba, _) = SWATCH_PALETTE[next_idx % SWATCH_PALETTE.len()];
        let mut subs = st.color_sublayers.clone();
        subs.push(CanvasColorSublayer { id: next_id, name: format!("Layer{next_id}"), contours, paint: ColorLayerPaint::Solid { rgba }, opacity: 0.92, visible: true, locked: false });
        st.set_color_sublayers(subs);
        while st.icon_studio.symbol_layer_tags.len() < st.color_sublayers.len() {
            let g = (st.icon_studio.symbol_layer_tags.len() as u8).saturating_add(1).max(1);
            st.icon_studio.symbol_layer_tags.push(SymbolLayerTag { layer_group: g, ..Default::default() });
        }
        st.select_color_sublayer(Some(next_idx));
        st.record_mutation("Add Color Sublayer", before);
        self.push_log(format!("M4.1: Kleurlaag L{} toegevoegd", next_idx + 1));
        next_idx
    }

    #[rustfmt::skip]
    pub fn duplicate_selected_color_sublayer(&mut self, st: &mut GrafiaCanvasState) -> Option<usize> {
        let sel = st.selected_color_sublayer_index()?;
        let mut copy = st.color_sublayers.get(sel)?.clone();
        let before = st.snapshot();
        let next_id = st.color_sublayers.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        (copy.id, copy.name) = (next_id, format!("Layer{next_id}"));
        let mut subs = st.color_sublayers.clone();
        let new_idx = (sel + 1).min(subs.len());
        subs.insert(new_idx, copy);
        let tag = st.icon_studio.symbol_layer_tags.get(sel).copied().unwrap_or_default();
        if new_idx <= st.icon_studio.symbol_layer_tags.len() {
            st.icon_studio.symbol_layer_tags.insert(new_idx, tag);
        }
        st.set_color_sublayers(subs);
        st.select_color_sublayer(Some(new_idx));
        st.record_mutation("Duplicate Color Sublayer", before);
        self.push_log(format!("M4.1: Kleurlaag L{} gedupliceerd naar L{}", sel + 1, new_idx + 1));
        Some(new_idx)
    }

    #[rustfmt::skip]
    pub fn delete_selected_color_sublayer(&mut self, st: &mut GrafiaCanvasState) -> bool {
        let Some(sel) = st.selected_color_sublayer_index().filter(|&i| i < st.color_sublayers.len()) else {
            return false;
        };
        let before = st.snapshot();
        let mut subs = st.color_sublayers.clone();
        subs.remove(sel);
        if sel < st.icon_studio.symbol_layer_tags.len() {
            st.icon_studio.symbol_layer_tags.remove(sel);
        }
        st.set_color_sublayers(subs);
        st.select_color_sublayer((!st.color_sublayers.is_empty()).then(|| sel.min(st.color_sublayers.len() - 1)));
        st.record_mutation("Delete Color Sublayer", before);
        self.push_log(format!("M4.1: Kleurlaag L{} verwijderd", sel + 1));
        true
    }

    #[rustfmt::skip]
    pub fn render_icon_studio_and_kinetic_bar(&mut self, ui: &mut Ui, st: &mut GrafiaCanvasState) {
        if st.icon_studio.kinetic.playing {
            let dt = ui.input(|i| i.stable_dt).clamp(DEMO_DT_MIN_SEC, DEMO_DT_MAX_SEC);
            st.step_kinetic_timeline(f64::from(dt));
            ui.ctx().request_repaint();
        }
        let is = &st.icon_studio;
        if self.studio_mode != super::StudioWorkspaceMode::IconStudio && self.active_chapter != ShowcaseChapter::IconStudioEnAnimatie
            && st.active_tool != CanvasTool::ShapeBuilder && is.variable_width_strokes.is_empty() && is.radial_symmetry.fold_count <= 1 && !is.kinetic.is_active()
        {
            return;
        }
        let tm = self.active_mac_theme();
        self.render_icon_templates_and_sublayers(ui, st);
        ui.separator();
        self.render_sublayer_style_and_color_modes(ui, st, &tm);
        ui.separator();
        self.render_icon_geometry_and_optical_controls(ui, st, &tm);
    }

    #[rustfmt::skip]
    fn render_icon_templates_and_sublayers(&mut self, ui: &mut Ui, st: &mut GrafiaCanvasState) {
        const TMPL_TILES: [(&str, &str, Option<DemoPreset>); 4] = [
            (MacSymbol::Plus.as_str(), "Nieuw 800×800 Keyline Icoon-Artboard [⌘N]", None),
            ("\u{f7ff}", "Wi-Fi Signaal & 4 Apple Kleurmodi (Case 31)", Some(DemoPreset::KineticWifiBounceAndColorModes)),
            ("\u{f7c9}", "Microfoon Knockout-Slash 22 UPM Halo (Case 33)", Some(DemoPreset::KineticMicrophoneKnockoutHalo)),
            ("\u{f618}", "Planaire Vormenbouwer & VarWidth (Case 26)", Some(DemoPreset::IconPlanarShapeBuilderMerge)),
        ];
        Grid::new("icon_studio_templates_grid_4col").num_columns(4).spacing([GRID_SPACING_DP * 2.0, GRID_SPACING_DP * 2.0]).show(ui, |g_ui| {
            for (ic, tip, preset) in TMPL_TILES {
                if icon_tile(g_ui, ic, tip) {
                    match preset { Some(p) => self.apply_icon_studio_preset(p, st), None => self.apply_blank_icon_artboard_preset(st) }
                }
            }
            g_ui.end_row();
        });
        let sel = st.selected_color_sublayer_index();
        Grid::new("icon_sublayer_crud_row_4col").num_columns(4).spacing([GRID_SPACING_DP * 2.0, GRID_SPACING_DP * 2.0]).show(ui, |g_ui| {
            if icon_tile(g_ui, "+L", "M4.1 Nieuwe Kleurlaag aanmaken vanuit huidige contouren") { let _ = self.add_color_sublayer_from_active_contours(st); }
            if icon_tile(g_ui, "\u{f77e}", "M4.1 Geselecteerde kleurlaag dupliceren") { let _ = self.duplicate_selected_color_sublayer(st); }
            if icon_tile(g_ui, "−L", "M4.1 Geselecteerde kleurlaag verwijderen") { let _ = self.delete_selected_color_sublayer(st); }
            if icon_tile(g_ui, "↕", "Z-Order Wisselen [⌘] / ⌘[]") && !st.reorder_selected_color_sublayer(1) {
                let _ = st.reorder_selected_color_sublayer(-1);
            }
            g_ui.end_row();
        });
        if !st.color_sublayers.is_empty() {
            Grid::new("icon_sublayer_tabs_4col").num_columns(4).spacing([GRID_SPACING_DP * 2.0, GRID_SPACING_DP * 2.0]).show(ui, |g_ui| {
                for idx in 0..st.color_sublayers.len() {
                    let tip = st.color_sublayers.get(idx).map_or_else(String::new, |s| format!("Sublaag {} · {}", idx + 1, s.name));
                    if icon_tile_toggle(g_ui, sel == Some(idx), &format!("L{}", idx + 1), &tip) {
                        st.select_color_sublayer(Some(idx));
                        if let Some(sub) = st.color_sublayers.get(idx) {
                            st.selected_nodes = sub.contours.iter().flat_map(|c| c.nodes.iter().map(|n| n.id)).collect();
                        }
                    }
                    if idx % 4 == 3 { g_ui.end_row(); }
                }
            });
        }
    }

    #[rustfmt::skip]
    fn render_sublayer_style_and_color_modes(&mut self, ui: &mut Ui, st: &mut GrafiaCanvasState, tm: &egui_macview::MacTheme) {
        if let Some(sel_idx) = st.selected_color_sublayer_index() {
            let cur_tag = st.icon_studio.symbol_layer_tags.get(sel_idx).copied().unwrap_or_default();
            const HIER_TILES: [(SymbolHierarchyLevel, &str, &str); 3] = [
                (SymbolHierarchyLevel::Primary, "1°", "Primaire Hiërarchielaag (100% Dekking)"),
                (SymbolHierarchyLevel::Secondary, "2°", "Secundaire Hiërarchielaag (50% Dekking)"),
                (SymbolHierarchyLevel::Tertiary, "3°", "Tertiaire Hiërarchielaag (25% Dekking)"),
            ];
            Grid::new("icon_sublayer_tags_grid_4col").num_columns(4).spacing([GRID_SPACING_DP * 2.0, GRID_SPACING_DP * 2.0]).show(ui, |g_ui| {
                for (lvl, lbl, tip) in HIER_TILES {
                    if icon_tile_toggle(g_ui, cur_tag.hierarchy_level == lvl, lbl, tip) { let _ = st.set_selected_sublayer_hierarchy_level(lvl); }
                }
                let (dir_icon, dir_tip, next_dir) = match cur_tag.draw_direction {
                    DrawDirection::StartToEnd => ("→", "Tekenrichting: Start → Eind", DrawDirection::CenterOut),
                    DrawDirection::CenterOut => ("↔", "Tekenrichting: Midden ↔ Uit (SF Symbols 7)", DrawDirection::EndToStart),
                    DrawDirection::EndToStart => ("←", "Tekenrichting: Eind → Start", DrawDirection::StartToEnd),
                };
                if icon_tile(g_ui, dir_icon, dir_tip) { let _ = st.set_selected_sublayer_draw_direction(next_dir); }
                g_ui.end_row();
            });
            let (cur_kind, cur_rgba) = st.color_sublayers.get(sel_idx).map_or((0, SWATCH_PALETTE[0].0), |s| paint_kind_and_primary(&s.paint));
            MacSegmentedControl::new(&PAINT_KIND_LABELS, cur_kind).id_salt("m42_paint_kind_seg").theme(tm).show(ui, |idx| {
                let _ = self.set_selected_sublayer_paint_kind(idx, st);
            });
            ui.horizontal(|ui| {
                for (rgba, name) in SWATCH_PALETTE {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                    let c32 = Color32::from_rgba_unmultiplied(rgba[0], rgba[1], rgba[2], rgba[3]);
                    let is_sel = cur_rgba[0] == rgba[0] && cur_rgba[1] == rgba[1] && cur_rgba[2] == rgba[2];
                    ui.painter().circle_filled(rect.center(), 8.0, c32);
                    ui.painter().circle_stroke(rect.center(), 8.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 0, 0, 45)));
                    if is_sel || resp.hovered() {
                        let ring_col = if is_sel { Color32::from_rgb(0, 122, 255) } else { tm.secondary_label() };
                        ui.painter().circle_stroke(rect.center(), 10.2, Stroke::new(1.5, ring_col));
                    }
                    if resp.on_hover_text(format!("M4.2 Apple Color Well: {name}")).clicked() {
                        let _ = self.set_selected_sublayer_swatch_rgba(rgba, st);
                    }
                }
            });
            Self::render_selected_sublayer_stroke_and_halo(ui, st, sel_idx, cur_tag.knockout_margin_upm);
        }
        const CM_TILES: [(&str, &str); 4] = [
            ("\u{f7f8}", "Monochrome Kleurmodus — Uniforme tintkleur"),
            ("\u{f7ff}", "Hierarchical Kleurmodus — 100% / 50% / 25% dekking"),
            ("\u{f80d}", "Palette Kleurmodus — 3-kleuren triade voor 1°/2°/3°"),
            ("\u{f77e}", "Multicolor & COLRv1 Kleurmodus — Originele verlopen"),
        ];
        Grid::new("icon_color_modes_grid_4col").num_columns(4).spacing([GRID_SPACING_DP * 2.0, GRID_SPACING_DP * 2.0]).show(ui, |g_ui| {
            for (idx, (ic, tip)) in CM_TILES.into_iter().enumerate() {
                let (_, mode) = SymbolColorRenderingMode::preset_by_index(idx);
                let on = std::mem::discriminant(&st.icon_studio.color_mode) == std::mem::discriminant(&mode);
                if icon_tile_toggle(g_ui, on, ic, tip) { st.set_symbol_color_rendering_mode(mode); }
            }
            g_ui.end_row();
        });
    }

    #[rustfmt::skip]
    fn render_selected_sublayer_stroke_and_halo(ui: &mut Ui, st: &mut GrafiaCanvasState, sel_idx: usize, cur_ko: f64) {
        ui.spacing_mut().slider_width = 110.0;
        ui.horizontal(|ui| {
            if let Some(cid) = st.color_sublayers.get(sel_idx).and_then(|s| s.contours.first().map(|c| c.id)) {
                let cur_w = st.contour_strokes.get(&cid).map_or(0.0, |s| s.width);
                if icon_tile_toggle(ui, cur_w > 0.0, &format!("{cur_w:.0}pt"), "Wissel streekdikte (0 / 24 / 40 UPM)") {
                    let next_w = STROKE_CYCLE_WIDTHS_UPM.iter().copied().find(|&w| w > cur_w + 1.0).unwrap_or(0.0);
                    st.set_contour_stroke(cid, ContourStrokeStyle {
                        width: next_w, height: next_w, position: StrokePosition::Center,
                        cap_start: LineCapStyle::Round, cap_end: LineCapStyle::Round, join: LineJoinStyle::Round,
                    });
                }
            }
            let mut ko = cur_ko;
            if ui.add(Slider::new(&mut ko, 0.0..=KNOCKOUT_SLIDER_MAX_UPM).text("Halo")).changed() {
                let _ = st.set_selected_sublayer_knockout_margin(ko);
            }
        });
    }

    #[rustfmt::skip]
    fn render_icon_geometry_and_optical_controls(&mut self, ui: &mut Ui, st: &mut GrafiaCanvasState, tm: &egui_macview::MacTheme) {
        let folds = st.icon_studio.radial_symmetry.fold_count;
        Grid::new("icon_geom_optical_grid_4col").num_columns(4).spacing([GRID_SPACING_DP * 2.0, GRID_SPACING_DP * 2.0]).show(ui, |g_ui| {
            let vw_empty = st.icon_studio.variable_width_strokes.is_empty();
            let (vw_ic, vw_tip) = if vw_empty { ("\u{f500}", "Variabele Lijndikte-Pinnen (+VarWidth)") } else { ("\u{f80c}", "Lijndikte Vastbakken (Bake Variable Width)") };
            if icon_tile(g_ui, vw_ic, vw_tip) {
                if vw_empty {
                    if let Some(c) = st.glyph.contours.last() { st.set_variable_width_stroke(Self::default_demo_var_width_spec(c.id)); }
                } else {
                    let _ = st.bake_variable_width_strokes();
                }
            }
            if icon_tile_toggle(g_ui, folds > 1, "\u{f544}", "Radiale Symmetrie-Rozet (1× / 4× / 6×)") {
                st.icon_studio.radial_symmetry.fold_count = if folds == 1 { 4 } else { 7 - folds.min(6) };
                st.icon_studio.radial_symmetry.center = DEMO_SYMMETRY_CENTER;
                st.bump_content_generation();
            }
            if icon_tile(g_ui, "\u{f7da}", "Optisch Oblique +12° [⌘⇧I]") { let _ = st.apply_optical_oblique(DEMO_OBLIQUE_DEG, true); }
            if icon_tile(g_ui, "\u{f6f4}", "5-Staps Icoon-Normalisatie (Clean)") { let _ = st.normalize_icon_contours(Some(1.0)); }
            g_ui.end_row();
            if icon_tile(g_ui, "\u{f77e}", "Vitrea Liquid Glass → Bake COLRv1") && st.bake_liquid_glass_to_colrv1() {
                st.view_mode = CanvasViewMode::PreviewFilled;
            }
            if icon_tile(g_ui, "\u{f6e5}", "2-Weg W3C / Apple SF Symbol SVG Roundtrip") {
                let svg = st.export_kinetic_symbol_to_svg();
                let _ = st.import_kinetic_symbol_from_svg(&svg);
            }
            if icon_tile(g_ui, "⊕", "Optische Balans-Uitlijning (Play-Optica ⊕)") { let _ = st.align_icon_to_optical_center(); }
            if folds > 1 && icon_tile(g_ui, "\u{f53d}", "Symmetrie-Rozet Vastbakken (Bake Symmetry)") { let _ = st.bake_radial_symmetry(); }
            g_ui.end_row();
        });
        ui.label(section_header_text("M4.3 VITREA GLAS & M4.4 CRISPNESS (16/24/32)", tm));
        ui.spacing_mut().slider_width = 52.0;
        let (mut ior, mut dome, mut spec) = (st.icon_studio.liquid_glass.ior_base, st.icon_studio.liquid_glass.dome_radius_upm, st.icon_studio.liquid_glass.specular_intensity);
        ui.horizontal(|ui| {
            let c1 = ui.add(Slider::new(&mut ior, 1.10..=2.35).text("IOR")).on_hover_text("Brekingsindex (1.10..2.35)").changed();
            let c2 = ui.add(Slider::new(&mut dome, 8.0..=140.0).text("Bvl")).on_hover_text("Randafschuining / Dome-straal in UPM").changed();
            if c1 || c2 { self.set_liquid_glass_params(ior, dome, spec, st); }
        });
        ui.horizontal(|ui| {
            if ui.add(Slider::new(&mut spec, 0.10..=2.00).text("Glans")).on_hover_text("Fresnel Spiegelglans-intensiteit").changed() {
                self.set_liquid_glass_params(ior, dome, spec, st);
            }
        });
        ui.horizontal(|ui| self.render_crispness_multi_size_strip(ui, st, tm));
    }

    #[rustfmt::skip]
    fn render_crispness_multi_size_strip(&mut self, ui: &mut Ui, st: &GrafiaCanvasState, tm: &egui_macview::MacTheme) {
        let (gen, dark) = (st.content_generation(), st.theme.is_dark());
        let hit = self.crispness_badge_cache.as_ref().is_some_and(|(g, d, _)| *g == gen && *d == dark);
        if !hit {
            let imgs = CRISPNESS_SIZES_PX.map(|px| {
                let rgba = st.render_icon_crispness_preview_rgba(px);
                let dim = px as usize;
                ColorImage::from_rgba_unmultiplied([dim, dim], &rgba)
            });
            if let Some((g, d, texs)) = &mut self.crispness_badge_cache {
                for (tex, img) in texs.iter_mut().zip(imgs) { tex.set(img, TextureOptions::NEAREST); }
                (*g, *d) = (gen, dark);
            } else {
                let [img0, img1, img2] = imgs;
                let texs = [(0, img0), (1, img1), (2, img2)].map(|(i, img)| {
                    ui.ctx().load_texture(format!("icon_crispness_{}px", CRISPNESS_SIZES_PX[i]), img, TextureOptions::NEAREST)
                });
                self.crispness_badge_cache = Some((gen, dark, texs));
            }
        }
        if let Some((_, _, texs)) = &self.crispness_badge_cache {
            for (i, tex) in texs.iter().enumerate() {
                ui.label(format!("{}px", CRISPNESS_SIZES_PX[i]));
                let (well_r, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
                ui.painter().rect(well_r, CornerRadius::same(6), Color32::from_rgba_unmultiplied(244, 246, 250, 235), Stroke::new(1.0, tm.separator()), StrokeKind::Inside);
                let img_r = egui::Rect::from_center_size(well_r.center(), Vec2::splat(CRISPNESS_DISPLAY_DP[i]));
                Image::from_texture((tex.id(), img_r.size())).paint_at(ui, img_r);
            }
        }
    }
}
