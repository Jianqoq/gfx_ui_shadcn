//! Native fixtures use exact hash-locked official SVG geometry, not copied path strings.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn native_command_asset_matches_the_locked_official_geometry() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let oracle: Value = serde_json::from_str(include_str!("fixtures/lucide-icons.json")).unwrap();
    assert_eq!(oracle["version"], "0.474.0");
    for (path, expected) in oracle["source_hashes"].as_object().unwrap() {
        let bytes = std::fs::read(root.join(path)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            expected.as_str().unwrap(),
            "{path}"
        );
    }
    let asset = include_str!("../assets/lucide/command.svg");
    // This markup comes from the unmodified official React component, not the native renderer.
    // The old copied -3 -3 arc passed every layout-box check but failed this exact geometry oracle.
    assert_eq!(
        asset.trim(),
        oracle["svg"].as_str().unwrap().trim(),
        "Native Command geometry differs from the locked official export"
    );
    gfx_ui_shadcn::gfx_ui::elements::SvgDocument::parse(asset, gfx_ui_shadcn::gfx_ui::Color::BLACK)
        .unwrap();
}
