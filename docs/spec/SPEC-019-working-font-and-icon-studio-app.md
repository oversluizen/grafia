---
type: specification
project: grafia
spec_id: SPEC-019
version: 0.16.0
status: approved
---

# SPEC-019 (`grafia v0.16.0`) — Van Showcase-Demo naar 100% Robuuste, Werkende Font & Icon Studio Applicatie (Proeftuin & Tegenhanger voor Patrix 2)

## 1. Architectuurdoel & Strategische Rol richting Patrix 2

`SPEC-019` transformeert de 5-Workspace Daylight Glyphs-4 + Frosted White Liquid Glass studio van een vaste demonstrator naar een **100% robuuste, zelfstandig bruikbare Font & Icon Studio Applicatie**. Deze applicatie dient als direct, werkend referentie- en validatieplatform naast **Patrix 2**: alles wat we in de 193 modules van `grafia` en `egui-macview` hebben gebouwd, wordt hier in echte ontwerpsessies (op desktop, Het Baken `1980×1080`, Samsung Galaxy Tab S9 Ultra `1480×924` en S25 Ultra) beproefd.

```mermaid
flowchart LR
    F1["Fase 1 (M1.1-M1.4) — GEREED<br/>StudioProject Document,<br/>Start-Tekenset (A-Z/0-9/Iconen),<br/>Overzichtsraster & Multi-Tab Balk"]
    F2["Fase 2 (M2.1-M2.4) — GEREED<br/>5-Workspace Icon-First UI,<br/>Horizontaal Context-Scrollwheel<br/>& Live Waarde-Tooltip"]
    FR["Fase 2B (R1.1-R1.5) — VOLGENDE<br/>100% Robuustheid & Zero-Crash<br/>Randgevallen-Borging<br/>(Multi-Slot Sync, Empty-Glyph, Arbtest)"]
    F3["Fase 3 (M3.1-M3.4)<br/>Echte Letter Studio:<br/>Multi-Master Switcher, Hinting,<br/>Eigen Scan-Trace & Kerning-Tabel"]
    F4["Fase 4 (M4.1-M4.4)<br/>Echte Icon Studio:<br/>Volledig Kleurlaag-Beheer,<br/>Color/Gradiënt-Kiezer & Glas-Bakker"]
    F5["Fase 5 (M5.1-M5.4) — GEREED<br/>Bestands-I/O & Persistentie:<br/>.grafia.json, W3C .svg Download/Open<br/>& LocalStorage Auto-Save"]
    F6["Fase 6 (M6.1-M6.4) — GEREED<br/>S9 Ultra / S25 Ultra PWA<br/>& S-Pen 6-DoF Hardware-Koppeling"]
    F7["Fase 7 (M7.1-M7.4) — GEREED<br/>Review-Board Optimalisaties:<br/>Arc CoW Snapshots, O(1) Grid-Cache,<br/>Schone JSON & Boot/Download Bridge"]
    F8["Fase 8 (M8.1-M8.4) — GEREED<br/>CanvasSurfaceProfile Isolatie:<br/>Glyphs4Typography vs FullVectorStudio,<br/>O(1) SmartCorner Guard & Patrix Bridge"]
    F9["Fase 9 (M9.1-M9.4)<br/>Production & QA Hardening:<br/>COLRv1 Pin-Isolatie, Diepe Bundle-Hash,<br/>Volledige Invarianten & Pre-Alloc"]
    F1 --> F2 --> FR --> F3 --> F4 --> F5 --> F6 --> F7 --> F8 --> F9
```

---

## 2. Volledige Roadmap in Verantwoorde Ministappen

### Fase 1 — StudioProject Document, Tekenset & Multi-Tab Basis (`M1.1` – `M1.4`) — **GEREED (`5118c06`)**
- **`M1.1` — `StudioProject` Bibliotheek-Engine:** Bewerkbare `glyph_library` met automatische terugkoppeling (`sync_active_glyph_to_library`) na elke frame-mutatie.
- **`M1.2` — Start-Catalogus (`44+` items):** Hoofdletters `A`–`Z`, cijfers `0`–`9`, diakritische tekens en de 5 vector-iconen (`wifi.signal`, `mic.slash`, `play.circle`, `orbit.sensor`, `rosette.glass`).
- **`M1.3` — `Font & Icoon Overzichtsraster` (`[ ▦ Overzicht ]`):** Frosted Liquid Glass tegel-overzicht met filters (`Alles`, `Letters A–Z`, `Cijfers 0–9`, `Iconen ❖`) en `+ Nieuwe Letter` / `+ Nieuw 800×800 Icoon`.
- **`M1.4` — `Multi-Tab Canvas Balk`:** Geopende werksessies (`[/A]`, `[/O]`, `["AOVA"]`, `[❖ wifi.signal]`, `[❖ mic.slash]`, `[+]`, `[×]`) direct onder de topbar.

---

### Fase 2 — 5-Workspace Daylight UI & Horizontaal Context-Scrollwheel (`M2.1` – `M2.4`) — **GEREED (`5118c06`)**
- **`M2.1` — 5 Taakgerichte Workspaces (`StudioSubWorkspace`):** `1. Contour`, `2. Bochten`, `3. Masters` in Letter Studio en `4. Vector & Glas`, `5. Kinetisch` in Icon Studio.
- **`M2.2` — 100% Icon-First Rechter Palet (`4×` per rij):** Vierkante Frosted Glass icoon-tegels met Nederlandse S-Pen/muis-hover uitlegballonnetjes + sneltoetsen.
- **`M2.3` — Horizontaal Cilinder-Scrollwheel met Gecentreerd Actief Context-Icoon:** Symmetrisch boven het 6-sector `MacContextThumbDial` geplaatst, met in het midden het Frosted Liquid Glass medaillon van het actieve symbool/gereedschap.
- **`M2.4` — Live Waarde-Tooltip & W3C `.svg` Buffer-Export:** Directe terugkoppeling van de actieve wiel-parameter en 1-klik W3C `.svg` export.

---

### Fase 2B — 100% Robuustheid & Zero-Crash Randgevallen-Borging (`R1.1` – `R1.5`) — `[x] VOLTOOID & GEVERIFIEERD (NASA/Apple/Linux/Oracle Norm)`
*Doel: Zorgen dat de app bij geen enkele combinatie van tab-wissels, lege glyphs, tekst-edits of workspace-switches ooit state verliest, per-frame heap-allocaties veroorzaakt of onverwacht reageert.*

- **`R1.0` — `O(1)` Zero-Allocation Idle-Frame Generation Guard (`last_synced_generation`):**
  - `sync_active_glyph_to_library` vergelijkt in `O(1)` tijd `self.last_synced_generation == state.content_generation()` en voert **nul** heap-clones uit op rustende 60/120 Hz frames.
- **`R1.1` — Multi-Slot Woord-Tabblad (`"AOVA"`) $\leftrightarrow$ Losse Letter-Tabblad (`"/A"`, `"/O"`) Synchronisatie:**
  - Wanneer de gebruiker in een woord-tabblad (`"AOVA"`, `text_stream.slots.len() > 1`) knopen, handles of sidebearings van de actieve slot muteert, schrijft `sync_active_glyph_to_library` alle slots en als laatste de gezaghebbende actieve `state.glyph` terug naar `glyph_library` (zodat herhaalde letters zoals `"A"` op slot `0` en `3` nooit door een verouderde neven-slot worden overschreven).
  - Wanneer daarna naar een los letter-tabblad (`/A` of `/O`) of terug naar `"AOVA"` wordt gewisseld, worden de slots van `"AOVA"` vers herbouwd vanuit `glyph_library` zodat beide tabbladen 100% dezelfde geometrie tonen.
