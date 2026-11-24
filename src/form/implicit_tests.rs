use super::*;
use crate::{
    combobox::{Combobox, ComboboxInput, ComboboxState, ComboboxTrigger},
    input::{Input, InputState},
    test_frames::idle,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    elements::Rect, ids::ElementId, layout::StyleExt, prelude::*, testing::with_build_context,
};
use serde_json::Value;
use std::cell::Cell;

#[component(hierarchy:root {form {combo editor trigger notes} second})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
    #[child]
    trigger: ComboboxTrigger,
    #[child]
    notes: Input,
    #[child]
    second: Form,
}

#[component(hierarchy:root {editor})]
struct PopupEditor {
    #[child]
    root: Rect,
    #[child]
    editor: ComboboxInput,
}

#[test]
fn closed_combobox_search_editor_has_the_default_form_submitter() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        theme.provide_window_text_style(ctx).unwrap();
        let mut host = Host::build(ctx).unwrap();
        host.root.width(px(480.)).height(px(420.));
        let button = host.root.id();
        host.form
            .configure(
                ctx,
                FormProps {
                    default_submitter: Some(button),
                    ..Default::default()
                },
                FormEvents::default(),
            )
            .unwrap();
        let state = ComboboxState::<String>::new(None);
        host.combo
            .configure(ctx, &state, Default::default(), None, Some("en-US"))
            .unwrap();
        let form = host.form.context();
        form.bind(
            ctx,
            host.combo.as_ref(),
            FieldProps {
                name: Some("fruit"),
            },
        )
        .unwrap();
        host.editor
            .configure(ctx, &theme, &host.combo.context(), Default::default())
            .unwrap();
        idle(host.as_mut(), ctx, (480., 420.)).unwrap();

        let editor_id = host.editor.editor_mut().id();
        let owner = model::registered_owner(ctx, editor_id)
            .unwrap()
            .expect("the editable input is a live text control in the enclosing Form");
        assert!(
            matches!(owner.model().unwrap().implicit_action(ctx).unwrap(),
            model::Implicit::Activate(id) if id == button)
        );
        assert_eq!(
            form.data(ctx).unwrap().entries,
            [("fruit".into(), "".into())]
        );
    });
}

#[test]
fn editor_form_association_and_blocker_count_follow_the_official_portal_states() {
    let profiles: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/combobox-implicit-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        with_build_context(|ctx| {
            let kind = profile["kind"].as_str().unwrap();
            let portal = kind.starts_with("portal");
            let explicit = kind.starts_with("portal-explicit");
            let default_button = kind.ends_with("default") || kind == "disabled-first";
            let states = profile["states"].as_array().unwrap();
            let theme = Theme::default();
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let mut host = Host::build(ctx).unwrap();
            host.root.width(px(480.)).height(px(420.));
            let button = host.root.id();
            host.form
                .configure(
                    ctx,
                    FormProps {
                        default_submitter: default_button.then_some(button),
                        ..Default::default()
                    },
                    Default::default(),
                )
                .unwrap();
            let state = ComboboxState::<String>::new(None);
            host.combo
                .configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let form = host.form.context();
            let props = FieldProps {
                name: Some("fruit"),
            };
            if explicit {
                host.combo.bind_form(ctx, &form, props).unwrap();
            } else {
                form.bind(ctx, host.combo.as_ref(), props).unwrap();
            }
            if kind == "notes" {
                host.notes
                    .configure(
                        ctx,
                        &theme,
                        &InputState::new("example"),
                        Default::default(),
                        Default::default(),
                    )
                    .unwrap();
                form.bind(
                    ctx,
                    host.notes.as_ref(),
                    FieldProps {
                        name: Some("notes"),
                    },
                )
                .unwrap();
            }
            let context = host.combo.context();
            let input = Rc::new(Cell::<Option<ElementId>>::new(None));
            if portal {
                host.trigger
                    .configure(ctx, &theme, &context, Default::default())
                    .unwrap();
                let capture = input.clone();
                let body_theme = theme.clone();
                host.combo
                    .set_content::<PopupEditor, _>(
                        ctx,
                        &theme,
                        Default::default(),
                        move |popup, ctx, combo| {
                            let editor = &mut popup.body_mut().editor;
                            editor.configure(ctx, &body_theme, combo, Default::default())?;
                            editor.width(px(220.));
                            capture.set(Some(editor.editor_mut().id()));
                            Ok(())
                        },
                    )
                    .unwrap();
            } else {
                host.editor
                    .configure(ctx, &theme, &context, Default::default())
                    .unwrap();
                host.editor.width(px(220.));
                input.set(Some(host.editor.editor_mut().id()));
            }
            for stage in states {
                let action = stage["action"].as_str().unwrap();
                if stage["open"] == true {
                    context.open().unwrap();
                } else {
                    context.close().unwrap();
                }
                idle(host.as_mut(), ctx, (480., 420.)).unwrap();

                let id = input.get().expect("native editor was configured");
                let owner = model::registered_owner(ctx, id).unwrap();
                let expected = stage["associated"].as_bool().unwrap();
                assert_eq!(owner.is_some(), expected, "{kind} {action}");
                assert_eq!(
                    form.model().unwrap().implicit_blockers(ctx).unwrap(),
                    stage["textControls"].as_u64().unwrap() as usize,
                    "{kind} {action}"
                );
                if let Some(owner) = owner {
                    assert!(owner.0.ptr_eq(&form.0), "{kind} {action}");
                    let next = owner.model().unwrap().implicit_action(ctx).unwrap();
                    if default_button {
                        assert!(matches!(next, model::Implicit::Activate(id) if id == button));
                    } else {
                        assert!(matches!(next, model::Implicit::None));
                    }
                }
                assert_eq!(form.data(ctx).unwrap().get_all("fruit").count(), 1);
            }

            if explicit {
                context.open().unwrap();
                idle(host.as_mut(), ctx, (480., 420.)).unwrap();
                let second = host.second.context();
                host.combo.bind_form(ctx, &second, props).unwrap();
                let id = input.get().unwrap();
                let owner = model::registered_owner(ctx, id).unwrap().unwrap();
                assert!(owner.0.ptr_eq(&second.0));
                assert_eq!(form.model().unwrap().implicit_blockers(ctx).unwrap(), 0);
                assert_eq!(second.model().unwrap().implicit_blockers(ctx).unwrap(), 2);
                form.bind(ctx, host.combo.as_ref(), props).unwrap();
                assert!(model::registered_owner(ctx, id).unwrap().is_none());
                assert_eq!(form.model().unwrap().implicit_blockers(ctx).unwrap(), 1);
                assert_eq!(second.model().unwrap().implicit_blockers(ctx).unwrap(), 0);
            }
        });
    }
}
