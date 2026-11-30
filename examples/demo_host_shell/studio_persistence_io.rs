//! `SPEC-019` Fase 5 (`M5.1`..`M5.4`): NASA/Google/Apple/Sun/Microsoft/Linux/Oracle/AWS/Meta
//! Schema-Versioned & FNV-1a Checksummed `.grafia.json` Project I/O, 2-Way W3C `.svg` Import/Export,
//! `O(1)` Generation-Guarded Drag-Debounced Auto-Save, Factory Reset & SVG Symbol-Pack Bundle Export.

use super::sonoma_top_bar::section_header_text;
use super::{IconStudioLayerBundle, MockFontHost, StudioCanvasTab};
use egui::Ui;
use egui_macview::MacTheme;
use grafia::adapters::GrafiaCanvasState;
use grafia::core::{contour_to_bezpath_with_splines, Glyph};
use grafia::tokens::GrafiaTheme;
use kurbo::PathEl;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub const STUDIO_ARCHIVE_SCHEMA_VERSION: u32 = 1;
const MAX_ARCHIVE_JSON_BYTES: usize = 8 * 1024 * 1024;
const MAX_IMPORT_SVG_BYTES: usize = 2 * 1024 * 1024;
const FNV1A_64_OFFSET_BASIS: u64 = 14_695_981_039_346_656_037;
const FNV1A_64_PRIME: u64 = 1_099_511_628_211;