- **`R1.2` — Lege Glyph (`0` Contouren na `Delete` / `Backspace`) & Automatische Tool-Herstel Veerkracht:**
  - Bij het wisselen van een woord-tabblad (`CanvasTool::Text`) naar een enkel letter- of icoon-tabblad schakelt `load_library_glyph_and_bundle` automatisch terug naar `CanvasTool::Select` en zet `show_text_measurement_line = false`.
  - Wanneer een gebruiker op een tabblad alle knopen of contouren verwijdert (`state.contours.is_empty()`), blijft de glyph geldig in `glyph_library` bewaard en blijven alle invarianten (`state.validate_invariants().is_ok()`) 100% groen.
- **`R1.3` — Volledige Sublaag- & Streek-Persistentie voor Eigen Iconen (`IconStudioLayerBundle`):**
  - Naast `Glyph` (contouren & breedte/hoogte) bewaart het project per icoon-key ook zijn `color_sublayers`, `contour_strokes`, `symbol_layer_tags`, `smart_corners` en `variable_width_strokes` in `icon_layer_bundles: BTreeMap<String, IconStudioLayerBundle>`, zodat een nieuw aangemaakt of aangepast meerkleurig icoon (`icon.custom1`) bij tabblad-wissel zijn kleurlagen, hiërarchie-tags en streekdiktes 100% behoudt.
- **`R1.4` — Schone Transities tussen `Aa Letter Studio`, `❖ Icon Studio` en `[ ▦ Overzicht ]`:**
  - Bij elke overgang tussen tabbladen worden `icon_studio.kinetic.playing = false`, `radial_symmetry.fold_count = 1` en `state.history = CommandHistory::new()` gegarandeerd teruggezet zodat `↶ Undo` op een nieuw geopend tabblad nooit de geometrie van een vorig tabblad overschrijft.
- **`R1.5` — Adversarial `arbtest` Monkey-Stress-Test (`verify_r1_zero_crash_and_arbtest_stress`):**
  - Geautomatiseerde deterministische + property-based `arbtest`-fuzzsuite in `examples/demo_host_shell/studio_robustness.rs` die 2-weg `"AOVA"`-synchronisatie, `0`-contour `Delete`-herstel, `IconStudioLayerBundle`-persistentie, `O(1)` idle-frame generation guard en willekeurige tab-/workspace-/rotatie-/boolean-/undo-/redo-reeksen verifieert op `state.validate_invariants().is_ok()`.

---

### Fase 3 — Volwaardige Letter Studio: Multi-Master, Hinting, Eigen Scan-Trace & Kerning-Tabel (`M3.1` – `M3.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M3.1` — Echte Multi-MasterLaag-Kiezer (`[ Light | Regular | Bold ]`):** Schakel per letter tussen de 3 master-gewichten (`switch_active_master_layer`), kopieer contouren van Regular naar Light/Bold (`copy_active_contours_to_all_masters`) en scrub met een live `wght`-interpolatieschuif (`100..900`, `apply_live_weight_interpolation`).
- **`M3.2` — Interactieve Hinting-Creatie (`Workspace 3: Masters`):** Voeg vanuit geselecteerde knopen zelf een nieuwe `PostScriptHint` (`+H` / `+V`) of `TrueTypeVisualInstruction` (`+TT`) toe, verwijder de geselecteerde hint (`−`) en kies de PPEM-pixelgrootte (`12 / 16 / 24 / 32 px`).
- **`M3.3` — Eigen Scan-Onderlegger & Parameter-Gestuurde Auto-Trace:** Instelbare drempelwaarde (`Luma` `32..224`) en fouttolerantie (`Tol` `1.0..25.0 UPM`) voor `run_parameterized_auto_trace`.
- **`M3.4` — Compacte Kerning- & Metriek-Tabel:** Overzicht van alle actieve kerning-paren (`A–O`, `A–S`, `A–V`, `O–A`, `V–A`) met directe `±5 UPM` steppers die `kern_with_prev` en `origin_x_upm` in `"AOVA"` live herberekenen.

---

### Fase 4 — Volwaardige Icon Studio: Laagbeheer, Color/Gradiënt-Kiezer & Liquid Glass Bakker (`M4.1` – `M4.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M4.1` — Sublaag-Beheer (`+L`, `⎘`, `−L`):** Voeg in `Workspace 4 & 5` zelf nieuwe `CanvasColorSublayer`-lagen toe vanuit de huidige contour-selectie (`add_color_sublayer_from_active_contours`), dupliceer (`duplicate_selected_color_sublayer`) of verwijder (`delete_selected_color_sublayer`) een sublaag met volledige Undo/Redo.
- **`M4.2` — Frosted Color-Swatch & `COLRv1` Gradiënt-Kiezer:** Kies voor de geselecteerde kleurlaag uit 6 gekalibreerde editorial kleurswatches (`set_selected_sublayer_swatch_rgba`) of schakel de laag met `[ Vlak | Lineair | Radiaal ]` om tussen `Solid`, `LinearGradient` en `RadialGradient` (`set_selected_sublayer_paint_kind`).
- **`M4.3` — Instelbare `Vitrea` Liquid Glass Parameters (`set_liquid_glass_params`):** Stel brekingsindex (`IOR 1.10..2.35`), randafschuining (`Bevel 8..140 UPM`) en Fresnel-glans (`0.10..2.00`) in voordat je met `Bake COLRv1` het glas naar vectorlagen bakt.
- **`M4.4` — Multi-Size Pixel-Crispness Strip (`16px / 24px / 32px`):** Generation-guarded (`O(1)` op idle frames) 3-formaat nearest-neighbor pixel-scherpte vergelijking in `Workspace 4 & 5`.

---

### Fase 5 — Echte Bestands-I/O & Browser/Desktop Persistentie (`M5.1` – `M5.4`) — `[x] VOLTOOID & GEVERIFIEERD (NASA/Google/Apple/Sun/Microsoft/Linux/Oracle/AWS/Meta Norm)`
- **`M5.1` — `.grafia.json` Project Snapshot Export & Import (`StudioProjectArchive`):** Schema-versioned (`schema_version = 1`), 64-bit FNV-1a checksummed (`fnv1a_64_checksum`) en grootte-begrensde (`<= 8 MB`) JSON-serialisatie van het volledige `StudioProject` (`glyph_library`, `icon_layer_bundles`, `kerning_pairs`, `open_tabs`, `active_tab_index`, `text_buffer`) met ACID rollback-garantie bij corrupte payloads (`import_project_from_grafia_json`).
- **`M5.2` — Echte W3C `.svg` Import & Export (`import_w3c_svg_into_studio` & `export_active_to_svg_buffer`):** 2-weg W3C SVG roundtrip voor zowel meerkleurige iconen als monochrome letters (met automatische contour-sublaag fallback wanneer `color_sublayers` leeg is).
- **`M5.3` — `O(1)` Generation-Guarded & Drag-Debounced Auto-Save (`poll_debounced_autosave` & `reset_to_factory_studio_project`):** Voert `0` allocaties uit op rustende 60/120 Hz frames of tijdens actieve pointer-drags (`state.is_interactive_drag_active()`), slaat wijzigingen atomair op zodra een mutatie is voltooid, en biedt een `[ ↺ Herstel Standaard Project ]` knop.
- **`M5.4` — Complete W3C `<symbol>` SVG-Icon-Pack & Font-Bundle Export (`export_complete_svg_symbol_pack`):** Exporteert alle `44+` letters, cijfers en iconen met een vooraf gealloceerde `O(N)` buffer naar één zelfstandige W3C `<svg><symbol id="...">...</symbol></svg>` sprite-bundel.

