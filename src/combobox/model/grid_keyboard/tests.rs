use super::*;
use crate::{
    combobox::{ComboboxEvents, row::RowOwner},
    direction::DirectionProvider,
    gfx_ui::{
        build::Widget, elements::Rect, macros::component, testing::with_build_context,
        var::StateCell,
    },
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};

#[component(hierarchy:root {amber berry cherry date elder fig})]
struct GridHost {
    #[child]
    root: Rect,
    #[child]
    amber: Rect,
    #[child]
    berry: Rect,
    #[child]
    cherry: Rect,
    #[child]
    date: Rect,
    #[child]
    elder: Rect,
    #[child]
    fig: Rect,
}

#[test]
fn grid_navigation_matches_the_browser_for_nested_rtl_rows_and_looping() {
    let source: Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/combobox-grid-browser.json"
    ))
    .unwrap();

    for profile in source["profiles"].as_array().unwrap() {
        with_build_context(|ctx| {
            let mut host = DirectionProvider::<GridHost>::build(ctx).unwrap();
            let rtl = profile["direction"] == "rtl";
            let direction = StateCell::new(if rtl { Direction::Rtl } else { Direction::Ltr });
            host.configure(ctx, Some(&direction)).unwrap();

            let host = &host.root;
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = ComboboxState::new(None::<String>);
            state.grid.set(true);
            state.loop_focus.set(profile["loop"].as_bool().unwrap());
            let highlights = Rc::new(RefCell::new(Vec::new()));
            let observed = highlights.clone();
            model
                .configure(
                    ctx,
                    &state,
                    ComboboxEvents {
                        on_item_highlighted: Some(Rc::new(move |value, event| {
                            if event.reason == ComboboxChangeReason::Keyboard {
                                observed.borrow_mut().push(value.cloned());
                            }
                            Ok(())
                        })),
                        ..Default::default()
                    },
                    None,
                    None,
                )
                .unwrap();

            let row_ids = [host.amber.id(), host.date.id(), host.elder.id()];
            let owners = [
                (&host.amber, "Amber", 0),
                (&host.berry, "Berry", 0),
                (&host.cherry, "Cherry", 0),
                (&host.date, "Date", 1),
                (&host.elder, "Elder", 2),
                (&host.fig, "Fig", 2),
            ];
            let _nodes: Vec<_> = owners
                .into_iter()
                .map(|(owner, label, row)| {
                    let node = Node::new(
                        ctx,
                        owner.as_ref(),
                        &model,
                        label.to_owned(),
                        label,
                        StateCell::new(label == "Berry"),
                    )
                    .unwrap();
                    if profile["rows"] == "authored" {
                        node.bind_row(&StateCell::new(Some(RowOwner(row_ids[row]))));
                    }
                    node
                })
                .collect();

            state.open.set(true);
            model.prepare(ctx).unwrap();
            let forward = if rtl {
                NamedKey::ArrowLeft
            } else {
                NamedKey::ArrowRight
            };
            let backward = if rtl {
                NamedKey::ArrowRight
            } else {
                NamedKey::ArrowLeft
            };
            for step in profile["steps"].as_array().unwrap() {
                let stage = step["stage"].as_str().unwrap();
                let key = match stage {
                    "highlight-first" | "vertical-down" | "vertical-next" => NamedKey::ArrowDown,
                    "vertical-up" => NamedKey::ArrowUp,
                    "towards-disabled" | "next-enabled" => forward,
                    "horizontal-previous" => backward,
                    "live-direction" => {
                        direction.set(if rtl { Direction::Ltr } else { Direction::Rtl });
                        forward
                    }
                    _ => panic!("unknown browser step {stage}"),
                };
                assert!(
                    super::super::tests::key(ctx, &model, key, false),
                    "{profile} {stage}"
                );
                assert_eq!(
                    json!(model.active_node().and_then(|node| node.value())),
                    step["active"],
                    "{profile} {stage}"
                );
                assert_eq!(
                    json!(highlights.take()),
                    step["highlights"],
                    "{profile} {stage}"
                );
            }
        });
    }
}
