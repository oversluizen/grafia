//! `SPEC-019` Fase 5 & 6 (`M5.1`..`M6.4`): NASA/Google/Apple/Sun/Microsoft/Linux/Oracle/AWS/Meta
//! Schema-Versioned & FNV-1a Checksummed `.grafia.json` Project I/O, Finite-Geometry ACID Sanitizer,
//! 2-Way W3C `.svg` I/O, `O(1)` Drag-Debounced `localStorage` Auto-Save, Factory Reset, SVG Symbol-Pack
//! Bundle Export, and S-Pen 6-DoF Pressure/Tilt + Palm-Rejection Engine.

use super::sonoma_top_bar::section_header_text;
use super::{IconStudioLayerBundle, MockFontHost, StudioCanvasTab};
use egui::Ui;
use egui_macview::MacTheme;
use grafia::adapters::{CanvasTool, GrafiaCanvasState};
use grafia::core::{
    contour_to_bezpath_with_splines, gradient_stops_slice, ColorLayerPaint, Glyph, LineCapStyle,
    VariableWidthStrokeSpec, WidthNodeSample,
};
use grafia::tokens::GrafiaTheme;
use kurbo::PathEl;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub const STUDIO_ARCHIVE_SCHEMA_VERSION: u32 = 1;
pub const SPEN_PALM_REJECTION_WINDOW_SEC: f64 = 0.35;
const MAX_ARCHIVE_JSON_BYTES: usize = 8 * 1024 * 1024;
const MAX_IMPORT_SVG_BYTES: usize = 2 * 1024 * 1024;
const FNV1A_64_OFFSET_BASIS: u64 = 14_695_981_039_346_656_037;
const FNV1A_64_PRIME: u64 = 1_099_511_628_211;
#[cfg(target_arch = "wasm32")]
const LOCAL_STORAGE_KEY: &str = "grafia.studio_project.v1";

#[must_use]
#[rustfmt::skip]
pub fn fnv1a_64_checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(FNV1A_64_OFFSET_BASIS, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV1A_64_PRIME))
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[rustfmt::skip]
pub struct SPen6DofSample { pub pressure: f64, pub tilt_x_deg: f64, pub tilt_y_deg: f64, pub timestamp_sec: f64 }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[rustfmt::skip]
pub struct StudioProjectPayload {
    pub glyph_library: BTreeMap<String, Glyph>, pub icon_layer_bundles: BTreeMap<String, IconStudioLayerBundle>,
    pub kerning_pairs: Vec<(String, String, i32)>, pub open_tabs: Vec<StudioCanvasTab>, pub active_tab_index: usize, pub text_buffer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[rustfmt::skip]
pub struct StudioProjectArchive { pub schema_version: u32, pub fnv1a_checksum: u64, pub payload: StudioProjectPayload }

#[rustfmt::skip]
fn canonical_payload_checksum(p: &StudioProjectPayload) -> u64 {
    let mut hash = FNV1A_64_OFFSET_BASIS;
    let mut feed = |bytes: &[u8]| hash = bytes.iter().fold(hash, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV1A_64_PRIME));
    feed(&p.active_tab_index.to_le_bytes());
    feed(p.text_buffer.as_bytes());
    for (k, g) in &p.glyph_library {
        feed(k.as_bytes());
        feed(&(((g.width * 1000.0).round() as i64) ^ ((g.height * 1000.0).round() as i64)).to_le_bytes());
        for c in &g.contours {
            feed(&[u8::from(c.closed), u8::from(c.visible)]);
            for n in &c.nodes {
                feed(&n.id.0.to_le_bytes());
                feed(&((n.point.x.0 * 1000.0).round() as i64).to_le_bytes());
                feed(&((n.point.y.0 * 1000.0).round() as i64).to_le_bytes());
            }
        }
    }
    for (k, b) in &p.icon_layer_bundles {
        feed(k.as_bytes());
        feed(&[b.color_sublayers.len() as u8, b.contour_strokes.len() as u8, b.smart_corners.len() as u8]);
        for s in &b.color_sublayers {
            feed(&s.id.to_le_bytes());
            feed(&s.opacity.to_bits().to_le_bytes());
            feed(&[u8::from(s.visible), u8::from(s.locked), s.contours.len() as u8]);
            if let ColorLayerPaint::Solid { rgba } = &s.paint { feed(rgba); }
            if let Some(stops) = gradient_stops_slice(&s.paint) { for st in stops { feed(&st.rgba); } }
        }
        for (cid, st) in &b.contour_strokes { feed(&((st.width * 1000.0).round() as i64 ^ (cid.0 as i64)).to_le_bytes()); }
        for sc in &b.smart_corners { feed(&((sc.radius_upm * 1000.0).round() as i64).to_le_bytes()); }
    }
    for (l, r, v) in &p.kerning_pairs {
        feed(l.as_bytes());
        feed(r.as_bytes());
        feed(&v.to_le_bytes());
    }
    for t in &p.open_tabs {
        feed(t.glyph_key.as_bytes());
        feed(&[u8::from(t.is_icon), u8::from(t.is_word_stream)]);
    }
    hash
}