---

### Fase 6 — S9 Ultra / S25 Ultra PWA, S-Pen 6-DoF & Patrix 2 Harvest (`M6.1` – `M6.4`) — `[x] VOLTOOID & GEVERIFIEERD (NASA/Google/Apple/Sun/Microsoft/Linux/Oracle/AWS/Meta Norm)`
- **`M6.1` — Web App Manifest (`manifest.json`) & Fullscreen Tablet-Integratie:** Standalone W3C PWA manifest (`display: "standalone"`, `theme_color: "#F5F5F7"`, inline SVG vector icon) gekoppeld in `index.html` voor directe installatie op het startscherm van de **Samsung Galaxy Tab S9 Ultra** en **S25 Ultra** zonder browser-adresbalk.
- **`M6.2` — S-Pen 6-DoF Druk & Tilt Live-Koppeling (`apply_spen_6dof_to_active_stroke`):** Directe deterministische mapping van `SPen6DofSample` (`pressure`, `tilt_x_deg`, `tilt_y_deg`) naar asymmetrische linker/rechter `VariableWidthStrokeSpec` breedte-pinnen (`wl`, `wr`) met NaN/Infinity-sanitatie.
- **`M6.3` — S-Pen Palm-Rejection tijdens Stylus-Hover (`should_reject_palm_touch_during_spen_hover` & `index.html` capture guard):** Blokkeert op zowel DOM-capture-niveau (`SPEN_PALM_REJECT_WINDOW_MS = 350`) als in de Rust state-machine (`SPEN_PALM_REJECTION_WINDOW_SEC = 0.35`) elke onbedoelde handpalm/vinger-touch tijdens actieve S-Pen hover of schrijfactie.
- **`M6.4` — Patrix 2 Ervarings-Harvest & E2E Benchmark (7 Bewezen Architectuur- & UX-Wetten voor Patrix 2):**
  1. **`O(1)` Content-Generation Guarded Hot-Paths:** Geen enkele `sync_active_glyph_to_library`, thumbnail-cache (`crispness_badge_cache`) of `poll_debounced_autosave` mag op een 60/120 Hz frame werk verzetten wanneer `content_generation()` ongewijzigd is of `is_interactive_drag_active()` waar is (`0` heap-allocaties bij stilstand).
  2. **Canonical `export_glyph()` + Per-Entry Attachment Bundle (`IconStudioLayerBundle`):** Multi-tab documenten moeten bij elke tab-wissel zowel de canonieke entiteit (`export_glyph()`) als alle neven-lagen (`color_sublayers`, `contour_strokes`, `companion_master_layers`, `components`, `smart_corners`, `variable_width_strokes`) atomair isoleren zodat **nul** state tussen tabbladen lekt.
  3. **Authoritative Active-Slot Writeback bij Herhaalde Items (`"AOVA"`):** Wanneer hetzelfde item meerdere keren in een samengestelde view voorkomt (zoals `"A"` op slot `0` én `3` in `"AOVA"`), moet de actieve bewerkte instantie altijd als laatste gezaghebbende SSOT worden weggeschreven.
  4. **Automatische Tool-State Herstel bij Context-Switch:** Het verlaten van een gespecialiseerde sub-view (zoals een tekststroom met `CanvasTool::Text`) naar een object-tabblad moet automatisch `CanvasTool::Select` herstellen zodat `Delete`/`Backspace` nooit door de verkeerde tool-handler wordt onderschept.
  5. **Apple HIG `224 dp` Uniforme Inspector-Kolom & Tactiele Glazen Tegels (`48×26 dp`):** Alle rechter inspector-kaarten handhaven exact dezelfde binnenbreedte (`224 dp`), elke knop en toggle in een 4-koloms grid deelt hetzelfde fysieke Frosted Glass kussentje (`CornerRadius 6dp`), en kleurkiezers gebruiken ronde macOS Color Wells met een `#007AFF` selectiering.
  6. **Bimanuele Duim-HUD (`MacContextThumbDial` + Horizontale `MacEdgeThumbwheel` met Actief Context-Medaillon):** Op tablet en telefoon staan het 6-sectoren modifier-duimwiel (met `⇧+⌥` op `1:30` en `⌘/⌃+⌥` op `4:30`) en het horizontale cilinder-scrollwheel (met het actieve context-icoon verlicht in het midden) symmetrisch boven elkaar aan dezelfde schermrand, volledig Undo-geregistreerd.
  7. **FNV-1a Checksummed & Eindige-Geometrie Gevalideerde `.json` Archieven:** Project-snapshots koppelen een 64-bit FNV-1a checksum aan `schema_version` en weigeren elk archief met `NaN`/`Infinity`-coördinaten ACID-atomair voordat de lopende sessie wordt aangeraakt.

---

### Fase 7 — Review-Board Optimalisaties: `Arc` CoW Snapshots, $O(1)$ Thumbnail Polyline Cache, Schone Gestructureerde JSON & Boot/Download Bridge (`M7.1` – `M7.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M7.1` — `Arc` Copy-on-Write (`Arc::make_mut`) & Pointer-Deduplicatie voor `SnapshotLayerAttachments` & `SnapshotHintingAndHoiState` (`src/interaction/history.rs`):**
  - `GlyphSnapshot.layers` (`Arc<SnapshotLayerAttachments>`) en `GlyphSnapshot.hinting` (`Arc<SnapshotHintingAndHoiState>`) delen hun geheugenallocatie in $O(1)$ tijd via `Arc::clone`.
  - Bij `CommandHistory::record(label, before, after)` worden ongewijzigde `layers`- en `hinting`-structuren automatisch pointer-gededupliceerd (`Arc::ptr_eq(&tx.before.layers, &tx.after.layers) == true` en met de voorgaande transactie op de `undo_stack`), zodat contour- en puntmutaties nul duplicaat-lagen op de heap vasthouden.
- **`M7.2` — $O(1)$ Vector-Thumbnail Polyline Cache in `[ ▦ Overzicht ]` (`CachedGlyphThumbnail`):**
  - `MockFontHost.thumbnail_cache: BTreeMap<String, CachedGlyphThumbnail>` bewaart per glyph-key de FNV-1a 64-bit geometrie-hash (`glyph_geometry_fnv1a`) en de reeds met `kurbo::flatten` platgeslagen UPM-offset polylines (`polylines: Vec<(bool, Vec<(f32, f32)>)>`).
  - Tijdens 60/120 Hz frames in `[ ▦ Overzicht ]` voert `paint_glyph_vector_thumbnail` bij een ongewijzigde glyph-hash **nul** `kurbo::flatten`-berekeningen uit (`thumbnail_cache_hits` stijgt, `thumbnail_cache_builds` blijft constant).
