use super::*;
use crate::{
    form::{FieldProps, Form},
    text_field::{TextChangeReason, TextFieldEvents},
};
use gfx_ui::{
    interaction::component_event::FocusOrigin,
    lib::cosmic_text::Motion,
    motion::MotionPolicy,
    semantics::{AutomationValue, SemanticRole},
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::cell::RefCell;

fn digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

fn opts() -> InputOTPProps<'static> {
    InputOTPProps {
        max_length: 6,
        accessible_name: "Verification code",
        placeholder: "Six-digit code",
        pattern: Some(Rc::new(digits)),
        ..Default::default()
    }
}

fn selected(otp: &InputOTP, start: usize, end: usize, backward: bool) {
    assert_eq!(
        otp.context().selection(),
        Some(InputOTPSelection {
            start,
            end,
            backward
        })
    );
}

#[test]
fn ime_preview_respects_the_pattern_and_length_and_commits_one_undo_step() {
    with_build_context(|ctx| {
        let state = InputOTPState::new("12");
        let mut otp = InputOTP::build(ctx).unwrap();
        let changes = Rc::new(RefCell::new(Vec::new()));
        let log = changes.clone();
        otp.configure(
            ctx,
            &Theme::default(),
            &state,
            opts(),
            InputOTPEvents {
                edit: TextFieldEvents::new(move |change| {
                    log.borrow_mut()
                        .push((change.reason, change.value.to_owned()));
                    Ok(())
                }),
                ..Default::default()
            },
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        editor.focus(FocusOrigin::Programmatic);

        editor.preedit("日本");
        assert!(editor.composing());
        assert_eq!(&*editor.display.get_ref(), "12");
        assert!(otp.context().slot(2).unwrap().fake_caret);

        editor.preedit("3456789");
        assert_eq!(&*editor.display.get_ref(), "123456");
        selected(&otp, 5, 6, true);
        editor.preedit("3字");
        assert_eq!(&*editor.display.get_ref(), "123456");
        assert_eq!(&*state.value.get_ref(), "12");
        assert!(changes.borrow().is_empty());
        editor.preedit("");
        assert_eq!(&*editor.display.get_ref(), "12");
        selected(&otp, 2, 2, false);
        assert!(!editor.undo(false).unwrap());

        editor.preedit("3456");
        assert!(editor.commit_ime("3456").unwrap());
        assert_eq!(&*state.value.get_ref(), "123456");
        assert_eq!(
            *changes.borrow(),
            [(TextChangeReason::Ime, "123456".to_owned())]
        );
        assert!(editor.undo(false).unwrap());
        assert_eq!(&*state.value.get_ref(), "12");
    });
}

#[test]
fn a_newer_external_value_wins_over_preview_validation() {
    with_build_context(|ctx| {
        let state = InputOTPState::new("12");
        let source = state.value.clone();
        let mut otp = InputOTP::build(ctx).unwrap();
        let props = InputOTPProps {
            pattern: Some(Rc::new(move |text| {
                if text == "123" {
                    source.set("908".to_owned());
                }
                true
            })),
            ..opts()
        };
        otp.configure(
            ctx,
            &Theme::default(),
            &state,
            props,
            InputOTPEvents::default(),
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        editor.focus(FocusOrigin::Programmatic);
        editor.preedit("3");
        assert_eq!(&*state.value.get_ref(), "908");
        assert_eq!(&*editor.display.get_ref(), "908");
        assert!(!editor.composing());
    });
}

#[test]
fn one_editor_keeps_the_otp_selection_on_fill_arrows_deletion_and_value_updates() {
    with_build_context(|ctx| {
        let state = InputOTPState::default();
        let mut otp = InputOTP::build(ctx).unwrap();
        let completions = Rc::new(RefCell::new(Vec::new()));
        let log = completions.clone();
        otp.configure(
            ctx,
            &Theme::default(),
            &state,
            opts(),
            InputOTPEvents {
                on_complete: Some(Rc::new(move |value| {
                    log.borrow_mut().push(value.to_owned())
                })),
                ..Default::default()
            },
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        editor.focus(FocusOrigin::Programmatic);
        selected(&otp, 0, 0, false);
        assert!(editor.insert("12", TextChangeReason::Input).unwrap());
        selected(&otp, 2, 2, false);
        assert!(!editor.insert("x", TextChangeReason::Input).unwrap());
        assert!(editor.insert("3456", TextChangeReason::Input).unwrap());
        selected(&otp, 5, 6, true);
        editor.move_cursor(ctx.font_system, Motion::Left, false);
        selected(&otp, 4, 5, true);
        editor.move_cursor(ctx.font_system, Motion::Left, true);
        selected(&otp, 3, 5, true);
        assert!(editor.delete(ctx.font_system, true, false).unwrap());
        assert_eq!(&*state.value.get_ref(), "1236");
        selected(&otp, 2, 3, true);
        assert!(editor.undo(false).unwrap());
        assert_eq!(&*state.value.get_ref(), "123456");
        selected(&otp, 3, 5, true);
        assert!(editor.undo(true).unwrap());
        assert_eq!(&*state.value.get_ref(), "1236");

        state.value.set("70".into());
        selected(&otp, 2, 2, false);
        state.value.set("701234".into());
        selected(&otp, 5, 6, true);
        editor.focus(FocusOrigin::KeyboardInput);
        selected(&otp, 5, 6, true);
        state.value.set("761234".into());
        assert_eq!(&*completions.borrow(), &["123456", "123456", "701234"]);

        state.read_only.set(true);
        assert!(!editor.insert("5", TextChangeReason::Input).unwrap());
        state.disabled.set(true);
        assert!(otp.context().selection().is_none());
        assert_eq!(&*state.value.get_ref(), "761234");
    });
}

#[test]
fn default_paste_limits_inserted_text_while_transformed_paste_can_truncate_the_suffix() {
    with_build_context(|ctx| {
        let state = InputOTPState::new("123456");
        let mut otp = InputOTP::build(ctx).unwrap();
        let theme = Theme::default();
        for transformed in [false, true] {
            state.value.set("123456".into());
            let props = opts();
            if transformed {
                props
                    .paste_transformer
                    .set(Some(Rc::new(|text| text.replace('-', ""))));
            }
            otp.configure(ctx, &theme, &state, props, InputOTPEvents::default())
                .unwrap();
            let editor = otp.editor.editor_ref().upgrade().unwrap();
            editor.focus(FocusOrigin::Programmatic);
            editor.move_cursor(ctx.font_system, Motion::Home, false);
            selected(&otp, 0, 1, false);
            assert!(!editor.insert("x", TextChangeReason::Paste).unwrap());
            if transformed {
                selected(&otp, 0, 1, false);
                assert!(!editor.insert("5\n6", TextChangeReason::Paste).unwrap());
                selected(&otp, 0, 1, false);
                assert!(editor.insert("98-7", TextChangeReason::Paste).unwrap());
                assert_eq!(&*state.value.get_ref(), "987234");
                selected(&otp, 5, 6, false);
            } else {
                selected(&otp, 5, 6, true);
                editor.move_cursor(ctx.font_system, Motion::Home, false);
                assert!(editor.insert("987", TextChangeReason::Paste).unwrap());
                assert_eq!(&*state.value.get_ref(), "923456");
            }
        }
    });
}

#[test]
fn native_otp_accepts_arbitrary_text_by_default_and_keeps_whole_unicode_scalars() {
    with_build_context(|ctx| {
        let state = InputOTPState::default();
        let mut otp = InputOTP::build(ctx).unwrap();
        let theme = Theme::default();
        let calls = Rc::new(Cell::new(0));
        let callback = calls.clone();
        otp.configure(
            ctx,
            &theme,
            &state,
            InputOTPProps {
                max_length: 3,
                pattern: None,
                ..opts()
            },
            InputOTPEvents {
                edit: TextFieldEvents::new(move |change| {
                    if change.value.contains('z') {
                        change.cancel();
                    }
                    Ok(())
                }),
                on_complete: Some(Rc::new(move |_| callback.set(callback.get() + 1))),
            },
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        editor.focus(FocusOrigin::Programmatic);
        assert!(editor.insert("β🙂x", TextChangeReason::Paste).unwrap());
        assert_eq!(&*state.value.get_ref(), "β🙂");
        selected(&otp, 1, 3, true);
        assert_eq!(calls.get(), 1);
        assert!(!editor.insert("z", TextChangeReason::Input).unwrap());
        selected(&otp, 1, 3, true);
        assert_eq!(&*state.value.get_ref(), "β🙂");
        editor.preedit("x🙂");
        assert_eq!(&*editor.display.get_ref(), "βx");
        assert_eq!(&*state.value.get_ref(), "β🙂");
        editor.cancel_composition();
        assert_eq!(&*editor.display.get_ref(), "β🙂");
        selected(&otp, 1, 3, true);

        otp.configure(
            ctx,
            &theme,
            &state,
            InputOTPProps {
                max_length: 0,
                pattern: None,
                ..opts()
            },
            InputOTPEvents::default(),
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        assert!(editor.set_value("a").unwrap());
        assert!(state.value.get_ref().is_empty());
        assert!(!editor.insert("a", TextChangeReason::Input).unwrap());
        assert_eq!(calls.get(), 1);
    });
}

#[component(hierarchy:root {form {otp}})]
struct FormScene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    otp: InputOTP,
}

#[test]
fn visual_parts_leave_one_editable_form_control_and_use_the_live_group_edges() {
    with_build_context(|ctx| {
        let state = InputOTPState::new("12");
        state.required.set(true);
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut scene = FormScene::build(ctx).unwrap();
        scene
            .otp
            .configure(ctx, &theme, &state, opts(), InputOTPEvents::default())
            .unwrap();
        let owner = scene.form.context();
        owner
            .bind(ctx, scene.otp.as_ref(), FieldProps { name: Some("otp") })
            .unwrap();
        let context = scene.otp.context();
        let group_theme = theme.clone();
        scene
            .otp
            .content
            .handle()
            .push_with::<InputOTPGroup, _>(move |group, ctx| {
                group.configure(ctx, &group_theme)?;
                for index in [1, 0] {
                    let context = context.clone();
                    let theme = group_theme.clone();
                    group
                        .root
                        .handle()
                        .push_with::<InputOTPSlot, _>(move |slot, ctx| {
                            slot.configure(
                                ctx,
                                &theme,
                                &context,
                                InputOTPSlotProps {
                                    index,
                                    ..Default::default()
                                },
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .unwrap();
        let separator_theme = theme.clone();
        scene
            .otp
            .content
            .handle()
            .push_with::<InputOTPSeparator, _>(move |part, ctx| {
                part.configure(ctx, &separator_theme)
            })
            .unwrap();

        let _ = settled_semantic_snapshot(scene.as_mut(), ctx, (300.0, 100.0)).unwrap();
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (300.0, 100.0)).unwrap();
        assert_eq!(ctx.tree.size(scene.otp.id()).unwrap(), (80.0, 32.0));
        let group = ctx
            .tree
            .node(scene.otp.content.id())
            .unwrap()
            .child_ids()
            .next()
            .unwrap();
        let slot_borders: Vec<_> = ctx
            .tree
            .node(group)
            .unwrap()
            .child_ids()
            .map(|id| ctx.tree.layout(id).unwrap().border.left)
            .collect();
        assert_eq!(
            slot_borders,
            [1.0, 0.0],
            "corners use authored sibling order, independently of slot index"
        );
        let textboxes = snapshot
            .nodes
            .iter()
            .filter(|node| node.role == SemanticRole::TextField)
            .collect::<Vec<_>>();
        assert_eq!(textboxes.len(), 1);
        assert!(textboxes[0].focusable);
        assert_eq!(textboxes[0].name.as_deref(), Some("Verification code"));
        assert_eq!(textboxes[0].placeholder.as_deref(), Some("Six-digit code"));
        assert_eq!(
            textboxes[0].value,
            Some(AutomationValue::Text("12".to_owned()))
        );
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Separator)
        );
        assert_eq!(owner.data(ctx).unwrap().get("otp"), Some("12"));
        state.value.set("77".into());
        assert_eq!(owner.data(ctx).unwrap().get("otp"), Some("77"));
        assert!(owner.check_validity(ctx).unwrap());
        state.value.set("invalid".into());
        assert!(!owner.check_validity(ctx).unwrap());
        state.disabled.set(true);
        assert!(owner.check_validity(ctx).unwrap());
        assert_eq!(owner.data(ctx).unwrap().get("otp"), None);
    });
}

#[test]
fn accepted_identical_transformed_paste_notifies_without_repeating_completion() {
    with_build_context(|ctx| {
        let state = InputOTPState::new("123456");
        let mut otp = InputOTP::build(ctx).unwrap();
        let props = opts();
        props.paste_transformer.set(Some(Rc::new(str::to_owned)));
        let changes = Rc::new(RefCell::new(Vec::new()));
        let log = changes.clone();
        let complete = Rc::new(Cell::new(0));
        let count = complete.clone();
        otp.configure(
            ctx,
            &Theme::default(),
            &state,
            props,
            InputOTPEvents {
                edit: TextFieldEvents::new(move |change| {
                    log.borrow_mut().push(change.value.to_owned());
                    Ok(())
                }),
                on_complete: Some(Rc::new(move |_| count.set(count.get() + 1))),
            },
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        editor.focus(FocusOrigin::Programmatic);
        assert!(!editor.insert("6", TextChangeReason::Paste).unwrap());
        assert_eq!(&*changes.borrow(), &["123456"]);
        assert_eq!(complete.get(), 0);
        assert!(!editor.undo(false).unwrap());
    });
}

#[test]
fn a_paste_formatter_that_replaces_the_controlled_value_cannot_write_an_older_edit() {
    with_build_context(|ctx| {
        let state = InputOTPState::new("123");
        let mut otp = InputOTP::build(ctx).unwrap();
        let props = opts();
        let source = state.value.clone();
        props.paste_transformer.set(Some(Rc::new(move |_| {
            source.set("654".into());
            "4".into()
        })));
        otp.configure(
            ctx,
            &Theme::default(),
            &state,
            props,
            InputOTPEvents::default(),
        )
        .unwrap();
        let editor = otp.editor.editor_ref().upgrade().unwrap();
        editor.focus(FocusOrigin::Programmatic);
        assert!(!editor.insert("x", TextChangeReason::Paste).unwrap());
        assert_eq!(&*state.value.get_ref(), "654");
        assert_eq!(editor.handle.text(), "654");
        selected(&otp, 3, 3, false);
    });
}
