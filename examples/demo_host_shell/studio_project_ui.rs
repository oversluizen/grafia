//! `SPEC-019` Fase 1 & 2 (`M1.1`..`M2.4`): Apple HIG `StudioProject` Catalog,
//! 1:1 Synchronized Pill Tab Bar, Live Vector Thumbnail Cards in `[ ▦ Overzicht ]`, and W3C SVG Export.

use super::icon_hero_templates::{
    build_compass_rosette_petal, build_microphone_knockout_hero_icon,
    build_orbit_motion_path_hero_icon, build_play_optical_hero_icon, build_wifi_hero_icon,
};
use super::sonoma_top_bar::{liquid_glass_capsule_frame, section_header_text, StudioWorkspaceMode};
use super::MockFontHost;
use egui::{
    pos2, Color32, CornerRadius, FontId, Grid, Pos2, Rect, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2,
};
use egui_macview::{MacSegmentedControl, MacSymbol, MacTheme};
use grafia::adapters::GrafiaCanvasState;
use grafia::core::{contour_to_bezpath_with_splines, Glyph, GlyphContour, Node, NodeId, NodeType};
use grafia::tokens::GrafiaTheme;
use kurbo::PathEl;

const GRID_CARD_W_DP: f32 = 136.0;
const GRID_CARD_H_DP: f32 = 96.0;
const GRID_COLS_MIN: usize = 3;
const GRID_COLS_MAX: usize = 8;
const GRID_COL_STEP_DP: f32 = 148.0;
const GRID_SPACING_DP: f32 = 10.0;
const THUMB_FLATTEN_TOL: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontGridFilter {
    #[default]
    All,
    Letters,
    Digits,
    Icons,
}