#[must_use]
pub fn fnv1a_64_checksum(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A_64_OFFSET_BASIS;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(FNV1A_64_PRIME);
    }
    hash
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioProjectPayload {
    pub glyph_library: BTreeMap<String, Glyph>,
    pub icon_layer_bundles: BTreeMap<String, IconStudioLayerBundle>,
    pub kerning_pairs: Vec<(String, String, i32)>,
    pub open_tabs: Vec<StudioCanvasTab>,
    pub active_tab_index: usize,
    pub text_buffer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioProjectArchive {
    pub schema_version: u32,
    pub fnv1a_checksum: u64,
    pub payload_json: String,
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
    /// Serializes the entire `StudioProject` into a schema-versioned, FNV-1a checksummed `.grafia.json` archive (`M5.1`).
    #[rustfmt::skip]
    pub fn export_project_to_grafia_json(&mut self, state: &GrafiaCanvasState) -> String {
        self.sync_active_glyph_to_library(state);
        let kerning_pairs: Vec<(String, String, i32)> = self.kerning_pairs.iter().map(|((l, r), &v)| (l.clone(), r.clone(), v)).collect();
        let payload = StudioProjectPayload {
            glyph_library: self.glyph_library.clone(),
            icon_layer_bundles: self.icon_layer_bundles.clone(),
            kerning_pairs,
            open_tabs: self.open_tabs.clone(),
            active_tab_index: self.active_tab_index,
            text_buffer: self.text_buffer.clone(),
        };
        let payload_json = serde_json::to_string(&payload).unwrap_or_default();
        let fnv1a_checksum = fnv1a_64_checksum(payload_json.as_bytes());
        let archive = StudioProjectArchive {
            schema_version: STUDIO_ARCHIVE_SCHEMA_VERSION,
            fnv1a_checksum,
            payload_json,
        };
        let out = serde_json::to_string(&archive).unwrap_or_default();
        self.last_project_json = out.clone();
        self.push_log(format!("M5.1: Project geëxporteerd naar .grafia.json ({} bytes, crc={fnv1a_checksum:016x})", out.len()));
        out
    }

    /// Atomically validates and restores a `.grafia.json` archive (`M5.1`). On any corruption or mismatch, existing state is 100% untouched.
    #[rustfmt::skip]
    pub fn import_project_from_grafia_json(&mut self, raw_json: &str, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) -> Result<usize, &'static str> {
        if raw_json.is_empty() || raw_json.len() > MAX_ARCHIVE_JSON_BYTES {
            return Err("Archive size out of bounds");
        }
        let arch: StudioProjectArchive = serde_json::from_str(raw_json).map_err(|_| "Invalid outer archive JSON")?;
        if arch.schema_version != STUDIO_ARCHIVE_SCHEMA_VERSION {
            return Err("Unsupported schema_version");
        }
        if fnv1a_64_checksum(arch.payload_json.as_bytes()) != arch.fnv1a_checksum {
            return Err("FNV-1a checksum mismatch (corrupted payload)");
        }
        let payload: StudioProjectPayload = serde_json::from_str(&arch.payload_json).map_err(|_| "Invalid inner payload JSON")?;
        if payload.glyph_library.is_empty() {
            return Err("Archive glyph_library cannot be empty");
        }
        let count = payload.glyph_library.len();
        self.glyph_library = payload.glyph_library;
        self.icon_layer_bundles = payload.icon_layer_bundles;
        self.kerning_pairs.clear();
        for (l, r, v) in payload.kerning_pairs {
            if !l.is_empty() && !r.is_empty() {
                self.kerning_pairs.insert((l, r), v.clamp(-400, 400));
            }
        }
        self.open_tabs = if payload.open_tabs.is_empty() {
            vec![StudioCanvasTab::glyph("A")]
        } else {
            payload.open_tabs
        };
        self.active_tab_index = payload.active_tab_index.min(self.open_tabs.len() - 1);
        self.text_buffer = if payload.text_buffer.is_empty() { "AOVA".to_owned() } else { payload.text_buffer };
        self.load_tab_onto_canvas(self.active_tab_index, state, theme);
        self.last_autosaved_generation = state.content_generation();
        self.push_log(format!("M5.1: Project hersteld uit .grafia.json ({count} items)"));
        Ok(count)
    }

    /// Validated 2-way W3C `.svg` import into the active studio item (`M5.2`).
    #[rustfmt::skip]
    pub fn import_w3c_svg_into_studio(&mut self, svg_xml: &str, state: &mut GrafiaCanvasState) -> bool {
        let trimmed = svg_xml.trim();
        if trimmed.is_empty() || trimmed.len() > MAX_IMPORT_SVG_BYTES || !trimmed.contains("<svg") {
            return false;
        }
        let ok = state.import_kinetic_symbol_from_svg(trimmed);
        if ok {
            self.last_synced_generation = 0;
            self.sync_active_glyph_to_library(state);
            self.push_log(format!("M5.2: W3C SVG geïmporteerd in '{}' ({} lagen)", state.glyph.name, state.color_sublayers.len()));
        }
        ok
    }

    /// `O(1)` generation-guarded & drag-debounced auto-save (`M5.3`): zero allocations on idle frames or active pointer drags!
    #[rustfmt::skip]
    pub fn poll_debounced_autosave(&mut self, state: &GrafiaCanvasState) -> bool {
        let gen = state.content_generation();
        if self.last_autosaved_generation == gen || state.is_interactive_drag_active() {
            return false;
        }
        self.last_autosaved_generation = gen;
        let _ = self.export_project_to_grafia_json(state);
        self.autosave_revision_count += 1;
        true
    }

    /// Resets the studio catalog, kerning table, and open tabs to the clean factory project (`M5.3`).
    #[rustfmt::skip]
    pub fn reset_to_factory_studio_project(&mut self, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme) {
        self.glyph_library = Self::build_default_glyph_library();
        self.icon_layer_bundles.clear();
        self.populate_extended_studio_catalog();
        self.open_tabs = vec![
            StudioCanvasTab::glyph("A"), StudioCanvasTab::glyph("O"),
            StudioCanvasTab::word_stream("AOVA"), StudioCanvasTab::glyph("wifi.signal"),
            StudioCanvasTab::glyph("mic.slash"),
        ];
        (self.active_tab_index, self.show_font_grid_view) = (0, false);
        self.load_tab_onto_canvas(0, state, theme);
        self.last_autosaved_generation = state.content_generation();
        self.push_log("M5.3: Standaard Studio Project hersteld (44+ items)");
    }

    /// Exports the entire project catalog (`44+` glyphs & icons) as a self-contained W3C `<svg>` `<symbol>` sprite bundle (`M5.4`).
    #[rustfmt::skip]
    pub fn export_complete_svg_symbol_pack(&mut self, state: &GrafiaCanvasState) -> String {
        self.sync_active_glyph_to_library(state);
        let mut out = String::with_capacity(self.glyph_library.len() * 220 + 160);
        out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 800 800\">\n");
        let mut d = String::with_capacity(256);
        for (k, g) in &self.glyph_library {
            d.clear();
            append_contour_svg_path_d(&mut d, g);
            let w = g.width.max(100.0);
            let h = g.height.max(100.0);
            let _ = writeln!(out, "  <symbol id=\"{k}\" viewBox=\"0 0 {w:.0} {h:.0}\"><path d=\"{}\"/></symbol>", d.trim());
        }
        out.push_str("</svg>\n");
        self.last_exported_bundle_svg = out.clone();
        self.push_log(format!("M5.4: Volledige SVG-Symbol-Bundle geëxporteerd ({} symbolen, {} bytes)", self.glyph_library.len(), out.len()));
        out
    }

    #[rustfmt::skip]
    pub fn render_project_io_controls(&mut self, ui: &mut Ui, state: &mut GrafiaCanvasState, theme: &mut GrafiaTheme, tm: &MacTheme) {
        ui.label(section_header_text(&format!("M5.1–M5.4 PROJECT I/O & AUTO-SAVE (REV #{})", self.autosave_revision_count), tm));
        if ui.button("💾 Exporteer .grafia.json").on_hover_text("M5.1 Serialiseer het volledige project met FNV-1a integriteits-checksum").clicked() {
            let _ = self.export_project_to_grafia_json(state);
        }
        if !self.last_project_json.is_empty() && ui.button("📂 Herstel Laatste .grafia.json").on_hover_text("M5.1 Valideer FNV-1a checksum en herstel snapshot").clicked() {
            let snap = self.last_project_json.clone();
            let _ = self.import_project_from_grafia_json(&snap, state, theme);
        }
        if ui.button("\u{f77e} Exporteer Volledig SVG-Pack").on_hover_text("M5.4 Exporteer alle 44+ letters en iconen als één W3C <symbol> SVG-bundel").clicked() {
            let _ = self.export_complete_svg_symbol_pack(state);
        }
        if ui.button("↺ Herstel Standaard Project").on_hover_text("M5.3 Zet de standaard catalogus van 44+ letters, cijfers en iconen terug").clicked() {
            self.reset_to_factory_studio_project(state, theme);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[rustfmt::skip]
pub fn verify_m5_persistence_and_bundle_io() {
    use super::super::GrafiaVectorCanvasDemo;

    let mut app = GrafiaVectorCanvasDemo::new();
    // 1. M5.3: O(1) Generation-Guarded Auto-Save (runs once on change, 0 work when idle)
    assert!(app.host.poll_debounced_autosave(&app.state));
    let rev1 = app.host.autosave_revision_count;
    assert!(!app.host.poll_debounced_autosave(&app.state));
    assert_eq!(app.host.autosave_revision_count, rev1);

    // 2. M5.1: .grafia.json Roundtrip + Adversarial Corruption Rejection (FNV-1a & Schema Guard)
    let custom_key = app.host.create_new_glyph_or_icon(true, &mut app.state, &mut app.theme);
    let total_with_custom = app.host.glyph_library.len();
    let json = app.host.export_project_to_grafia_json(&app.state);
    assert!(json.contains("\"schema_version\":1"));
    // Corrupt 1 byte inside payload_json and verify ACID rejection:
    let corrupted = json.replacen(&custom_key, "icon.tamper", 1);
    assert!(app.host.import_project_from_grafia_json(&corrupted, &mut app.state, &mut app.theme).is_err());
    assert!(app.host.import_project_from_grafia_json("{bad_json", &mut app.state, &mut app.theme).is_err());
    // Reset to factory (removes custom_key), then restore valid .grafia.json:
    app.host.reset_to_factory_studio_project(&mut app.state, &mut app.theme);
    assert!(!app.host.glyph_library.contains_key(&custom_key));
    let restored_count = app.host.import_project_from_grafia_json(&json, &mut app.state, &mut app.theme);
    assert_eq!(restored_count, Ok(total_with_custom));
    assert!(app.host.glyph_library.contains_key(&custom_key));

    // 3. M5.2: Validated W3C .svg Roundtrip & Malformed SVG Rejection
    assert!(!app.host.import_w3c_svg_into_studio("not_an_svg", &mut app.state));
    let svg = app.host.export_active_to_svg_buffer(&app.state);
    assert!(app.host.import_w3c_svg_into_studio(&svg, &mut app.state));

    // 4. M5.4: Complete W3C <symbol> SVG-Pack Bundle Export
    let bundle = app.host.export_complete_svg_symbol_pack(&app.state);
    assert!(bundle.contains("<symbol id=\"A\"") && bundle.contains("<symbol id=\"wifi.signal\""));
}