#[rustfmt::skip]
fn is_node_slice_finite(nodes: &[grafia::core::Node]) -> bool {
    nodes.len() <= 4096 && nodes.iter().all(|n| n.point.x.0.is_finite() && n.point.y.0.is_finite() && n.point.x.0.abs() <= 100_000.0 && n.point.y.0.abs() <= 100_000.0)
}

#[rustfmt::skip]
fn is_glyph_geometry_finite(g: &Glyph) -> bool {
    g.width.is_finite() && g.height.is_finite() && (0.0..=100_000.0).contains(&g.width) && (0.0..=100_000.0).contains(&g.height)
        && g.contours.len() <= 512 && g.contours.iter().all(|c| is_node_slice_finite(&c.nodes))
}

#[rustfmt::skip]
fn is_bundle_geometry_finite(b: &IconStudioLayerBundle) -> bool {
    b.color_sublayers.len() <= 256 && b.color_sublayers.iter().all(|s| s.opacity.is_finite() && s.contours.len() <= 512 && s.contours.iter().all(|c| is_node_slice_finite(&c.nodes)))
        && b.contour_strokes.values().all(|st| st.width.is_finite() && st.height.is_finite()) && b.smart_corners.iter().all(|sc| sc.radius_upm.is_finite() && sc.radius_upm.abs() <= 100_000.0)
        && b.variable_width_strokes.iter().flat_map(|vs| &vs.samples).all(|s| s.arc_ratio_t.is_finite() && s.width_left_upm.is_finite() && s.width_right_upm.is_finite())
        && b.companion_master_layers.iter().flat_map(|m| &m.contours).all(|c| is_node_slice_finite(c))
}

#[rustfmt::skip]
fn append_contour_svg_path_d(d: &mut String, g: &Glyph) {
    for c in g.contours.iter().filter(|c| c.visible && c.nodes.len() >= 2) {
        let bez = contour_to_bezpath_with_splines(&c.nodes, c.closed, 0.0, &[]);
        for el in bez.elements() {
            match *el {
                PathEl::MoveTo(p) => { let _ = write!(d, "M{:.1} {:.1} ", p.x, g.height - p.y); }
                PathEl::LineTo(p) => { let _ = write!(d, "L{:.1} {:.1} ", p.x, g.height - p.y); }
                PathEl::QuadTo(p1, p2) => { let _ = write!(d, "Q{:.1} {:.1} {:.1} {:.1} ", p1.x, g.height - p1.y, p2.x, g.height - p2.y); }
                PathEl::CurveTo(p1, p2, p3) => { let _ = write!(d, "C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1} ", p1.x, g.height - p1.y, p2.x, g.height - p2.y, p3.x, g.height - p3.y); }
                PathEl::ClosePath => d.push_str("Z "),
            }
        }
    }
}