#[rustfmt::skip]
impl FontGridFilter {
    pub const LABELS: [&'static str; 4] = ["Alles", "Letters A–Z", "Cijfers 0–9", "Iconen ❖"];
    #[must_use]
    pub fn matches(self, name: &str) -> bool {
        match self {
            Self::All => true, Self::Icons => name.contains('.'),
            Self::Digits => name.len() == 1 && name.chars().next().is_some_and(|c| c.is_ascii_digit()),
            Self::Letters => name.len() == 1 && name.chars().next().is_some_and(|c| c.is_ascii_alphabetic()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StudioCanvasTab {
    pub title: String,
    pub glyph_key: String,
    pub is_icon: bool,
    pub is_word_stream: bool,
}

#[rustfmt::skip]
impl StudioCanvasTab {
    #[must_use]
    pub fn glyph(key: impl Into<String>) -> Self {
        let k = key.into();
        let is_icon = k.contains('.');
        Self { title: if is_icon { format!("❖ {k}") } else { format!("/{k}") }, glyph_key: k, is_icon, is_word_stream: false }
    }
    #[must_use]
    pub fn word_stream(word: impl Into<String>) -> Self {
        let w = word.into();
        Self { title: format!("\"{w}\""), glyph_key: w, is_icon: false, is_word_stream: true }
    }
}

#[rustfmt::skip]
fn canonical_tab_key_for_state(state: &GrafiaCanvasState) -> (&str, bool) {
    if state.text_stream.slots.len() > 1 { return ("AOVA", true); }
    let mapped = match state.glyph.name.as_str() {
        "wifi.dot" => "wifi.signal", "icon.muteslash" => "mic.slash", "icon.play.optical" => "play.circle",
        "icon.orbit.motion" => "orbit.sensor", "icon.rosette" | "icon.shapebuilder" | "icon.varwidth" => "rosette.glass",
        other => other,
    };
    (mapped, false)
}

#[rustfmt::skip]
fn make_distinct_char_contours(ch: char) -> Vec<GlyphContour> {
    let u = ch as u64 * 20;
    let bar = |cid, b, x0, y0, x1, y1| GlyphContour::new(grafia::core::ContourId(cid), vec![
        Node::new(NodeId(b), x0, y0, NodeType::Corner), Node::new(NodeId(b + 1), x1, y0, NodeType::Corner),
        Node::new(NodeId(b + 2), x1, y1, NodeType::Corner), Node::new(NodeId(b + 3), x0, y1, NodeType::Corner),
    ]);
    match (ch as usize) % 5 {
        0 => vec![bar(1, u, 85.0, 0.0, 175.0, 700.0), bar(2, u + 4, 85.0, 590.0, 465.0, 700.0), bar(3, u + 8, 85.0, 310.0, 415.0, 415.0)],
        1 => vec![bar(1, u, 85.0, 0.0, 175.0, 700.0), bar(2, u + 4, 85.0, 0.0, 455.0, 110.0)],
        2 => vec![bar(1, u, 225.0, 0.0, 325.0, 700.0), bar(2, u + 4, 75.0, 590.0, 475.0, 700.0)],
        3 => vec![bar(1, u, 85.0, 0.0, 175.0, 700.0), bar(2, u + 4, 375.0, 0.0, 465.0, 700.0), bar(3, u + 8, 85.0, 295.0, 465.0, 405.0)],
        _ => vec![bar(1, u, 95.0, 0.0, 455.0, 700.0), bar(2, u + 4, 185.0, 115.0, 365.0, 585.0)],
    }
}

#[derive(Debug, Clone)]
pub struct CachedGlyphThumbnail {
    pub geometry_hash: u64,
    pub span_x: f32,
    pub span_y: f32,
    pub polylines: Vec<(bool, Vec<(f32, f32)>)>,
}

#[rustfmt::skip]
fn glyph_geometry_fnv1a(g: &Glyph) -> u64 {
    let mut bytes = Vec::with_capacity(16 + g.contours.len() * 64);
    bytes.extend_from_slice(&g.width.to_bits().to_le_bytes());
    bytes.extend_from_slice(&g.height.to_bits().to_le_bytes());
    for c in &g.contours {
        bytes.push(u8::from(c.closed));
        for n in &c.nodes {
            bytes.extend_from_slice(&n.point.x.0.to_bits().to_le_bytes());
            bytes.extend_from_slice(&n.point.y.0.to_bits().to_le_bytes());
        }
    }
    super::studio_persistence_io::fnv1a_64_checksum(&bytes)
}

#[rustfmt::skip]
fn build_cached_glyph_thumbnail(g: &Glyph, geometry_hash: u64) -> CachedGlyphThumbnail {
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for n in g.contours.iter().flat_map(|c| &c.nodes) {
        (min_x, min_y, max_x, max_y) = (min_x.min(n.point.x.0), min_y.min(n.point.y.0), max_x.max(n.point.x.0), max_y.max(n.point.y.0));
    }
    if !min_x.is_finite() { return CachedGlyphThumbnail { geometry_hash, span_x: 80.0, span_y: 80.0, polylines: Vec::new() }; }
    let (span_x, span_y, cx_upm, cy_upm) = ((max_x - min_x).max(80.0) as f32, (max_y - min_y).max(80.0) as f32, 0.5 * (min_x + max_x), 0.5 * (min_y + max_y));
    let mut polylines = Vec::with_capacity(g.contours.len());
    for c in g.contours.iter().filter(|c| c.nodes.len() >= 2) {
        let mut pts = Vec::with_capacity(32);
        let bez = contour_to_bezpath_with_splines(&c.nodes, c.closed, 0.0, &[]);
        kurbo::flatten(bez.iter(), THUMB_FLATTEN_TOL, |el| {
            if let PathEl::MoveTo(p) | PathEl::LineTo(p) = el { pts.push(((p.x - cx_upm) as f32, (cy_upm - p.y) as f32)); }
        });
        if pts.len() >= 2 { polylines.push((c.closed && pts.len() >= 3, pts)); }
    }
    CachedGlyphThumbnail { geometry_hash, span_x, span_y, polylines }
}

#[rustfmt::skip]
fn paint_cached_vector_thumbnail(ui: &mut Ui, card_rect: Rect, thumb: &CachedGlyphThumbnail, is_icon: bool, active: bool, tm: &MacTheme) {
    let painter = ui.painter();
    let preview_r = Rect::from_min_max(card_rect.min + Vec2::new(10.0, 8.0), pos2(card_rect.max.x - 10.0, card_rect.max.y - 32.0));
    let guide_col = tm.separator().gamma_multiply(0.55);
    if is_icon {
        painter.rect_stroke(preview_r.shrink(4.0), CornerRadius::same(4), Stroke::new(0.75, guide_col), StrokeKind::Inside);
        painter.circle_stroke(preview_r.center(), preview_r.height() * 0.38, Stroke::new(0.75, guide_col));
    } else {
        painter.line_segment([pos2(preview_r.min.x, preview_r.max.y - 6.0), pos2(preview_r.max.x, preview_r.max.y - 6.0)], Stroke::new(0.75, guide_col));
        painter.line_segment([pos2(preview_r.min.x, preview_r.min.y + 6.0), pos2(preview_r.max.x, preview_r.min.y + 6.0)], Stroke::new(0.75, guide_col));
    }
    if thumb.polylines.is_empty() { return; }
    let (scale, center) = (((preview_r.width() - 12.0) / thumb.span_x).min((preview_r.height() - 10.0) / thumb.span_y), preview_r.center());
    let stroke_col = if active { Color32::from_rgb(0, 102, 204) } else if is_icon { Color32::from_rgb(52, 116, 178) } else { tm.label() };
    for (closed, raw_pts) in &thumb.polylines {
        let scr_pts: Vec<Pos2> = raw_pts.iter().map(|&(dx, dy)| pos2(center.x + dx * scale, center.y + dy * scale)).collect();
        painter.add(if *closed { Shape::closed_line(scr_pts, Stroke::new(1.85, stroke_col)) } else { Shape::line(scr_pts, Stroke::new(2.25, stroke_col)) });
    }
}

impl MockFontHost {
    #[rustfmt::skip]
    pub fn populate_extended_studio_catalog(&mut self) {
        for (ch, w) in ('A'..='Z').map(|c| (c, 560.0)).chain(('0'..='9').map(|c| (c, 540.0))) {
            let k = ch.to_string();
            self.glyph_library.entry(k.clone()).or_insert_with(|| Self::make_box_glyph(&k, w, make_distinct_char_contours(ch)));
        }
        for (icon_name, contours) in [
            ("wifi.signal", build_wifi_hero_icon().0), ("mic.slash", build_microphone_knockout_hero_icon().0),
            ("play.circle", build_play_optical_hero_icon().0), ("orbit.sensor", build_orbit_motion_path_hero_icon().0),
            ("rosette.glass", vec![build_compass_rosette_petal()]),
        ] {
            let mut g = Self::make_box_glyph(icon_name, 800.0, contours);
            g.height = 800.0;
            self.glyph_library.insert(icon_name.to_owned(), g);
        }
    }

    #[rustfmt::skip]
    pub fn open_or_activate_tab(&mut self, tab: StudioCanvasTab, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) {
        self.sync_active_glyph_to_library(state);
        let idx = self.open_tabs.iter().position(|t| t.glyph_key == tab.glyph_key && t.is_word_stream == tab.is_word_stream).unwrap_or_else(|| {
            self.open_tabs.push(tab);
            self.open_tabs.len() - 1
        });
        (self.active_tab_index, self.show_font_grid_view) = (idx, false);
        self.load_tab_onto_canvas(idx, state, theme);
    }

    #[rustfmt::skip]
    pub fn create_new_glyph_or_icon(&mut self, is_icon: bool, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) -> String {
        self.sync_active_glyph_to_library(state);
        let n = (1..=9999).find(|&i| !self.glyph_library.contains_key(&if is_icon { format!("icon.custom{i}") } else { format!("glyph{i}") })).unwrap_or(1);
        let key = if is_icon { format!("icon.custom{n}") } else { format!("glyph{n}") };
        let (w, h, c) = if is_icon {
            (800.0, 800.0, Self::make_rect_contour(1, 900 + n as u64 * 10, 180.0, 180.0, 620.0, 620.0))
        } else {
            (560.0, 1000.0, Self::make_rect_contour(1, 900 + n as u64 * 10, 90.0, 0.0, 470.0, 700.0))
        };
        let mut g = Self::make_box_glyph(&key, w, vec![c]);
        g.height = h;
        self.glyph_library.insert(key.clone(), g);
        self.open_or_activate_tab(StudioCanvasTab::glyph(key.clone()), state, theme);
        self.push_log(format!("StudioProject: Nieuw item '{key}' aangemaakt en geopend"));
        key
    }

    #[rustfmt::skip]
    pub fn export_active_to_svg_buffer(&mut self, state: &GrafiaCanvasState) -> String {
        let svg = if state.color_sublayers.is_empty() && !state.glyph.contours.is_empty() {
            let fb = [grafia::core::CanvasColorSublayer { id: 1, name: state.glyph.name.clone(), contours: state.glyph.contours.clone(), paint: grafia::core::ColorLayerPaint::Solid { rgba: [32, 36, 44, 255] }, opacity: 1.0, visible: true, locked: false }];
            grafia::core::export_w3c_icon_svg(&fb, &state.icon_studio.symbol_layer_tags, &state.contour_strokes)
        } else { state.export_kinetic_symbol_to_svg() };
        self.last_exported_svg = svg.clone();
        self.record_download_artifact(format!("{}.svg", state.glyph.name), "image/svg+xml", &svg);
        self.push_log(format!("StudioProject: '{}' geëxporteerd naar W3C SVG ({} bytes)", state.glyph.name, svg.len()));
        svg
    }

    #[rustfmt::skip]
    pub fn ensure_all_grid_thumbnails_cached(&mut self) -> (usize, usize) {
        let (mut builds, mut hits) = (0usize, 0usize);
        for (k, g) in &self.glyph_library {
            let h = glyph_geometry_fnv1a(g);
            if self.thumbnail_cache.get(k).is_some_and(|t| t.geometry_hash == h) { hits += 1; } else {
                self.thumbnail_cache.insert(k.clone(), build_cached_glyph_thumbnail(g, h));
                builds += 1;
            }
        }
        (builds, hits)
    }

    #[rustfmt::skip]
    pub fn render_multi_tab_canvas_bar(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) {
        let (target_key, target_word) = canonical_tab_key_for_state(state);
        if let Some(pos) = self.open_tabs.iter().position(|t| t.glyph_key == target_key && t.is_word_stream == target_word) { self.active_tab_index = pos; }
        let tm = self.active_mac_theme();
        ui.horizontal(|ui| {
            liquid_glass_capsule_frame(&tm).show(ui, |ui| {
                let mut g_state = [self.show_font_grid_view];
                if MacSegmentedControl::new(&["\u{f804} Overzicht"], 0).id_salt("studio_font_grid_toggle").theme(&tm).show_multi(ui, &mut g_state).is_some() {
                    self.sync_active_glyph_to_library(state);
                    self.show_font_grid_view = g_state[0];
                }
                ui.separator();
                let (mut clicked_tab, mut closed_tab) = (None, None);
                for (i, tab) in self.open_tabs.iter().enumerate() {
                    let is_act = !self.show_font_grid_view && i == self.active_tab_index;
                    if ui.selectable_label(is_act, &tab.title).on_hover_text("Wissel naar dit studio-tabblad").clicked() { clicked_tab = Some(i); }
                    if is_act && self.open_tabs.len() > 1 && ui.small_button("×").on_hover_text("Sluit actief tabblad").clicked() { closed_tab = Some(i); }
                }
                if let Some(i) = clicked_tab {
                    self.sync_active_glyph_to_library(state);
                    (self.active_tab_index, self.show_font_grid_view) = (i, false);
                    self.load_tab_onto_canvas(i, state, theme);
                }
                if let Some(i) = closed_tab {
                    self.sync_active_glyph_to_library(state);
                    self.open_tabs.remove(i);
                    self.active_tab_index = self.active_tab_index.min(self.open_tabs.len().saturating_sub(1));
                    self.load_tab_onto_canvas(self.active_tab_index, state, theme);
                }
                if ui.button(MacSymbol::Plus.as_str()).on_hover_text("Nieuwe Letter of Nieuw 800×800 Icoon toevoegen").clicked() {
                    let _ = self.create_new_glyph_or_icon(self.studio_mode == StudioWorkspaceMode::IconStudio, state, theme);
                }
                ui.menu_button("\u{f77e} Project I/O", |p_ui| self.render_project_io_controls(p_ui, state, theme, &tm)).response.on_hover_text("M5.1–M5.4: .grafia.json Project Opslaan/Openen, Volledige SVG-Pack Bundel & Auto-Save");
            });
        });
    }

    #[rustfmt::skip]
    pub fn render_font_and_icon_grid_overview(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) {
        let tm = self.active_mac_theme();
        liquid_glass_capsule_frame(&tm).show(ui, |ui| {
            self.render_font_grid_header_bar(ui, state, theme, &tm);
            ui.separator();
            let (act_key_str, act_word) = canonical_tab_key_for_state(state);
            let act_key = act_key_str.to_owned();
            let _ = self.ensure_all_grid_thumbnails_cached();
            let cols = ((ui.available_width() / GRID_COL_STEP_DP).floor() as usize).clamp(GRID_COLS_MIN, GRID_COLS_MAX);
            let (filter, mut open_key) = (self.font_grid_filter, None);
            ScrollArea::vertical().id_salt("studio_font_grid_scroll").show(ui, |s_ui| {
                Grid::new("studio_font_and_icon_tiles_grid").num_columns(cols).spacing([GRID_SPACING_DP, GRID_SPACING_DP]).show(s_ui, |g_ui| {
                    for (idx, (k, g)) in self.glyph_library.iter().filter(|(k, _)| filter.matches(k)).enumerate() {
                        let (is_act, is_icon) = (!act_word && (state.glyph.name == *k || act_key == *k), k.contains('.'));
                        let (rect, resp) = g_ui.allocate_exact_size(Vec2::new(GRID_CARD_W_DP, GRID_CARD_H_DP), Sense::click());
                        let fill = if is_act { Color32::from_rgba_unmultiplied(0, 122, 255, 28) } else if resp.hovered() { Color32::from_rgba_unmultiplied(0, 122, 255, 14) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 235) };
                        let border = if is_act { Stroke::new(1.6, Color32::from_rgb(0, 122, 255)) } else { Stroke::new(1.0, tm.separator()) };
                        g_ui.painter().rect(rect, CornerRadius::same(10), fill, border, StrokeKind::Inside);
                        if let Some(thumb) = self.thumbnail_cache.get(k) { paint_cached_vector_thumbnail(g_ui, rect, thumb, is_icon, is_act, &tm); }
                        let pts: usize = g.contours.iter().map(|c| c.nodes.len()).sum();
                        let (title, meta) = (if is_icon { format!("❖ {k}") } else { format!("/{k}") }, if is_icon { format!("{:.0}×{:.0} · {pts}pt", g.width, g.height) } else { format!("ADV {:.0} · {pts}pt", g.width) });
                        g_ui.painter().text(pos2(rect.min.x + 9.0, rect.max.y - 24.0), egui::Align2::LEFT_TOP, title, FontId::proportional(11.5), tm.label());
                        g_ui.painter().text(pos2(rect.min.x + 9.0, rect.max.y - 12.0), egui::Align2::LEFT_TOP, meta, FontId::proportional(9.5), tm.secondary_label());
                        if resp.on_hover_text("Klik om te openen op het Vector-Canvas").clicked() { open_key = Some(k.clone()); }
                        if idx % cols == cols - 1 { g_ui.end_row(); }
                    }
                });
            });
            if let Some(k) = open_key { self.open_or_activate_tab(StudioCanvasTab::glyph(k), state, theme); }
        });
    }

    #[rustfmt::skip]
    fn render_font_grid_header_bar(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme, tm: &MacTheme) {
        ui.horizontal_wrapped(|ui| {
            ui.label(section_header_text(&format!("STUDIO PROJECT OVERZICHT ({} ITEMS IN BIBLIOTHEEK)", self.glyph_library.len()), tm));
            let cur_f = match self.font_grid_filter { FontGridFilter::All => 0, FontGridFilter::Letters => 1, FontGridFilter::Digits => 2, FontGridFilter::Icons => 3 };
            MacSegmentedControl::new(&FontGridFilter::LABELS, cur_f).id_salt("font_grid_filter_seg").theme(tm).show(ui, |idx| {
                self.font_grid_filter = match idx { 1 => FontGridFilter::Letters, 2 => FontGridFilter::Digits, 3 => FontGridFilter::Icons, _ => FontGridFilter::All };
            });
            if ui.button("+ Nieuwe Letter").on_hover_text("Maak een nieuwe 1000 UPM letter-glyph aan").clicked() { let _ = self.create_new_glyph_or_icon(false, state, theme); }
            if ui.button("+ Nieuw 800×800 Icoon").on_hover_text("Maak een nieuw 800×800 Keyline vector-icoon aan").clicked() { let _ = self.create_new_glyph_or_icon(true, state, theme); }
            if ui.button("\u{f77e} Exporteer W3C SVG").on_hover_text("Exporteer het actieve item naar W3C SVG").clicked() { let _ = self.export_active_to_svg_buffer(state); }
        });
    }
}
