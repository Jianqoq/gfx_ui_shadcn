use super::*;
use crate::{
    combobox::{Combobox, ComboboxInput, ComboboxItem, ComboboxItemProps, ComboboxList},
    test_frames::idle,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    elements::Rect, layout::StyleExt, macros::component, prelude::*, testing::with_build_context,
};
use serde_json::{Value, json};

#[component(hierarchy:root {combo editor})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
}

fn label(value: &str) -> String {
    match value {
        "A" => "Display Alpha",
        "B" => "Display Beta",
        "C" => "Display Charlie",
        "G" => "Display Greek",
        _ => unreachable!(),
    }
    .to_owned()
}

fn wire(value: &str) -> String {
    match value {
        "A" => "sku-a",
        "B" => "sku-b",
        "C" => "shared",
        "G" => "ΟΣ",
        _ => unreachable!(),
    }
    .to_owned()
}

fn make(ctx: &mut BuildContext, kind: &str) -> (Box<Host>, ComboboxState, Rc<RefCell<Vec<Value>>>) {
    let theme = Theme::default();
    theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    theme.provide_window_text_style(ctx).unwrap();
    let mut host = Host::build(ctx).unwrap();
    host.root.width(px(480.)).height(px(420.));
    let initial = if kind == "multiple" {
        ComboboxSelection::Multiple(vec!["A".to_owned()])
    } else {
        ComboboxSelection::Single(None)
    };
    let mut state =
        ComboboxState::with_serializers(initial, |value| label(value), |value| wire(value));
    state.read_only.set(kind == "readonly");
    state.disabled.set(kind == "disabled");
    if kind == "limit" {
        state.limit.set(Some(1));
    }
    let controlled = kind.starts_with("controlled").then(|| state.value.clone());
    if let Some(value) = &controlled {
        state = state.with_controlled_value(value.clone());
    }
    let values = ["A", "B", "C", "G"].map(str::to_owned);
    let items = State::new(values.to_vec());
    let events = Rc::new(RefCell::new(Vec::new()));
    let selection = events.clone();
    let query = events.clone();
    let cancel = kind == "cancelled";
    let publishes = kind == "controlled";
    host.combo
        .configure(
            ctx,
            &state,
            ComboboxEvents {
                on_value_change: Some(Rc::new(move |change| {
                    assert_eq!(change.reason, ComboboxChangeReason::None);
                    let value = match change.value {
                        ComboboxSelection::Single(Some(value)) => value,
                        _ => panic!("autofill normally selects a scalar"),
                    };
                    selection
                        .borrow_mut()
                        .push(json!({"type": "selection", "value": value, "reason": "none"}));
                    if cancel {
                        change.cancel();
                    }
                    if publishes && let Some(controlled) = &controlled {
                        controlled.set(change.value.clone());
                    }
                    Ok(())
                })),
                on_input_value_change: Some(Rc::new(move |change| {
                    assert_eq!(change.reason, ComboboxChangeReason::None);
                    query
                        .borrow_mut()
                        .push(json!({"type": "query", "value": change.value, "reason": "none"}));
                    Ok(())
                })),
                ..Default::default()
            },
            (!kind.starts_with("static")).then_some(&items),
            Some("en-US"),
        )
        .unwrap();
    let combo = host.combo.context();
    host.editor
        .configure(ctx, &theme, &combo, Default::default())
        .unwrap();
    let disabled_case = kind == "disabled-option";
    let body_theme = theme.clone();
    host.combo
        .set_content::<ComboboxList, _>(
            ctx,
            &theme,
            Default::default(),
            move |popup, ctx, combo| {
                let list = popup.body_mut();
                list.configure(ctx, &body_theme, combo)?;
                for (value, label) in [
                    ("A", "Rendered One"),
                    ("B", "Rendered Two"),
                    ("C", "sku-a"),
                    ("G", "Rendered Four"),
                ] {
                    let theme = body_theme.clone();
                    let combo = combo.clone();
                    let disabled = StateCell::new(disabled_case && value == "B");
                    list.body_mut()
                        .handle()
                        .push_with::<ComboboxItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &combo,
                                ComboboxItemProps {
                                    value: value.to_owned(),
                                    label,
                                    disabled: Some(&disabled),
                                },
                            )
                        })
                        .expect("queue authored option");
                }
                Ok(())
            },
        )
        .unwrap();
    idle(host.as_mut(), ctx, (480., 420.)).unwrap();
    if kind == "filtered" || disabled_case {
        combo.open().unwrap();
        if kind == "filtered" {
            state.input_value.set("Display Alpha".to_owned());
        }
        idle(host.as_mut(), ctx, (480., 420.)).unwrap();
    }
    events.borrow_mut().clear();
    (host, state, events)
}