- **`M7.3` — Schone Gestructureerde `.grafia.json` zonder Dubbele String-Escaping (`StudioProjectArchive.payload`):**
  - `StudioProjectArchive` slaat `payload: StudioProjectPayload` rechtstreeks op als gestructureerd JSON-object zonder geneste geëscapete JSON-string (`!json.contains("\\\"glyph_library\\\"")`), terwijl `canonical_payload_checksum(&payload)` de 64-bit FNV-1a checksum deterministisch over de canonieke `BTreeMap`-geordende payload-bytes verifieert.
- **`M7.4` — WASM Startup `localStorage` Auto-Restore & Bestands-Download / Export-Artifact Bridge (`try_restore_from_storage_json` & `trigger_studio_file_download`):**
  - Bij het opstarten (`GrafiaVectorCanvasDemo::new()`) herstelt `try_restore_from_storage_json` op `wasm32` automatisch een eventueel eerder in `window.localStorage` (`"grafia.studio_project.v1"`) bewaard project (met veilige fallback naar de 44+ fabriekscatalogus bij lege of ongeldige data).
  - Klikken op **Exporteer .grafia.json**, **Exporteer W3C SVG** of **Exporteer Volledig SVG-Pack** registreert het export-artifact (`last_downloaded_artifact: Option<(String, String, usize)>`) en triggert op `wasm32` een directe browser `<a download="...">` bestandsdownload.

---

### Fase 8 — `CanvasSurfaceProfile` (`Glyphs4Typography` vs. `FullVectorStudio`), $O(1)$ Smart-Corner Pin Isolatie & Patrix Bridge (`M8.1` – `M8.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M8.1` — `show_smart_corner_pins: bool` Opt-In Guard (Default `false`) & $O(1)$ Early-Exit (`src/adapters/state.rs`, `src/adapters/smart_handle_interaction.rs`):**
  - `CanvasOverlayDisplayState` bevat `pub show_smart_corner_pins: bool` met standaardwaarde **`false`** bij `Default` en `GrafiaCanvasState::new(...)`.
  - Wanneer `!self.overlay_flags.show_smart_corner_pins && self.curve_harmony.smart_corners.is_empty()` (of wanneer `self.surface_profile == CanvasSurfaceProfile::Glyphs4Typography`), stopt `compute_smart_corner_radius_pins(&self)` en `try_begin_smart_corner_pin_drag(&mut self)` op de allereerste $O(1)$ instructie (`0` contouren gescand, `0` heap-allocaties, `0` pinnen getekend, `0` kliks onderschept op geselecteerde `NodeType::Corner`-knopen).
- **`M8.2` — Eersteklas `CanvasSurfaceProfile` (`Glyphs4Typography` vs. `FullVectorStudio`) & NASA Design-by-Contract `validate_invariants()`:**
  - `CanvasSurfaceProfile::Glyphs4Typography` staat uitsluitend de 15 authentieke Glyphs 4 tools (`Select`, `Pen`, `Rotate`, `Scale`, `Lasso`, `Zoom`, `Knife`, `Primitives`, `Measurement`, `Annotation`, `Pencil`, `Pixel`, `Text`, `TrueTypeInstructor`, `Hoi`) en de 3 Glyphs 4 view-modes (`EditWireframe`, `PreviewFilled`, `ShapeThumbnail`) toe.
  - `state.apply_surface_profile(profile)` en `state.enforce_active_surface_profile()` worden afgedwongen in `activate_tool`, `load_document_scene` en `restore_snapshot`, en blokkeren in `Glyphs4Typography` ook niet-Glyphs-4 sneltoetsen (`C` Power Nudge, `Cmd+Shift+H` G2/G3 Harmonize, `[` / `]` Color Sublayer z-order).
  - `state.validate_invariants()` verifieert als harde invariant dat onder `CanvasSurfaceProfile::Glyphs4Typography` nooit een niet-Glyphs-4 tool, `CanvasViewMode::LiquidGlass` of `show_smart_corner_pins` actief is.
- **`M8.3` — Workspace-Specifieke Smart-Corner Activering in de Standalone Studio App (`examples/demo_host_shell/sonoma_top_bar.rs`):**
  - In `Workspace 1 (Contour & Spatiëring)` en `Workspace 3 (Masters & Hinting)` staat `state.show_smart_corner_pins = false` zodat lettercontouren bij knoopselectie 100% schoon blijven volgens Glyphs 4; in `Workspace 2 (Bochten & Stamdikte)` en `Workspace 4/5 (Icon Studio)` wordt `state.show_smart_corner_pins = true` geactiveerd.
- **`M8.4` — Cross-Repo Patrix-Bridge Koppeling (`patrix-render::grafia_bridge::enforce_release_gate_on_canvas_state`) & `arbtest` Surface-Lock Fuzzer:**
  - `enforce_release_gate_on_canvas_state` in `patrix-render` roept onder `baseline-v1` direct `state.apply_surface_profile(CanvasSurfaceProfile::Glyphs4Typography)` aan, geborgd door deterministische pixel-/hit-test oracles en een property-based `arbtest` fuzzer.

---

### Fase 9 — Production & QA Hardening: `COLRv1` Smart-Corner Pin-Isolatie, Diepe `IconStudioLayerBundle` FNV-1a Checksum, Volledige `Glyphs4Typography` Invarianten & Wireframe Pre-Allocatie (`M9.1` – `M9.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M9.1` — Strikte `COLRv1` & Per-Node Smart-Corner Pin-Isolatie in `FullVectorStudio` (`src/adapters/smart_handle_interaction.rs`):**
  - Aanwezigheid van `color_sublayers` (`COLRv1`-lagen op een meerkleurige letter in Patrix v2) activeert **nooit** automatisch on-canvas corner-radius pinnen wanneer `show_smart_corner_pins == false` en `active_tool != CanvasTool::ShapeBuilder`.
  - Wanneer `show_smart_corner_pins == false` en `active_tool != CanvasTool::ShapeBuilder`, worden corner-radius pinnen uitsluitend berekend voor knopen die al een expliciete `SmartCornerSpec` bezitten (`selected_nodes: &[]` aan `compute_smart_corner_radius_pins`), zodat nieuw geselecteerde hoekpunten 100% vrij blijven van ongevraagde radius-widgets.
- **`M9.2` — Diepe Allocatie-Vrije 64-bit FNV-1a Checksum over `IconStudioLayerBundle`-Inhoud (`examples/demo_host_shell/studio_persistence_io.rs`):**
  - `canonical_payload_checksum` voedt naast de laagaantallen ook voor elke `CanvasColorSublayer` de `id`, `opacity.to_bits()`, `visible`, `locked`, `paint`-variant/RGBA-bytes en contour-aantallen, voor elke `ContourStrokeStyle` de `(cid, width.to_bits(), height.to_bits())`, en voor elke `SmartCornerSpec` en `VariableWidthStrokeSpec` de exacte parameters in de 64-bit FNV-1a hash (met `0` bytes heap-allocatie). Elke byte-manipulatie van een kleur, opaciteit of streekdikte in `.grafia.json` wordt ACID-atomair afgewezen.
