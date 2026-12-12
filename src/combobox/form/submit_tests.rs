use crate::{
    combobox::{
        Combobox, ComboboxEvents, ComboboxInput, ComboboxItem, ComboboxItemProps, ComboboxList,
        ComboboxSelection, ComboboxState,
    },
    form::{FieldProps, Form, FormEvents},
    input::{Input, InputState},
    test_frames::idle,
    text_field::TextKeyInput,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    build::Widget,
    elements::Rect,
    input::{Key, MouseButton, NamedKey},
    interaction::component_event::ActivationSource,
    layout::StyleExt,
    macros::component,
    prelude::*,
    testing::with_build_context,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc};

#[component(hierarchy:root {form {notes combo editor}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    notes: Input,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
}

#[test]
fn explicit_combobox_submission_uses_the_published_value_and_normal_form_validation() {
    let mut profiles: Vec<Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-form-browser.json"
    ))
    .unwrap();
    profiles.extend(
        serde_json::from_str::<Vec<Value>>(include_str!(
            "../../../tests/fixtures/combobox-submit-browser.json"
        ))
        .unwrap(),
    );
    for profile in profiles {
        with_build_context(|ctx| {
            let kind = profile["kind"].as_str().unwrap();
            let theme = Theme::default();
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let mut host = Host::build(ctx).unwrap();
            host.root
                .width(px(480.))
                .height(px(420.))
                .flex_direction(flex_column());
            let events = Rc::new(RefCell::new(Vec::new()));
            let submitted = events.clone();
            host.form
                .configure(
                    ctx,
                    Default::default(),
                    FormEvents {
                        on_submit: Some(Rc::new(move |data, _| {
                            submitted
                                .borrow_mut()
                                .push(json!({"type": "submit", "data": data.entries}));
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            host.notes
                .configure(
                    ctx,
                    &theme,
                    &InputState::new("example"),
                    Default::default(),
                    Default::default(),
                )
                .unwrap();
            let form = host.form.context();
            form.bind(
                ctx,
                host.notes.as_ref(),
                FieldProps {
                    name: Some("notes"),
                },
            )
            .unwrap();

            let initial = match kind {
                "empty" | "cancelled-empty" => ComboboxSelection::Single(None),
                "multiple" => ComboboxSelection::Multiple(vec!["Apple".to_owned()]),
                _ => ComboboxSelection::Single(Some("Apple".to_owned())),
            };
            let mut state = ComboboxState::with_serializers(initial, Clone::clone, |value| {
                format!("wire:{value}")
            });
            state.required.set(true);
            if kind != "manual" {
                state.submit_on_item_click.set(true);
            }
            let controlled = (kind == "controlled").then(|| state.value.clone());
            if let Some(value) = &controlled {
                state = state.with_controlled_value(value.clone());
            }
            let choosing = events.clone();
            let cancel = kind.starts_with("cancelled");
            host.combo
                .configure(
                    ctx,
                    &state,
                    ComboboxEvents {
                        on_value_change: Some(Rc::new(move |action| {
                            let value = match action.value {
                                ComboboxSelection::Single(value) => json!(value),
                                ComboboxSelection::Multiple(values) => json!(values),
                            };
                            choosing
                                .borrow_mut()
                                .push(json!({"type": "value", "value": value}));
                            if cancel {
                                action.cancel();
                            } else if let Some(controlled) = &controlled {
                                controlled.set(action.value.clone());
                            }
                            Ok(())
                        })),
                        ..Default::default()
                    },
                    None,
                    Some("en-US"),
                )
                .unwrap();
            form.bind(
                ctx,
                host.combo.as_ref(),
                FieldProps {
                    name: Some("fruit"),
                },
            )
            .unwrap();
            let context = host.combo.context();
            host.editor
                .configure(ctx, &theme, &context, Default::default())
                .unwrap();
            host.editor.width(px(220.));
            let list_theme = theme.clone();
            host.combo
                .set_content::<ComboboxList, _>(
                    ctx,
                    &theme,
                    Default::default(),
                    move |content, ctx, context| {
                        let list = content.body_mut();
                        list.configure(ctx, &list_theme, context)?;
                        for label in ["Apple", "Banana", "Cherry"] {
                            let (theme, context) = (list_theme.clone(), context.clone());
                            list.body_mut()
                                .handle()
                                .push_with::<ComboboxItem, _>(move |item, ctx| {
                                    item.configure(
                                        ctx,
                                        &theme,
                                        &context,
                                        ComboboxItemProps {
                                            value: label.to_owned(),
                                            label,
                                            disabled: None,
                                        },
                                    )
                                })
                                .expect("queue native Combobox option");
                        }
                        Ok(())
                    },
                )
                .unwrap();
            idle(host.as_mut(), ctx, (480., 420.)).unwrap();
            context.open().unwrap();
            idle(host.as_mut(), ctx, (480., 420.)).unwrap();

            let model = context.model().unwrap();
            if kind == "keyboard" {
                let input = state.input_value.get_ref().clone();
                let key = |named| {
                    model
                        .key(TextKeyInput {
                            key: &Key::Named(named),
                            modifiers: Default::default(),
                            composing: false,
                            repeat: false,
                            value: &input,
                            selection: Default::default(),
                        })
                        .unwrap()
                };
                for _ in 0..3 {
                    if context.active_item().unwrap().as_deref() == Some("Banana") {
                        break;
                    }
                    assert!(key(NamedKey::ArrowDown));
                }
                assert_eq!(context.active_item().unwrap().as_deref(), Some("Banana"));
                assert!(key(NamedKey::Enter));
                model
                    .take_keyboard_confirmation()
                    .expect("current keyboard target")
                    .option
                    .choose(ctx, Some(ActivationSource::Keyboard))
                    .unwrap();
            } else {
                let option = model
                    .members()
                    .into_iter()
                    .find(|item| item.value().as_deref() == Some("Banana"))
                    .unwrap();
                option
                    .choose(
                        ctx,
                        Some(ActivationSource::Pointer {
                            x: 0.,
                            y: 0.,
                            button: MouseButton::Left,
                            modifiers: Default::default(),
                        }),
                    )
                    .unwrap();
            }
            idle(host.as_mut(), ctx, (480., 420.)).unwrap();
            let expected = &profile["steps"][2];
            assert_eq!(
                serde_json::to_value(&*events.borrow()).unwrap(),
                expected["events"],
                "{kind}"
            );
            assert_eq!(
                serde_json::to_value(form.data(ctx).unwrap().entries).unwrap(),
                expected["entries"],
                "{kind}"
            );
            assert_eq!(
                &*state.input_value.get_ref(),
                expected["editor"].as_str().unwrap(),
                "{kind}"
            );
        });
    }
}
