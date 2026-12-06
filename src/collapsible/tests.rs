use super::*;
use crate::data::{Attributes, DataAttributes, Reading};
use gfx_ui::{
    build::Widget,
    elements::Rect,
    testing::with_build_context,
    var::{State, StateCell},
};
use serde_json::{Value, json};
use std::rc::Rc;

#[component(hierarchy:root {trigger panel})]
struct Disclosure {
    #[child]
    root: Collapsible,
    #[child]
    trigger: DataAttributes<CollapsibleTrigger>,
    #[child]
    panel: DataAttributes<CollapsibleContent>,
}

#[test]
fn collapsible_source_attributes_follow_root_state_and_panel_presence() {
    with_build_context(|ctx| {
        let mut disclosure = Disclosure::build(ctx).unwrap();
        let state = CollapsibleState::default();
        let own_disabled = StateCell::new(true);
        disclosure
            .root
            .configure(ctx, &state, Default::default())
            .unwrap();
        let root = disclosure.root.context();
        disclosure
            .trigger
            .root
            .configure(
                ctx,
                &root,
                CollapsibleTriggerProps {
                    disabled_source: Some(&own_disabled),
                    ..Default::default()
                },
            )
            .unwrap();
        let keep_mounted = StateCell::new(false);
        let hidden_until_found = StateCell::new(false);
        disclosure
            .panel
            .root
            .configure::<Rect, _>(
                ctx,
                &root,
                CollapsibleContentProps {
                    keep_mounted_source: Some(&keep_mounted),
                    hidden_until_found_source: Some(&hidden_until_found),
                    ..Default::default()
                },
                |_, _| Ok(()),
            )
            .unwrap();
        let authored = State::new(Attributes::default().with("caller", "content"));
        disclosure.panel.configure(ctx, &authored).unwrap();

        let index = Reading::new(
            ctx,
            Rc::downgrade(&disclosure.get_base().get_redraw_signal()),
        );
        let root_id = disclosure.root.id();
        let trigger = disclosure.trigger.id();
        let panel = disclosure.panel.id();
        let present = |id, key| index.matches(ctx, id, key, "");
        assert!(index.matches(ctx, root_id, "slot", "collapsible"));
        assert!(index.matches(ctx, trigger, "slot", "collapsible-trigger"));
        assert!(present(root_id, "closed"));
        assert!(!present(trigger, "disabled")); // Trigger-only disable is ARIA, not the data flag.
        assert!(!present(trigger, "panel-open"));
        assert_eq!(index.value(ctx, panel, "caller"), None);

        state.disabled.set(true);
        own_disabled.set(false);
        assert!(present(root_id, "disabled"));
        assert!(present(trigger, "disabled")); // Root disabled remains with an enabled Trigger.
        let revision = index.revision();
        own_disabled.set(true);
        own_disabled.set(false);
        assert_eq!(index.revision(), revision);
        state.open.set(true);
        assert!(present(root_id, "open"));
        assert!(!present(root_id, "closed"));
        assert!(present(trigger, "panel-open"));
        assert!(!present(trigger, "open"));
        assert!(index.matches(ctx, panel, "slot", "collapsible-content"));
        assert!(present(panel, "open"));
        assert!(present(panel, "disabled"));
        assert!(index.matches(ctx, panel, "caller", "content"));

        keep_mounted.set(true);
        state.open.set(false);
        assert!(present(panel, "closed"));
        assert!(!present(panel, "open"));
        assert!(!present(trigger, "panel-open"));
        assert!(index.matches(ctx, panel, "caller", "content"));
        hidden_until_found.set(true);
        keep_mounted.set(false);
        state.disabled.set(false);
        assert!(present(panel, "closed"));
        assert!(!present(panel, "disabled"));
        assert!(!present(trigger, "disabled"));
        hidden_until_found.set(false);
        assert_eq!(index.value(ctx, panel, "slot"), None);
        assert_eq!(index.value(ctx, panel, "caller"), None);

        authored.set(
            Attributes::default()
                .with("slot", "authored-panel")
                .without("open"),
        );
        state.open.set(true);
        assert!(index.matches(ctx, panel, "slot", "authored-panel"));
        assert!(!present(panel, "open"));
        authored.set(Attributes::default());
        assert!(index.matches(ctx, panel, "slot", "collapsible-content"));
        assert!(present(panel, "open"));

        let replacement = CollapsibleState::default();
        disclosure
            .root
            .configure(ctx, &replacement, Default::default())
            .unwrap();
        state.disabled.set(true);
        assert!(present(root_id, "closed"));
        assert!(!present(trigger, "disabled"));
        assert!(!index.is_mounted(ctx, panel));
    });
}

#[test]
fn collapsible_part_attributes_match_the_pinned_browser_states() {
    let cases: Vec<Value> =
        serde_json::from_str(include_str!("../../tests/fixtures/collapsible-cases.json")).unwrap();
    let browser: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/collapsible-attributes-browser.json"
    ))
    .unwrap();
    for case in cases {
        with_build_context(|ctx| {
            let mut disclosure = Disclosure::build(ctx).unwrap();
            let flag = |key: &str| case[key].as_bool().unwrap_or(false);
            let state = if flag("controlled") {
                CollapsibleState::controlled(StateCell::new(false))
            } else {
                CollapsibleState::new(flag("open"))
            };
            state.disabled.set(flag("disabled"));
            let veto = flag("veto");
            let events = CollapsibleEvents::new(move |_, event| {
                if veto {
                    event.cancel();
                }
                Ok(())
            });
            disclosure.root.configure(ctx, &state, events).unwrap();
            let root = disclosure.root.context();
            disclosure
                .trigger
                .root
                .configure(
                    ctx,
                    &root,
                    CollapsibleTriggerProps {
                        disabled: case["triggerDisabled"].as_bool(),
                        ..Default::default()
                    },
                )
                .unwrap();
            disclosure
                .panel
                .root
                .configure::<Rect, _>(
                    ctx,
                    &root,
                    CollapsibleContentProps {
                        keep_mounted: flag("keep"),
                        hidden_until_found: flag("found"),
                        ..Default::default()
                    },
                    |_, _| Ok(()),
                )
                .unwrap();
            let index = Reading::new(
                ctx,
                Rc::downgrade(&disclosure.get_base().get_redraw_signal()),
            );
            let name = &case["id"];
            for row in browser.iter().filter(|row| &row["name"] == name) {
                match row["step"].as_str().unwrap() {
                    "initial" => {}
                    "opened" | "unchanged" => {
                        root.request_open(true).unwrap();
                    }
                    "closed" => {
                        root.request_open(false).unwrap();
                    }
                    "revealed" => {
                        disclosure.panel.root.context().reveal().unwrap();
                    }
                    step => panic!("unknown browser fixture step {step}"),
                }
                for (part, id) in [
                    ("root", disclosure.root.id()),
                    ("trigger", disclosure.trigger.id()),
                    ("panel", disclosure.panel.id()),
                ] {
                    let expected = &row[part];
                    assert_eq!(
                        index.is_mounted(ctx, id),
                        !expected.is_null(),
                        "{name}/{part} source presence"
                    );
                    for key in ["slot", "open", "closed", "panel-open", "disabled"] {
                        assert_eq!(
                            json!(index.value(ctx, id, key)),
                            expected[format!("data-{key}")],
                            "{name}/{}/{part}/{key}",
                            row["step"]
                        );
                    }
                }
            }
        });
    }
}