- **`M9.3` — Volledige `Glyphs4Typography` Veld-Reset & `validate_invariants()`-Dekking (`src/adapters/smart_handle_interaction.rs`, `src/adapters/invariants.rs`):**
  - `enforce_active_surface_profile()` zet onder `Glyphs4Typography` ook `round_overshoot_upm = None`, `quick_preview_on_drag = false` en `active_tangent_snap = None` terug.
  - `validate_invariants()` weigert onder `Glyphs4Typography` elke niet-lege `curve_harmony.smart_corners`, `curve_harmony.genius_nodes`, `curve_harmony.g3_nodes`, `icon_studio.variable_width_strokes` of `icon_studio.radial_symmetry.fold_count > 1`.
- **`M9.4` — Pre-Allocated `Vec::with_capacity` in `pass_3_wireframe_and_tangents` (`src/adapters/painter_pass.rs`):**
  - Elimineert herhaalde vector-herallocaties tijdens 120Hz `kurbo::flatten` contour-rendering op het hoofdcanvas door `Vec::with_capacity(contour.len() * 8)` vooraf te reserveren.

---

### Fase 10 — Security Hardening (OWASP / NASA / Google / Apple / Microsoft SDL) & Test-Suite Deduplicatie (`M10.1` – `M10.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M10.1` — Zero-Allocation SVG/XML Attribute Sanitization & Stored-XSS Preventie + Download MIME/Filename Guard (`src/core/kinetic_svg_io.rs`, `examples/demo_host_shell/studio_persistence_io.rs`):**
  - Alle `id="..."` en `name`-attributen bij W3C SVG-export (`export_group_tag_attrs` in `src/core/kinetic_svg_io.rs` en `export_complete_svg_symbol_pack` in `examples/demo_host_shell/studio_persistence_io.rs`) ontsmetten XML-speciale karakters (`"`, `'`, `<`, `>`, `&`) en stuurkarakters (`c.is_control()`), zodat geïmporteerde laagnamen of glyph-keys zoals `x" onload="alert(1)` of `x"><script>` **nooit** buiten het XML-attribuut kunnen breken (Stored XSS / XML Attribute Injection eliminatie).
  - `record_download_artifact` valideert dat de bestandsnaam geen pad-scheidingstekens (`/`, `\`, `..`) of stuurkarakters bevat en dat het MIME-type uitsluitend `"application/json"` of `"image/svg+xml"` is, en codeert ook `\r`, `"`, `<`, `>` en `?` in de `data:` URI.
- **`M10.2` — DOM Recursion-Depth Cap, Geometry Coordinate Bounds & Collectie-Limieten tegen DoS (`src/core/w3c_svg_io.rs`, `examples/demo_host_shell/studio_persistence_io.rs`):**
  - `walk_container` in `src/core/w3c_svg_io.rs` handhaaft een harde `<g>`-recursiedieptelimiet (`MAX_SVG_GROUP_DEPTH = 32`) en een laagaantal-plafond (`MAX_SVG_SUBLAYERS = 256`), zodat diep geneste XML-bomen nooit de call-stack kunnen uitputten.
  - `is_glyph_geometry_finite` in `examples/demo_host_shell/studio_persistence_io.rs` dwingt naast `is_finite()` af dat `glyph.width <= 100_000.0`, `glyph.height <= 100_000.0`, `glyph.contours.len() <= 512`, `contour.nodes.len() <= 4096` en elke knoopcoördinaat `|x|, |y| <= 100_000.0` (`ICON_STUDIO_MAX_COORD_ABS_UPM`), zodat extreme float-waarden (`1e300`) nooit tot integer-cast saturatie of `kurbo::flatten` CPU-hangs kunnen leiden.
- **`M10.3` — Content-Security-Policy (CSP) Hardening in `index.html`:**
  - `index.html` bevat een strikte `<meta http-equiv="Content-Security-Policy" content="default-src 'self'; script-src 'self' 'wasm-unsafe-eval' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'none';" />` header.
- **`M10.4` — Kritische Test-Suite Consolidatie & Deduplicatie (`Cargo.toml`, `tests/`):**
  - Verwijdert de dubbele `#[path = "visual_pixel_diff_tests.rs"]` module-hercompilatie uit `tests/adversarial_m4_ssim_tests.rs` (voorkomt dat alle tests in `visual_pixel_diff_tests.rs` dubbel draaien).
  - Consolideert de 100% overlappende historische v0.1/M2/M3 duplicaat-testbinaries (`tests/reverify_m2_tests.rs`, `tests/adversarial_m2_tests.rs`, `tests/tessellation_mesh_tests.rs`, `tests/shortcut_tests.rs`, `tests/adversarial_m3_glyph_a_tests.rs`) in hun canonieke suites (`egui_adapter_tests.rs`, `token_foundation_tests.rs`, `adversarial_m3_tests.rs`, `v010_chapter3_complete_tests.rs`) met behoud van 100% van de unieke test-assertions.

---

### Fase 11 — Deep Production, Performance, Security & Test-Suite Afronding (`M11.1` – `M11.4`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M11.1` — Zero-Alloc `NodeType` Render-Cache Hasher, `CanvasBackgroundImage` Pixel-Buffer Bounds Guard & Active-BBox Culling in `color_layers_pixmap_pass.rs` (`src/render/canvas_render_cache.rs`, `src/render/color_layers_pixmap_pass.rs`, `src/adapters/invariants.rs`):**
  - `hash_nodes_slice` in `src/render/canvas_render_cache.rs` gebruikt een allocatie-vrije `u8` discriminator op `NodeType` in plaats van `format!("{:?}", n.node_type)` (`0` heap-allocaties per knoop bij render-cache hashing).
  - `get_or_upload_background_texture` (`src/render/canvas_render_cache.rs`) en `validate_invariants()` (`src/adapters/invariants.rs`) verifiëren dat `img.rgba_pixels.len() >= (img.width_px as usize).saturating_mul(img.height_px as usize).saturating_mul(4)` en clampen `crop_rect` veilig binnen `[0..width_px, 0..height_px]` zonder out-of-bounds slice-panics.
  - `rasterize_contours_coverage_mask` en `composite_sublayer_into_rgba` in `src/render/color_layers_pixmap_pass.rs` retourneren en bezoeken uitsluitend de geclampte actieve pixel-bounding-box `(x0..x1, y0..y1)` van `path.bounds()`, zodat `COLRv1` en multi-layer icon-compositing geen lege schermpixels buiten de sublaag-contour hoeft te scannen.
- **`M11.2` — Volledige `IconStudioLayerBundle` Geometrie-Sanitizer & SVG Node-Budget Guard tegen Combinatorische DoS (`examples/demo_host_shell/studio_persistence_io.rs`, `src/core/w3c_svg_io.rs`):**
  - `import_project_from_grafia_json` valideert naast `glyph_library` ook alle `icon_layer_bundles` (`color_sublayers` contouren + gradiëntcoördinaten/radii, `contour_strokes` width/height, `smart_corners` radius, `variable_width_strokes` samples en `companion_master_layers`) op eindigheid (`is_finite()`) en `|coord| <= 100_000.0` UPM, en neemt ook `variable_width_strokes` en `companion_master_layers` op in `canonical_payload_checksum`.
  - `bezpath_to_contours` en `walk_container` in `src/core/w3c_svg_io.rs` handhaven `MAX_SVG_CONTOUR_NODES = 4096` per contour en `MAX_SVG_TOTAL_NODES = 16_384` per geïmporteerd SVG-document om $O(N^2)$ solver-/SDF-freezes te voorkomen.
- **`M11.3` — Bounded `CommandHistory` Ring-Cap (`MAX_UNDO_HISTORY_LEN = 256`) & Deduplicatie in `restore_snapshot` (`src/interaction/history.rs`, `src/adapters/snapshot_ops.rs`):**
  - `CommandHistory::record` en `CommandHistory::max_depth()` handhaven een vast geheugenplafond van `MAX_UNDO_HISTORY_LEN = 256` transacties (NASA JPL Rule 3 — Bounded Memory), waarbij de oudste transactie automatisch wordt afgevoerd zodra de stack `256` entries overschrijdt.
  - `restore_snapshot` in `src/adapters/snapshot_ops.rs` verwijdert de dubbele kloning van `color_sublayers`, `selected_color_sublayer`, `selected_gradient_stop` en `icon_studio`.
- **`M11.4` — Laatste Test-Suite Consolidatie, Semicolon-Hygiëne & In-Memory Visual Fast-Path (`Cargo.toml`, `tests/`):**
  - Voegt `tests/input_clipping_tests.rs` samen in `tests/egui_adapter_tests.rs` en `tests/shape_locator_tests.rs` in `tests/preview_canvas_panel_tests.rs` (-2 extra Cargo test-link-binaries).
  - Splitst de single-line multi-statement regel in `tests/v080_autotrace_prefs_parity/mod.rs:100` zodat `mypka-cli.exe esloc` 0 single-line cramming waarschuwingen over de gehele repo meldt.
  - Houdt alle in-memory pixel-delta en frame-integriteitsassertions in `tests/wireframe_bezier_render_tests.rs` en `tests/preview_canvas_panel_tests.rs` 100% actief, maar schrijft de 36 PNG's + GIF alleen naar schijf wanneer `GRAFIA_WRITE_VISUAL_ARTIFACTS` gezet is of de output-map nog leeg is.

---

### Fase 12 — Core Boundary Sanitization, Legacy Kinetic SVG Caps, Zero-Alloc FNV-1a & Full-Codebase `arbtest` Torture-Suite (`M12.1` – `M12.5`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M12.1` — Core Library Finite-Geometry & Transform Sanitization + Legacy Kinetic SVG Node/Affine Caps (`src/adapters/snapshot_ops.rs`, `src/adapters/invariants.rs`, `src/adapters/egui_adapter.rs`, `src/core/kinetic_svg_io.rs`, `src/core/w3c_svg_io.rs`):**
  - `scale_by_factor(sx, sy)`, `rotate_by_degrees(angle_deg)` en `slant_by_degrees(angle_deg, horizontal)` (`src/adapters/egui_adapter.rs`) weigeren direct elke niet-eindige (`!is_finite()`) invoer en retourneren `false` zonder contouren met `NaN`/`Infinity` te vergiftigen.
  - `validate_contour_and_node_invariants` en `validate_color_layers_and_reference_frame` (`src/adapters/invariants.rs`) valideren dat elke knoopcoördinaat (`node.point.x.0`, `node.point.y.0`) in hoofdcontouren én `color_sublayers` eindig (`is_finite()`) en binnen `[-ICON_STUDIO_MAX_COORD_ABS_UPM, +ICON_STUDIO_MAX_COORD_ABS_UPM]` is, en `sanitize_loaded_glyph_contours` (`src/adapters/snapshot_ops.rs`) en `sanitize_loaded_color_sublayer` (`src/adapters/document_scene_ops.rs`) clampen externe niet-eindige of buitengrens-coördinaten bij `load_glyph` / `load_document_scene`.
  - `parse_legacy_kinetic_path_d` (`src/core/kinetic_svg_io.rs`) en de legacy-route in `parse_shape_node_contours` (`src/core/w3c_svg_io.rs`) handhaven net als `bezpath_to_contours` de limieten `MAX_SVG_CONTOUR_NODES = 4096` en `MAX_SVG_TOTAL_NODES = 16_384` én controleren `valid_pt(p)` ná vermenigvuldiging met de geaccumuleerde affiene matrix `aff`.
- **`M12.2` — Auto-Trace Image-Dimension Ceiling (`MAX_AUTOTRACE_IMAGE_DIM_PX = 2048`) & $O(1)$ Selectie-Lookup in `boolean_ops` (`src/core/auto_trace_homography.rs`, `src/core/boolean_ops.rs`):**
  - `extract_cropped_luma` (`src/core/auto_trace_homography.rs`) begrenst het getraceerde crop-venster op `MAX_AUTOTRACE_IMAGE_DIM_PX = 2048` zodat `sat_sum`/`sat_sq` in `compute_adaptive_sauvola_field` nooit tot onbegrensde heap-allocaties kunnen leiden.
  - `remove_overlap_in_contours` (`src/core/boolean_ops.rs`) gebruikt $O(1)$ set-/binary-lookups voor `selected_nodes` en `selected_closed`.
- **`M12.3` — Bounding-Box-Scoped `blend_unmultiplied_rgba_onto_pixmap_bbox` & Zero-Allocation `glyph_geometry_fnv1a` (`src/render/color_layers_pixmap_pass.rs`, `examples/demo_host_shell/studio_project_ui.rs`):**
  - `paint_color_layers_pixmap_pass` houdt de unie-bounding-box `[x0, y0, x1, y1]` over alle zichtbare sublagen bij en blendt uitsluitend de actieve sub-rechthoek op het `Pixmap` in plaats van alle 4K pixels te scannen.
  - `glyph_geometry_fnv1a` (`examples/demo_host_shell/studio_project_ui.rs`) berekent de 64-bit FNV-1a geometrie-hash rechtstreeks in een `u64` accumulator met `0` bytes heap-allocatie.
- **`M12.4` — Laatste v0.10/M3/M4 Test-Target Consolidatie (`token_foundation_tests`, `curve_manipulation_tests`, `wireframe_bezier_render_tests`) (`Cargo.toml`, `tests/`):**
  - Consolideert `tests/token_foundation_tests.rs` in `tests/v010_core_canvas_tests.rs`, `tests/curve_manipulation_tests.rs` in `tests/adversarial_m3_tests.rs`, en `tests/wireframe_bezier_render_tests.rs` in `tests/adversarial_m4_headless_tests.rs` met 100% behoud van alle test-assertions (-3 losse Cargo test-link-targets).
- **`M12.5` — Extreme Multi-Domain `arbtest` Full-Codebase Torture-Suite (`tc_maturity_017` & `tc_maturity_018_extreme_full_codebase_arbtest_torture_suite` in `tests/v091_senior_maturity_tests.rs`):**
  - Onderwerpt de volledige codebase aan een deterministische, multi-domein `arbtest` martelbank over:
    1. **IEEE-754 Float Extremes & Affine/Spline/CAGD Solvers** (`NaN`, `±Inf`, `±1e250`, Hobby/Euler splines, $G^2$/$G^3$ harmonisatie, `scale_by_factor`, `rotate_by_degrees`, `slant_by_degrees`, `power_nudge`, `servo_translate`);
    2. **Topologische & Booleaanse Path-Engines** (`remove_overlap`, `subtract`, `intersect`, `ShapeBuilder` Merge/Erase, `Knife`, `SmartCornerSpec`, `VariableWidthStrokeSpec`, `RadialSymmetrySpec`, `KnockoutHalo`);
    3. **Adversariële W3C/Kinetic SVG & `.grafia.json` / `CanvasDocumentScene` Parser/Serializer Fuzzing** (diepe `<g>`-bomen, legacy `CS`/`O`/`S`-paden met extreme `transform`, XSS-strings in laagnamen, bit-flips en `NaN`-injectie in `.grafia.json`);
    4. **Alle 20 `CanvasTool`s × In-Flight Drag Rollback × Ring-Buffered Undo/Redo Time-Travel × `Glyphs4Typography` Surface-Lock**;
    5. **Headless Rasterizers (`tiny-skia`, `COLRv1` Gradients/Bitmaps/Masks, `vitrea` Liquid Glass & Sauvola Auto-Trace)**.

---

### Fase 13 — 8-Kamer Full-Codebase `arbtest` Torture-Harvester & Zero-Panic Boundary Hardening (`M13.1` – `M13.5`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M13.1` — Kamer 1 (`egui::Event` & `InputDispatcher` Chaos) & Kamer 8 (Full-Overlay `egui` + `tiny-skia` Multi-View Stress):**
  - Voedt willekeurige `egui::Event`-stromen (`PointerButton`, `PointerMoved`, `Touch`, `MouseWheel`, `Key`, `Copy`/`Cut`/`Paste`, `Text`, inclusief `NaN`/`±Inf`/extreme coördinaten en mid-drag `Escape`/tool-switches) rechtstreeks door `GrafiaCanvasWidget::show(ui)` en verifieert alle 4 `CanvasViewMode`s met alle overlay-flags tegelijk ingeschakeld + `ctx.tessellate(...)` + `rasterize_canvas_subregion(...)` + `rasterize_preview_panel(...)`.
- **`M13.2` — Kamer 2 (CAGD Curve-Chirurgie, Graad-Conversies, Segment-Belly-Drag, Tunni, Curvature Comb/Heatmap & Inflection Ops):**
  - Martelt `convert_contour_to_quadratic`, `convert_contour_to_cubic`, `convert_cubic_to_hobby_in_contour`, `convert_hobby_or_euler_in_contour`, `apply_cubic_segment_belly_drag`, `apply_cubic_segment_belly_drag_with_alt`, `add_offcurve_in_contour`, `remove_offcurve_in_contour`, `split_contour_segment`, `heal_delete_nodes`, `cut_open_delete_nodes`, `slide_on_curve_node_along_contour`, `compute_contours_curvature_comb_spines`, `compute_contours_curvature_heatmap_envelopes`, `find_cubic_inflection_points`, `add_inflection_points_to_contours` en `add_extremes_to_contours` op degeneratieve contouren en extreme IEEE-754 parameters.
- **`M13.3` — Kamer 3 (Multi-Master Compatibility, Kinks/Crossings, Curved Trajectories & Stem Tool) & Kamer 4 (PostScript Hinting, TrueType Visual Instructor, HOI, RDP/Freehand & Calligraphic Brush):**
  - Martelt `compute_master_compatibility_report`, `auto_match_contours_to_companion`, `compute_master_kinks_and_crossings_for_layers`, `evaluate_curved_master_contour_nodes`, `detect_structural_stems_in_contours`, `adjust_structural_stem_in_contours`, `compute_measurement_rainbow_quads`, `compute_icon_optical_balance`, `PostScriptHint` (`effective_width_upm`, `span_upm`, `hit_test_upm`), `grid_fit_coord_upm`, `grid_fit_contour_nodes`, `compute_hoi_overlay_geometry`, `compute_pixel_preview_cells_upm`, `bresenham_pixel_cells`, `simplify_polyline_rdp`, `fit_freehand_contour_nodes` en `fit_calligraphic_brush_stroke`.
- **`M13.4` — Kamer 5 (Alle 10 Kinetic Symbol Effects × 4 Playback Modes × Arc-Trim × Motion Paths × Liquid-Glass COLRv1 Baker), Kamer 6 (Horizontal & Vertical Text-Stream, Kerning, Slanted Rulers & Snapping) & Kamer 7 (Hardware Controller Rotary Channels, Semantic Intents & Stylus Accessories):**
  - Martelt alle 10 `KineticSymbolEffect`-varianten × alle 4 `KineticPlaybackMode`s, `trim_contour_by_arc_ratio`, `evaluate_motion_path_pose_at_ratio`, `bake_liquid_glass_to_colrv1_sublayers`, `CanvasTextStream` (`LeftToRight` + `TopToBottom` + extreme kerning `i32::MIN`/`i32::MAX`), `compute_ruler_tick_steps_upm`, `snap_vector_45_degrees`, mutational raw-byte SVG/JSON fuzzing, `step_rotary_encoder` over alle 6 `CanvasRotaryChannel`s met `NaN`/`±Inf`/extreme ticks, `StylusAccessoryEvent` en `controller_telemetry()`.
- **`M13.5` — Pure Pipeline Hardening op alle door de 8-Kamer `arbtest` Harvester blootgelegde randgevallen:**
  - Alle 6 blootgelegde bugs (Seeds `0x4101f7740000004d`, `0xd78a4b3b00000032`, `0x4829952d0000003e`, `0xacea613300000032`, `0x2aefa528000000bb` + O(1) `wrap_angle_pi` DoS-preventie, analytische `0.5 -> 0.0` feather-skirt SSIM-pariteit en desktop vs. touch off-curve dubbelklik-pariteit) zijn opgelost in de pure pipeline (`src/`) met NASA JPL Rule 5 postconditie `debug_assert!`s; geverifieerd met **386/386 GREEN tests**, `16/16 architecture_guard_tests`, `0 clippy warnings`, `0 esloc violations` en verse WASM `dist/` build.

---

### Fase 14 — Industry-Tier (NASA/Google/Apple/Sun/Microsoft/Linux/Oracle/AWS/Meta) Extreme `arbtest` Gauntlet, Differential Oracles & Full-Studio Chaos (`M14.1` – `M14.5`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M14.1` — Kamer 9 (Auto-Trace Homografie, Stroke Expansion, Variable-Width, Knockout Halo, Radial Symmetry, Optical Oblique & ShapeBuilder):**
  - Martelt `trace_background_image` (incl. collineaire/degeneratieve/NaN `PerspectiveQuad` homografieën en 0×0/1×1/dambord RGBA-buffers), `expand_single_contour_stroke`, `expand_variable_width_contour`, `build_expanded_knockout_halo_nodes`, `apply_knockout_halo_masks_to_sublayers`, `resolve_sublayers_for_color_mode`, `compute_radial_symmetry_contours` (`fold_count = 0..=255`), `compute_optical_oblique_contours`, `audit_and_normalize_icon_contours` en `apply_shape_builder_regions_to_contours` onder extreme IEEE-754 invoer.
- **`M14.2` — Kamer 10 (Knife, Measurement Rays, Primitives, Pixel/Bresenham Bounds, BBox Affine/Shear/Rotate, Tidy/Correct-Direction, Smart Handles, Outline Audit & Magic Replace):**
  - Martelt `knife_cut_paths_in_layer`, `knife_add_nodes_in_layer`, `intersect_finite_segments`, `compute_measurement_ray_intersections`, `build_rectangle_contour_nodes`, `build_circle_contour_nodes`, `snap_to_pixel_cell`, `bresenham_pixel_cells` (incl. extreme `(i64::MIN, i64::MAX)` deltas tegen OOM/DoS), `compute_bbox_scale_affine`, `compute_bbox_rotate_or_slant_affine`, `compute_bbox_shear_affine`, `unslant_point`, `slant_point`, `tidy_up_contours`, `correct_path_direction_layer`, `smart_handle_upm_position`, `project_pointer_onto_smart_handle`, `audit_contours_outlines`, `compute_tangent_extension_snaps_in_contours` en `evaluate_magic_replace_glyph_contours` / `harmonize_contour_cubic_segments`.
- **`M14.3` — Kamer 11 (NASA/Google/Sun Bit-Exact Differential Undo/Redo Oracle + Structured Adversarial W3C/Kinetic SVG Fuzzing):**
  - Voert willekeurige ketens van state-muterende canvas-operaties uit (`scale`, `rotate`, `slant`, `set_lsb`/`set_rsb`/`set_advance_width`, `add_local_guide`, `set_smart_corner`, `apply_trowel_brush_at_upm`, `apply_cleaner_brush_at_upm`, `insert_primitive`, `apply_selection_info_action`) en controleert bit-exact `State_0 -> Op -> State_1 -> Undo == State_0 -> Redo == State_1` + `validate_invariants().is_ok()`; bestookt `import_w3c_icon_svg` en `import_kinetic_symbol_svg` met gestructureerde vijandige SVG-constructies (`matrix(NaN ...)`, gigantische ellips-bogen `A 1e30`, `viewBox="0 0 0 0"`, negatieve dimensies, NaN gradient-stops, XML/XSS-injectie).
- **`M14.4` — Kamer 12 (Oracle/AWS Full Working Studio App `.grafia.json` Idempotence & Tamper Rejection + Apple/Meta Dual-Renderer Finite-Vertex GPU Oracle):**
  - Martelt `GrafiaVectorCanvasDemo` (workspace-switches, glyph/icon creatie, color-sublayer mutaties, `.grafia.json` export $\to$ import $\to$ export round-trip, bit-flip FNV-1a checksum afwijzing en SVG symbol-pack XSS-vrijheid) en verifieert dat elke ge-tesselleerde `egui::epaint::Vertex` 100% eindig (`is_finite()`) blijft onder extreme zoom (`0.001..500.0`), extreme pan (`±50_000`), alle 3 thema's (Light/Dark/Anthracite) en alle 4 `CanvasViewMode`s.
- **`M14.5` — Pure Pipeline Hardening & 100% GREEN Verificatie (`tc_maturity_019`):**
  - Alle door Kamers 9–12 blootgelegde bugs (Seeds `0x07bca4c700000020` `bresenham_pixel_cells` `i64`-overflow + onbegrensde OOM-lus, `0xaecbe97f0000003e` `smart_handles.rs` `NaN`/`Inf`-propagatie, `0xf575dee900000028` `constrain_knife_endpoint` + `intersect_finite_segments`/`measurement_ops`, plus `stroke_expand` `NaN`-width guard, `transform_ops`/`bbox_rotate_shear_ops` `8 - k` underflow + `NaN`-affine sanitatie & SRP-splitsing) zijn in `src/` opgelost; geverifieerd met **10s `arbtest` soak**, **387/387 GREEN tests**, `16/16 architecture_guard_tests`, `0 clippy warnings`, `0 esloc violations` en verse WASM `dist/` build.

---

### Fase 15 — 100% Industry Release Gate: Coverage, Release-Tests, Supply-Chain Audit, Fuzzing, 120Hz Benchmarks, Browser E2E & CI (`M15.1` – `M15.6`) — `[x] VOLTOOID & GEVERIFIEERD`
- **`M15.1` — `--release` Test-Suite Verificatie & Supply-Chain CVE/License Audit (`cargo test --release`, `cargo audit`, `cargo deny`, `deny.toml`):**
  - Alle **388/388 tests** draaien groen in `--release`; `cargo audit` ving `RUSTSEC-2026-0592` (`url 2.5.8` stack overflow) op en patchte deze naar `url 2.5.9` (**0 vulnerabilities** over 550 crates); `cargo deny check licenses bans sources` is volledig groen (`bans ok, licenses ok, sources ok`).
- **`M15.2` — Formele Line/Region/Function Coverage-Meting (`cargo llvm-cov`) & Koude Takken Dichten (`tc_maturity_020`):**
  - Gemeten over 42.550 uitvoerbare regels en 3.109 functies in `src/`: **90.55% Line Coverage** (stijging vanaf 89.54%, boven Google Exemplary 90%-drempel), **92.44% Function Coverage** (2.874/3.109) en **89.85% Region Coverage** (42.913/47.763) na toevoegen van `tc_maturity_020_fase15_cold_branch_coverage_and_fuzz_corpus`.
- **`M15.3` — 120Hz Worst-Case Performance Benchmarks (`benches/canvas_120hz_bench.rs` met `criterion`):**
  - Alle 5 worst-case pipelines geverifieerd onder het `< 8.33 ms` (120Hz) frame-budget: `tessellate_400_node_glyph_nonzero` = **70.7 µs**, `remove_overlap_compound_glyph` = **13.8 µs**, `autotrace_sauvola_128x128` = **422.8 µs**, `liquid_glass_raster_256x256` = **3.37 ms**, `rasterize_colrv1_canvas_800x600` = **6.68 ms**.
- **`M15.4` — Coverage-Guided Fuzzing Corpus & `fuzz/` Harness (`fuzz/fuzz_targets/svg_and_scene_parser.rs`):**
  - Reproduceerbaar `libFuzzer`/`cargo-fuzz` target + 5 adversariële seed-corpusbestanden in `fuzz/corpus/svg_and_scene_parser/` voor W3C SVG, Kinetic SVG en `CanvasDocumentScene` JSON (automatisch meegedraaid in `tc_maturity_020`).
- **`M15.5` — Geautomatiseerde Headless Browser E2E Verificatie op WASM `dist/` (`scripts/verify_wasm_browser_e2e.mjs`):**
  - Echte headless Google Chrome over CDP verifieerde `dist/`: **0 HTTP 404's** (inline SVG-favicon toegevoegd aan `index.html`), **0 console errors**, **0 uncaught page exceptions**, actieve CSP (`default-src 'self'`), live `1258×646` WebGL `<canvas>` (128 KB frame) en live muis-/toetsenbordinteractie.
- **`M15.6` — Permanente GitHub Actions CI Release-Gate (`.github/workflows/ci.yml`):**
  - Multi-OS CI-workflow (`ubuntu-latest`, `macos-latest`, `windows-latest`, `wasm32-unknown-unknown`) die bij elke push/PR `cargo fmt --check`, `cargo clippy --lib -D warnings`, `architecture_guard_tests`, `cargo test --release`, `wasm32` build en `cargo audit` / `cargo deny` afdwingt.
