use sha2::{Digest, Sha256};
use std::path::Path;

#[test]
fn official_modal_notification_reference_keeps_source_hashes_and_modal_ownership() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/sonner-modal-browser.json")).unwrap();
    for (name, expected) in oracle["sources"].as_object().unwrap() {
        assert_eq!(
            format!(
                "{:x}",
                Sha256::digest(std::fs::read(root.join(name)).unwrap())
            ),
            expected.as_str().unwrap(),
            "{name}"
        );
    }
    let cases = oracle["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 2);
    for (case, mode) in cases.iter().zip(["light", "dark"]) {
        assert_eq!(case["mode"], mode);
        assert_eq!(case["copies"], 1);
        assert_eq!(case["errors"], serde_json::json!([]));
        for key in ["toastClosed", "dialogPreserved", "backgroundRestored"] {
            assert_eq!(case[key], true);
        }
        let before = case["before"].as_str().unwrap();
        assert!(before.contains("Copy") && before.contains("Close toast"));
        for phase in ["before", "after"] {
            let snapshot = case[phase].as_str().unwrap();
            assert!(snapshot.contains("dialog \"Chart settings\""));
            assert!(
                !snapshot.contains("Background action"),
                "background must stay isolated"
            );
        }
    }
}
