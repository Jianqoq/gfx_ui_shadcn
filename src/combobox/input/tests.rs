use super::*;
use crate::{
    combobox::{
        Combobox, ComboboxItem, ComboboxItemProps, ComboboxList, ComboboxState, ComboboxTrigger,
    },
    test_frames::idle,
    theme::FONT_INTER,
};
use gfx_ui::{
    elements::Rect,
    semantics::{SemanticPopup, SemanticRole},
    testing::with_build_context,
};
use serde_json::Value;

#[component(hierarchy:root {combo external trigger})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    combo: Combobox,
    #[child]
    external: ComboboxInput,
    #[child]
    trigger: ComboboxTrigger,
}

#[component(hierarchy:root {input list})]
struct PopupBody {
    #[child]
    root: Rect,
    #[child]
    input: ComboboxInput,
    #[child]
    list: ComboboxList,
}

#[test]
fn omitted_addon_buttons_are_absent_from_visible_native_semantics() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut host = Host::build(ctx).unwrap();
        host.root.width(px(480.)).height(px(420.));
        let state = ComboboxState::<String>::new(None);
        host.combo
            .configure(ctx, &state, Default::default(), None, None)
            .unwrap();
        let combo = host.combo.context();
        for (show_trigger, show_clear) in [(false, false), (true, false), (true, true)] {
            host.external
                .configure(
                    ctx,
                    &theme,
                    &combo,
                    ComboboxInputProps {
                        show_trigger,
                        show_clear,
                        ..Default::default()
                    },
                )
                .unwrap();
            for selected in [false, true, false] {
                state.value.set(super::super::ComboboxSelection::Single(
                    selected.then(|| "Apple".to_owned()),
                ));
                let tree = idle(host.as_mut(), ctx, (480., 420.)).unwrap();
                let visible = |name| {
                    tree.nodes.iter().any(|node| {
                        node.visible && node.focusable && node.name.as_deref() == Some(name)
                    })
                };
                assert_eq!(
                    visible("Show options"),
                    show_trigger && !(show_clear && selected)
                );
                assert_eq!(visible("Clear"), show_clear && selected);
            }
        }
    });
}

#[test]
fn native_input_disclosure_publishes_source_role_and_controls() {
    let browser: Value = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-disclosure-browser.json"
    ))
    .unwrap();
    for portal in [false, true] {
        with_build_context(|ctx| {
            let theme = Theme::default();
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let state = ComboboxState::<String>::new(None);
            state.required.set(true);
            let mut host = Host::build(ctx).unwrap();
            host.root.width(px(480.)).height(px(420.));
            host.combo
                .configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let combo = host.combo.context();
            let body_theme = theme.clone();
            host.combo
                .set_content::<PopupBody, _>(
                    ctx,
                    &theme,
                    Default::default(),
                    move |popup, ctx, combo| {
                        let body = popup.body_mut();
                        body.list.configure(ctx, &body_theme, combo)?;
                        for value in ["Apple", "Banana"] {
                            let theme = body_theme.clone();
                            let combo = combo.clone();
                            body.list
                                .body_mut()
                                .handle()
                                .push_with::<ComboboxItem, _>(move |item, ctx| {
                                    item.configure(
                                        ctx,
                                        &theme,
                                        &combo,
                                        ComboboxItemProps::new(value.to_owned(), value),
                                    )
                                })
                                .expect("queue disclosure fixture option");
                        }
                        if portal {
                            body.input
                                .configure(ctx, &body_theme, combo, Default::default())?;
                        }
                        Ok(())
                    },
                )
                .unwrap();
            if portal {
                host.trigger
                    .configure(ctx, &theme, &combo, Default::default())
                    .unwrap();
                combo.open().unwrap();
            } else {
                host.external
                    .configure(ctx, &theme, &combo, Default::default())
                    .unwrap();
            }

            let steps = if portal {
                vec![&browser["portal-open"][0]]
            } else {
                vec![
                    &browser["external"][0],
                    &browser["external"][3],
                    &browser["external"][5],
                ]
            };
            for step in steps {
                let button = &step["button"];
                let expanded = button["expanded"].as_bool().unwrap();
                if expanded {
                    combo.open().unwrap();
                } else {
                    combo.close().unwrap();
                }
                let tree = idle(host.as_mut(), ctx, (480., 420.)).unwrap();
                let actual = tree
                    .nodes
                    .iter()
                    .find(|node| node.visible && node.name.as_deref() == Some("Show options"))
                    .expect("the rendered native disclosure");
                let expected = if button["role"] == "combobox" {
                    SemanticRole::ComboBox
                } else {
                    SemanticRole::Button
                };
                assert_eq!(actual.role, expected, "{portal} {}", step["action"]);
                let popup = if button["popup"] == "dialog" {
                    SemanticPopup::Dialog
                } else {
                    SemanticPopup::ListBox
                };
                assert_eq!(actual.has_popup, Some(popup));
                assert_eq!(actual.expanded, Some(expanded));
                assert_eq!(
                    actual.required,
                    (button["required"] == "true").then_some(true)
                );
                let controls = actual
                    .controls
                    .iter()
                    .map(|id| tree.node(*id).unwrap().role)
                    .collect::<Vec<_>>();
                let expected_controls = match button["controls"].as_str() {
                    Some("combobox-list") => vec![SemanticRole::ListBox],
                    Some("combobox-content") => vec![SemanticRole::Dialog],
                    _ => vec![],
                };
                assert_eq!(controls, expected_controls);
            }
        });
    }
}
