//! Logical option ownership must survive popup collapse and distinguish inline hidden rows.
#[path = "../examples/support/native_select_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationNodeId, AutomationSnapshot, SemanticRole},
        testing::with_build_context,
    },
    theme::{FONT_INTER, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
fn structure(snapshot: &AutomationSnapshot, id: AutomationNodeId) -> Vec<Value> {
    let n = snapshot.node(id).unwrap();
    let children: Vec<_> = n
        .children
        .iter()
        .flat_map(|id| structure(snapshot, *id))
        .collect();
    let role = match n.role {
        SemanticRole::ComboBox => "combobox",
        SemanticRole::ListBox => "listbox",
        SemanticRole::Group => "group",
        SemanticRole::ListBoxOption | SemanticRole::MenuListOption => "option",
        SemanticRole::MenuListPopup => "MenuListPopup",
        _ => return children,
    };
    vec![
        json!({"role":role,"key":n.automation_id,"name":n.name.as_deref().unwrap_or(""),"children":children}),
    ]
}
fn browser_structure(n: &Value) -> Value {
    json!({"role":n["role"],"key":n["key"],"name":n["name"],"children":n["children"].as_array().unwrap().iter().map(browser_structure).collect::<Vec<_>>()})
}
#[test]
fn real_selects_preserve_browser_logical_ownership_across_collapse_mode_and_removal() {
    let oracle: Value = serde_json::from_str(include_str!(
        "fixtures/native-select-accessibility-browser.json"
    ))
    .unwrap();
    for (field, bytes) in [
        (
            "case_sha256",
            include_bytes!("fixtures/native-select-cases.json").as_slice(),
        ),
        (
            "source_sha256",
            include_bytes!("../upstream/base/native-select.tsx").as_slice(),
        ),
        (
            "host_sha256",
            include_bytes!("../reference/native-selects.tsx").as_slice(),
        ),
        (
            "capture_sha256",
            include_bytes!("../reference/capture-native-select-accessibility.mjs").as_slice(),
        ),
    ] {
        assert_eq!(
            oracle[field],
            format!("{:x}", Sha256::digest(bytes)),
            "{field}"
        );
    }
    let specs: Value =
        serde_json::from_str(include_str!("fixtures/native-select-cases.json")).unwrap();
    for report in oracle["reports"].as_array().unwrap() {
        let spec = specs
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["name"] == report["name"])
            .unwrap();
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut scene = fixture::Case::build(ctx).unwrap();
            scene.configure(ctx, &Theme::default(), spec).unwrap();
            let mut identities = std::collections::HashMap::new();
            for phase in report["phases"].as_array().unwrap() {
                let op = phase["op"].as_str().unwrap();
                if op == "single-owner" {
                    scene.select.context().state().unwrap().multiple.set(false);
                } else if op != "initial" {
                    let f = scene.popup_mutations.borrow()[op].clone();
                    f().unwrap();
                }
                let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
                let root = snapshot.unique_node_by_automation_id("select").unwrap();
                for n in &snapshot.nodes {
                    if let Some(key) = &n.automation_id
                        && let Some(previous) = identities.insert(key.clone(), n.id)
                    {
                        assert_eq!(previous, n.id, "{} / {op} replaced {key}", report["name"]);
                    }
                    if matches!(
                        n.role,
                        SemanticRole::MenuListOption | SemanticRole::ListBoxOption
                    ) {
                        assert_eq!(
                            n.role,
                            if root.role == SemanticRole::ComboBox {
                                SemanticRole::MenuListOption
                            } else {
                                SemanticRole::ListBoxOption
                            }
                        );
                        if root.role == SemanticRole::ComboBox {
                            assert_eq!(
                                n.bounds,
                                gfx_ui_shadcn::gfx_ui::semantics::AutomationBounds::default()
                            );
                            assert!(!n.clickable && !n.invokable && !n.value_settable);
                        }
                    }
                }

                assert_eq!(
                    structure(&snapshot, root.id),
                    [browser_structure(&phase["tree"])],
                    "{} / {op}",
                    report["name"]
                );
            }
        });
    }
}
