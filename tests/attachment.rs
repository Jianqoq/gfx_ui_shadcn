//! Geometry assertions derive from actual pinned Source captures, not native recipe constants.
#[path = "support/context.rs"]
mod context;
#[path = "../examples/support/attachment_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::build::Widget,
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;
#[test]
fn native_attachment_geometry_matches_actual_source_at_all_sizes_and_live_file_states() {
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/attachment-browser.json")).unwrap();
    for report in reference["reports"].as_array().unwrap() {
        context::with_fonts(|c| {
            let theme = Theme::new(
                if report["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if report["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            let mut s = fixture::Case::build(c).unwrap();
            s.configure(c, &theme).unwrap();
            for expected in report["phases"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|p| p["name"] != "activated")
            {
                let command = expected["name"].as_str().unwrap();
                if command == "resize" {
                    s.fixture.apply("reset");
                }
                s.fixture.apply(command);
                frames::idle(s.as_mut(), c, (900., 900.)).unwrap();
                let actual = s.fixture.read(c).unwrap();
                let boxes = actual["boxes"].as_array().unwrap();
                assert_eq!(
                    boxes.len(),
                    expected["snapshot"]["boxes"].as_array().unwrap().len()
                );
                for b in expected["snapshot"]["boxes"].as_array().unwrap() {
                    let a = boxes.iter().find(|a| a["name"] == b["name"]).unwrap();
                    for field in ["x", "y", "width", "height"] {
                        let delta = (a[field].as_f64().unwrap() - b[field].as_f64().unwrap()).abs();
                        assert!(
                            delta <= 0.07,
                            "{command} {} {field}: native {} source {}",
                            b["name"],
                            a[field],
                            b[field]
                        );
                    }
                }
            }
        });
    }
}

#[test]
fn attachment_browser_reference_keeps_hash_verified_source_and_all_theme_cases() {
    use sha2::{Digest, Sha256};
    let reference: Value =
        serde_json::from_str(include_str!("fixtures/attachment-browser.json")).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (file, hash) in reference["sources"].as_object().unwrap() {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(file)).unwrap())
            ),
            hash.as_str().unwrap(),
            "{file}"
        );
    }
    assert_eq!(reference["reports"].as_array().unwrap().len(), 4);
}
