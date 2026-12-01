//! Coverage-Guided libFuzzer Target for `grafia` SVG & `CanvasDocumentScene` Parsers
//! (`SPEC-019` Fase 15 `M15.4`).
//! Run on nightly with: `cargo +nightly fuzz run svg_and_scene_parser`.

#![no_main]

use grafia::core::{import_kinetic_symbol_svg, import_w3c_icon_svg, CanvasDocumentScene};
use grafia::{GrafiaCanvasState, GrafiaTheme};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 65_536 {
        return;
    }
    let text = String::from_utf8_lossy(data);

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
        let mut state = GrafiaCanvasState::new(GrafiaTheme::sonoma_default());
        state.load_document_scene(scene);
        assert!(state.validate_invariants().is_ok());
    }
});