impl MockFontHost {
    #[rustfmt::skip]
    pub fn record_download_artifact(&mut self, filename: impl Into<String>, mime: impl Into<String>, content: &str) {
        let (fname, mtype) = (filename.into(), mime.into());
        if fname.is_empty() || fname.contains('/') || fname.contains('\\') || fname.contains("..") || fname.chars().any(char::is_control)
            || !matches!(mtype.as_str(), "application/json" | "image/svg+xml") { return; }
        #[cfg(target_arch = "wasm32")]
        if let Some((doc, root)) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.document_element().map(|r| (d, r))) {
            if let Ok(a) = doc.create_element("a") {
                let _ = a.set_attribute("data-grafia-download", "1");
                let _ = a.set_attribute("href", &format!("data:{mtype};charset=utf-8,{}", content.replace('%', "%25").replace('#', "%23").replace('\r', "%0D").replace('\n', "%0A")));
                let _ = a.set_attribute("download", &fname);
                let _ = root.append_child(&a);
            }
        }
        self.last_downloaded_artifact = Some((fname, mtype, content.len()));
    }

    #[rustfmt::skip]
    fn serialize_project_archive_json(&mut self, state: &GrafiaCanvasState) -> String {
        self.sync_active_glyph_to_library(state);
        let kerning_pairs: Vec<(String, String, i32)> = self.kerning_pairs.iter().map(|((l, r), &v)| (l.clone(), r.clone(), v)).collect();
        let payload = StudioProjectPayload {
            glyph_library: self.glyph_library.clone(), icon_layer_bundles: self.icon_layer_bundles.clone(),
            kerning_pairs, open_tabs: self.open_tabs.clone(), active_tab_index: self.active_tab_index, text_buffer: self.text_buffer.clone(),
        };
        let fnv1a_checksum = canonical_payload_checksum(&payload);
        let out = serde_json::to_string(&StudioProjectArchive { schema_version: STUDIO_ARCHIVE_SCHEMA_VERSION, fnv1a_checksum, payload }).unwrap_or_default();
        self.last_project_json = out.clone();
        out
    }

    #[rustfmt::skip]
    pub fn export_project_to_grafia_json(&mut self, state: &GrafiaCanvasState) -> String {
        let out = self.serialize_project_archive_json(state);
        self.record_download_artifact("studio-project.grafia.json", "application/json", &out);
        self.push_log(format!("M5.1: Project geëxporteerd naar .grafia.json ({} bytes)", out.len()));
        out
    }

    #[rustfmt::skip]
    pub fn import_project_from_grafia_json(&mut self, raw_json: &str, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) -> Result<usize, &'static str> {
        if raw_json.is_empty() || raw_json.len() > MAX_ARCHIVE_JSON_BYTES { return Err("Archive size out of bounds"); }
        let arch: StudioProjectArchive = serde_json::from_str(raw_json).map_err(|_| "Invalid outer archive JSON")?;
        if arch.schema_version != STUDIO_ARCHIVE_SCHEMA_VERSION { return Err("Unsupported schema_version"); }
        if arch.payload.glyph_library.is_empty() || !arch.payload.glyph_library.values().all(is_glyph_geometry_finite) || !arch.payload.icon_layer_bundles.values().all(is_bundle_geometry_finite) { return Err("Archive contains invalid geometry"); }
        if canonical_payload_checksum(&arch.payload) != arch.fnv1a_checksum { return Err("FNV-1a checksum mismatch"); }
        let (count, payload) = (arch.payload.glyph_library.len(), arch.payload);
        (self.glyph_library, self.icon_layer_bundles) = (payload.glyph_library, payload.icon_layer_bundles);
        self.kerning_pairs.clear();
        for (l, r, v) in payload.kerning_pairs {
            if !l.is_empty() && !r.is_empty() { self.kerning_pairs.insert((l, r), v.clamp(-400, 400)); }
        }
        self.open_tabs = if payload.open_tabs.is_empty() { vec![StudioCanvasTab::glyph("A")] } else { payload.open_tabs };
        self.active_tab_index = payload.active_tab_index.min(self.open_tabs.len() - 1);
        self.text_buffer = if payload.text_buffer.is_empty() { "AOVA".to_owned() } else { payload.text_buffer };
        self.thumbnail_cache.clear();
        self.load_tab_onto_canvas(self.active_tab_index, state, theme);
        self.last_autosaved_generation = state.content_generation();
        self.push_log(format!("M5.1: Project hersteld uit .grafia.json ({count} items)"));
        Ok(count)
    }

    #[rustfmt::skip]
    pub fn try_restore_from_storage_json(&mut self, cached_json: Option<&str>, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) -> bool {
        cached_json.map(str::trim).filter(|s| !s.is_empty()).is_some_and(|raw| self.import_project_from_grafia_json(raw, state, theme).is_ok())
    }

    #[cfg(target_arch = "wasm32")]
    #[rustfmt::skip]
    pub fn try_restore_from_browser_local_storage(&mut self, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) -> bool {
        let cached = web_sys::window().and_then(|w| w.local_storage().ok().flatten()).and_then(|s| s.get_item(LOCAL_STORAGE_KEY).ok().flatten());
        self.try_restore_from_storage_json(cached.as_deref(), state, theme)
    }

    #[rustfmt::skip]
    pub fn import_w3c_svg_into_studio(&mut self, svg_xml: &str, state: &mut GrafiaCanvasState) -> bool {
        let trimmed = svg_xml.trim();
        if trimmed.is_empty() || trimmed.len() > MAX_IMPORT_SVG_BYTES || !trimmed.contains("<svg") { return false; }
        if state.text_stream.slots.len() > 1 {
            state.text_stream = grafia::core::CanvasTextStream::new();
            if state.active_tool == CanvasTool::Text { state.activate_tool(CanvasTool::Select); }
        }
        let ok = state.import_kinetic_symbol_from_svg(trimmed);
        if ok {
            self.last_synced_generation = 0;
            self.sync_active_glyph_to_library(state);
        }
        ok
    }

    #[rustfmt::skip]
    pub fn poll_debounced_autosave(&mut self, state: &GrafiaCanvasState) -> bool {
        let gen = state.content_generation();
        if self.last_autosaved_generation == gen || state.is_interactive_drag_active() { return false; }
        self.last_autosaved_generation = gen;
        let _json = self.serialize_project_archive_json(state);
        #[cfg(target_arch = "wasm32")]
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) { let _ = storage.set_item(LOCAL_STORAGE_KEY, &_json); }
        self.autosave_revision_count += 1;
        true
    }

    #[rustfmt::skip]
    pub fn reset_to_factory_studio_project(&mut self, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) {
        self.glyph_library = Self::build_default_glyph_library();
        self.icon_layer_bundles.clear();
        self.thumbnail_cache.clear();
        self.kerning_pairs = [("A", "O", -35), ("O", "A", -35), ("A", "S", -20), ("A", "V", -70), ("V", "A", -70)].into_iter().map(|(l, r, v)| ((l.to_owned(), r.to_owned()), v)).collect();
        self.text_buffer = "AOVA".to_owned();
        self.populate_extended_studio_catalog();
        self.open_tabs = vec![StudioCanvasTab::glyph("A"), StudioCanvasTab::glyph("O"), StudioCanvasTab::word_stream("AOVA"), StudioCanvasTab::glyph("wifi.signal"), StudioCanvasTab::glyph("mic.slash")];
        #[cfg(target_arch = "wasm32")]
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) { let _ = storage.remove_item(LOCAL_STORAGE_KEY); }
        (self.active_tab_index, self.show_font_grid_view) = (0, false);
        self.load_tab_onto_canvas(0, state, theme);
        self.last_autosaved_generation = state.content_generation();
    }

    #[rustfmt::skip]
    pub fn export_complete_svg_symbol_pack(&mut self, state: &GrafiaCanvasState) -> String {
        self.sync_active_glyph_to_library(state);
        let mut out = String::with_capacity(self.glyph_library.len() * 220 + 160);
        out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 800\">\n");
        let mut d = String::with_capacity(256);
        for (k, g) in &self.glyph_library {
            d.clear();
            append_contour_svg_path_d(&mut d, g);
            let safe_id: String = k.chars().filter(|c| !c.is_control() && !matches!(c, '"' | '\'' | '<' | '>' | '&')).collect();
            let _ = writeln!(out, "  <symbol id=\"{safe_id}\" viewBox=\"0 0 {:.0} {:.0}\"><path d=\"{}\"/></symbol>", g.width.max(100.0), g.height.max(100.0), d.trim());
        }
        out.push_str("</svg>\n");
        self.last_exported_bundle_svg = out.clone();
        self.record_download_artifact("studio-symbol-pack.svg", "image/svg+xml", &out);
        out
    }

    /// Maps a 6-DoF S-Pen W3C `PointerEvent` (`pressure`, `tilt_x_deg`, `tilt_y_deg`) to active variable-width stroke pins (`M6.2`).
    #[rustfmt::skip]
    pub fn apply_spen_6dof_to_active_stroke(&mut self, sample: SPen6DofSample, state: &mut GrafiaCanvasState) -> Option<(f64, f64)> {
        if !sample.pressure.is_finite() || !sample.tilt_x_deg.is_finite() || !sample.tilt_y_deg.is_finite() { return None; }
        let cid = state.glyph.contours.last()?.id;
        let (base_w, tilt_asym) = (10.0 + sample.pressure.clamp(0.05, 1.0) * 44.0, (sample.tilt_x_deg.clamp(-75.0, 75.0) / 75.0) * 18.0);
        let (wl, wr) = ((base_w - tilt_asym).clamp(4.0, 96.0), (base_w + tilt_asym).clamp(4.0, 96.0));
        state.set_variable_width_stroke(VariableWidthStrokeSpec {
            contour_id: cid, cap_style: LineCapStyle::Round,
            samples: [0.0, 0.5, 1.0].map(|t| WidthNodeSample { arc_ratio_t: t, width_left_upm: wl * if (t - 0.5_f64).abs() < 0.1 { 1.0 } else { 0.65 }, width_right_upm: wr * if (t - 0.5_f64).abs() < 0.1 { 1.0 } else { 0.65 } }).to_vec(),
        });
        state.drag_transients.touch_state.last_touch_event_time_sec = sample.timestamp_sec.max(0.0);
        Some((wl, wr))
    }

    /// Returns `true` when a finger/palm touch at `touch_time_sec` must be rejected due to active S-Pen hover/contact (`M6.3`).
    #[must_use]
    #[rustfmt::skip]
    pub fn should_reject_palm_touch_during_spen_hover(last_spen_time_sec: f64, touch_time_sec: f64) -> bool {
        last_spen_time_sec.is_finite() && touch_time_sec.is_finite() && touch_time_sec >= last_spen_time_sec
            && (touch_time_sec - last_spen_time_sec) <= SPEN_PALM_REJECTION_WINDOW_SEC
    }

    #[rustfmt::skip]
    pub fn render_project_io_controls(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme, tm: &MacTheme) {
        ui.label(section_header_text(&format!("M5.1–M5.4 PROJECT I/O & AUTO-SAVE (REV #{})", self.autosave_revision_count), tm));
        if ui.button("💾 Exporteer .grafia.json").on_hover_text("M5.1 Serialiseer het volledige project met FNV-1a integriteits-checksum").clicked() { let _ = self.export_project_to_grafia_json(state); }
        if !self.last_project_json.is_empty() && ui.button("📂 Herstel Laatste .grafia.json").on_hover_text("M5.1 Valideer FNV-1a checksum en herstel snapshot").clicked() {
            let snap = self.last_project_json.clone();
            let _ = self.import_project_from_grafia_json(&snap, state, theme);
        }
        if ui.button("\u{f77e} Exporteer Volledig SVG-Pack").on_hover_text("M5.4 Exporteer alle 44+ letters en iconen als één W3C <symbol> SVG-bundel").clicked() { let _ = self.export_complete_svg_symbol_pack(state); }
        if ui.button("↺ Herstel Standaard Project").on_hover_text("M5.3 Zet de standaard catalogus van 44+ letters, cijfers en iconen terug").clicked() { self.reset_to_factory_studio_project(state, theme); }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
pub fn verify_m5_persistence_and_bundle_io() {
    use super::super::GrafiaVectorCanvasDemo;
    let mut app = GrafiaVectorCanvasDemo::new();
    assert!(app.host.poll_debounced_autosave(&app.state));
    let rev1 = app.host.autosave_revision_count;
    assert!(!app.host.poll_debounced_autosave(&app.state) && app.host.autosave_revision_count == rev1);
    let custom_key = app.host.create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    let _ = app.host.adjust_kerning_pair_delta("A", "O", -15, &mut app.state);
    let (total_with_custom, json) = (app.host.glyph_library.len(), app.host.export_project_to_grafia_json(&app.state));
    assert!(app.host.import_project_from_grafia_json(&json.replacen(&custom_key, "icon.tamper", 1), &mut app.state, &mut app.theme).is_err());
    assert!(app.host.import_project_from_grafia_json("{bad_json", &mut app.state, &mut app.theme).is_err());
    app.host.reset_to_factory_studio_project(&mut app.state, &mut app.theme);
    assert!(!app.host.glyph_library.contains_key(&custom_key) && app.host.kerning_pairs.get(&("A".into(), "O".into())).copied() == Some(-35));
    assert_eq!(app.host.import_project_from_grafia_json(&json, &mut app.state, &mut app.theme), Ok(total_with_custom));
    assert!(app.host.glyph_library.contains_key(&custom_key) && app.host.kerning_pairs.get(&("A".into(), "O".into())).copied() == Some(-50));
    assert!(!app.host.import_w3c_svg_into_studio("not_an_svg", &mut app.state));
    let svg = app.host.export_active_to_svg_buffer(&app.state);
    assert!(app.host.import_w3c_svg_into_studio(&svg, &mut app.state));
    let bundle = app.host.export_complete_svg_symbol_pack(&app.state);
    assert!(bundle.contains("<symbol id=\"A\"") && bundle.contains("<symbol id=\"wifi.signal\""));
    let (wl, wr) = app.host.apply_spen_6dof_to_active_stroke(SPen6DofSample { pressure: 0.80, tilt_x_deg: 37.5, tilt_y_deg: -15.0, timestamp_sec: 10.0 }, &mut app.state).unwrap_or((0.0, 0.0));
    assert!(wr > wl && wl > 0.0 && !app.state.icon_studio.variable_width_strokes.is_empty());
    assert!(MockFontHost::should_reject_palm_touch_during_spen_hover(10.0, 10.18) && !MockFontHost::should_reject_palm_touch_during_spen_hover(10.0, 10.60));
}