#[test]
fn native_host_fill_matches_all_official_hidden_input_replacement_states() {
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/combobox-autofill-browser.json"
    ))
    .unwrap();
    for case in source {
        with_build_context(|ctx| {
            let kind = case["kind"].as_str().unwrap();
            let (mut host, state, events) = make(ctx, kind);
            let combo = host.combo.context();
            // A prevented host event never invokes the explicit fill entry point.
            if kind != "prevented" {
                combo
                    .apply_autofill(ctx, case["payload"].as_str().unwrap())
                    .unwrap();
            }
            idle(host.as_mut(), ctx, (480., 420.)).unwrap();
            assert_eq!(json!(*events.borrow()), case["events"], "{kind} events");
            assert_eq!(
                &*state.input_value.get_ref(),
                case["editor"].as_str().unwrap(),
                "{kind} editor"
            );
            assert_eq!(
                state.open.get_val(),
                case["expanded"].as_bool().unwrap(),
                "{kind} open"
            );
            assert_eq!(
                combo.model().unwrap().0.list.get().is_some(),
                case["listMounted"].as_bool().unwrap(),
                "{kind} mount"
            );
        });
    }
}

#[test]
fn a_later_fill_or_editor_publication_supersedes_the_queued_rendered_lookup() {
    with_build_context(|ctx| {
        let (mut host, state, events) = make(ctx, "wire");
        let combo = host.combo.context();
        combo.apply_autofill(ctx, "Rendered Two").unwrap();
        combo.apply_autofill(ctx, "\r\nSku-A\n").unwrap();
        idle(host.as_mut(), ctx, (480., 420.)).unwrap();
        assert_eq!(state.value.get_ref().values(), &["A"]);
        assert_eq!(events.borrow().len(), 2);
        assert!(combo.model().unwrap().0.list.get().is_none());

        events.borrow_mut().clear();
        combo.apply_autofill(ctx, "Rendered Two").unwrap();
        state.input_value.set("external edit".to_owned());
        idle(host.as_mut(), ctx, (480., 420.)).unwrap();
        assert_eq!(state.value.get_ref().values(), &["A"]);
        assert_eq!(&*state.input_value.get_ref(), "external edit");
        assert!(events.borrow().is_empty());
    });
}

#[test]
fn a_serializer_that_replaces_the_catalog_cannot_publish_a_stale_option() {
    with_build_context(|ctx| {
        let (mut host, mut state, events) = make(ctx, "wire");
        let combo = host.combo.context();
        let config = combo.model().unwrap().config().unwrap();
        let items = config.items.unwrap();
        let replace_items = items.clone();
        state.wire = Rc::new(move |item| {
            if item == "B" {
                replace_items.set(vec!["A".to_owned()]);
            }
            wire(item)
        });
        host.combo
            .configure(ctx, &state, config.events, Some(&items), Some("en-US"))
            .unwrap();
        combo.apply_autofill(ctx, "sku-b").unwrap();
        idle(host.as_mut(), ctx, (480., 420.)).unwrap();
        assert!(state.value.get_ref().values().is_empty());
        assert!(events.borrow().is_empty());
        assert_eq!(items.get_ref().as_slice(), &["A"]);
    });
}
