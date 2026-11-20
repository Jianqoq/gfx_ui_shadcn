#[path = "../examples/support/button_group_separator_fixture.rs"]
mod fixture;
#[path = "support/context.rs"]
mod font_context;
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button_group::Orientation,
    gfx_ui::{
        build::Widget,
        semantics::{SemanticOrientation, SemanticRole},
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

#[test]
fn grouped_separator_retains_the_authored_root_and_tracks_the_browser_selectors() {
    let source: Value =
        serde_json::from_str(include_str!("fixtures/button-group-separator-browser.json")).unwrap();
    for profile in source["profiles"].as_array().unwrap() {
        font_context::with_fonts(|ctx| {
            let theme = Theme::new(
                if profile["mode"] == "dark" {
                    Mode::Dark
                } else {
                    Mode::Light
                },
                if profile["style"] == "vega" {
                    Style::Vega
                } else {
                    Style::Nova
                },
            );
            let orientation = if profile["orientation"] == "vertical" {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            };
            let state = fixture::DividerState::default();
            let mut scene = fixture::Scene::build(ctx).unwrap();
            scene.configure(ctx, &theme, orientation, &state).unwrap();
            let mut identities = None;
            let states = profile["states"].as_array().unwrap();
            for phase in states.iter().chain(&states[..1]) {
                let index = phase["phase"].as_u64().unwrap() as u8;
                state.select(index);
                let snapshot = frames::idle(scene.as_mut(), ctx, (480., 290.)).unwrap();
                let origin = snapshot
                    .unique_node_by_automation_id(fixture::GROUP)
                    .unwrap()
                    .bounds;
                let mut actual_ids = Vec::new();
                for part in phase["parts"].as_array().unwrap() {
                    let id = part["id"].as_str().unwrap();
                    let node = snapshot.unique_node_by_automation_id(id).unwrap();
                    actual_ids.push(node.id);
                    let bounds = node.bounds;
                    let actual = [
                        bounds.x - origin.x,
                        bounds.y - origin.y,
                        bounds.width,
                        bounds.height,
                    ];
                    let expected: [f32; 4] =
                        serde_json::from_value(part["bounds"].clone()).unwrap();
                    assert_eq!(
                        actual, expected,
                        "{}/{}/{} phase {index} {id}",
                        profile["style"], profile["mode"], profile["orientation"]
                    );
                    let role = match part["role"].as_str() {
                        Some("separator") => SemanticRole::Separator,
                        Some("group") => SemanticRole::Group,
                        _ => SemanticRole::Button,
                    };
                    let axis = match part["accessible"].as_str() {
                        Some("vertical") => Some(SemanticOrientation::Vertical),
                        Some("horizontal") => Some(SemanticOrientation::Horizontal),
                        _ => None,
                    };
                    assert_eq!(node.role, role);
                    assert_eq!(node.orientation, axis);
                    if role == SemanticRole::Separator {
                        assert!(!node.focusable && !node.invokable);
                    }
                }
                let authored = snapshot
                    .unique_node_by_automation_id(fixture::AUTHORED)
                    .unwrap();
                let label = snapshot
                    .unique_node_by_automation_id(fixture::LABEL)
                    .unwrap();
                assert_eq!(authored.name.as_deref(), Some("Custom divider"));
                assert!(authored.focusable);
                assert_eq!(label.parent, Some(authored.id));
                if let Some(identities) = &identities {
                    assert_eq!(&actual_ids, identities);
                } else {
                    identities = Some(actual_ids);
                }
            }
        });
    }
}
