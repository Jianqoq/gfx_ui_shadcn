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

#[test]
fn registry_semantic_evidence_resolves_to_real_native_sources() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../upstream/manifest.json")).unwrap();
    let mut directories = vec![
        root.join("src"),
        root.join("tests"),
        root.join("cli/src"),
        root.join("cli/tests"),
    ];
    let mut functions = std::collections::BTreeMap::<String, usize>::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let source = std::fs::read_to_string(path).unwrap();
                for line in source.lines() {
                    if let Some(signature) = line.trim_start().strip_prefix("fn ") {
                        let name = signature.split(['(', '<', ' ']).next().unwrap();
                        *functions.entry(name.to_owned()).or_default() += 1;
                    }
                }
            }
        }
    }
    // Root cause: renamed checkable regressions remained listed as completion evidence.
    // A file reference must exist; a named function must resolve without ambiguity.
    let mut unresolved = Vec::new();
    for component in manifest["components"].as_array().unwrap() {
        for reference in component["semantic_tests"].as_array().unwrap() {
            let reference = reference.as_str().unwrap();
            if !root.join(reference).is_file() && functions.get(reference) != Some(&1) {
                unresolved.push(format!("{}: {reference}", component["name"]));
            }
        }
    }
    assert!(
        unresolved.is_empty(),
        "unresolved semantic evidence: {}",
        unresolved.join("; ")
    );
}

#[test]
fn documented_inventory_matches_current_module_status_and_evidence_counts() {
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../upstream/manifest.json")).unwrap();
    let document = include_str!("../docs/parity.md");
    let mut mismatches = Vec::new();
    for component in manifest["components"].as_array().unwrap() {
        let row = format!(
            "| {} | {} | {} | {} | {} |",
            component["name"].as_str().unwrap(),
            component["status"].as_str().unwrap(),
            component["native_module"].as_str().unwrap_or("-"),
            component["semantic_tests"].as_array().unwrap().len(),
            component["visual_captures"].as_array().unwrap().len()
        );
        if !document.lines().any(|line| line == row) {
            mismatches.push(row);
        }
    }
    // The documentation claimed a mirrored inventory, but late evidence updates left stale
    // counts (Badge said 4/24 while its manifest had 6/28). Compare every field of every entry.
    assert!(
        mismatches.is_empty(),
        "Documented inventory is stale; expected:\n{}",
        mismatches.join("\n")
    );
}
