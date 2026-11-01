use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, path::Path};

#[test]
fn entire_official_registry_is_pinned_and_hash_verified() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../upstream/manifest.json")).unwrap();
    let entries = manifest["components"].as_array().unwrap();
    assert_eq!(entries.len(), 64);
    let mut names = BTreeSet::new();
    for entry in entries {
        assert!(names.insert(entry["name"].as_str().unwrap()));
        let exports = entry["exports"].as_array().unwrap();
        assert!(
            !exports.is_empty(),
            "{}: public runtime exports are missing",
            entry["name"]
        );
        let unique = exports
            .iter()
            .map(|name| name.as_str().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(unique.len(), exports.len());
        for recipe in entry["recipe_exports"].as_array().unwrap() {
            assert!(unique.contains(recipe.as_str().unwrap()));
        }
        let bytes = std::fs::read(root.join(entry["source"].as_str().unwrap())).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(&bytes)),
            entry["sha256"].as_str().unwrap()
        );
    }
    for (source, hash) in manifest["supporting_sources"].as_object().unwrap() {
        let bytes = std::fs::read(root.join(source)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(bytes)),
            hash.as_str().unwrap(),
            "{source}"
        );
    }
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("gfx_components"));
}
