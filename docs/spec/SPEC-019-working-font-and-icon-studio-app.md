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
    F5["Fase 5 (M5.1-M5.4)<br/>Bestands-I/O & Persistentie:<br/>.grafia.json, W3C .svg Download/Open<br/>& LocalStorage Auto-Save"]
    F6["Fase 6 (M6.1-M6.4)<br/>S9 Ultra / S25 Ultra PWA<br/>& S-Pen 6-DoF Hardware-Koppeling"]
    F1 --> F2 --> FR --> F3 --> F4 --> F5 --> F6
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

### Fase 6 — S9 Ultra / S25 Ultra PWA & S-Pen 6-DoF Afronding (`M6.1` – `M6.4`)
- **`M6.1` — Web App Manifest (`manifest.json`) & Fullscreen Tablet-Integratie:** Installeerbaar op het startscherm van de Tab S9 Ultra en S25 Ultra zonder browser-adresbalk.
- **`M6.2` — S-Pen 6-DoF Druk & Tilt Live-Koppeling:** Directe doorvoer van W3C `PointerEvent` `pressure` en `tiltX/Y` naar het Kalligrafie-Penseel en Variabele Lijndikte.
- **`M6.3` — S-Pen Palm-Rejection & Hover-Uitlegballonnetjes:** Automatische touch-negering tijdens actieve stylus-hover/contact.
- **`M6.4` — Patrix 2 Ervarings-Harvest & E2E Benchmark:** Vastleggen van alle bewezen UI/UX- en architectuurpatronen uit de werkende `grafia` studio voor directe overname in **Patrix 2**.
