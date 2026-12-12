use super::*;
use crate::data::Reading;
use gfx_ui::{
    elements::Text,
    motion::MotionPolicy,
    testing::{settled_semantic_snapshot, with_build_context},
};

#[component(hierarchy:root {file_menu file edit_menu edit})]
struct Strip {
    #[child]
    root: Rect,
    #[child]
    file_menu: MenubarMenu,
    #[child]
    file: MenubarTrigger,
    #[child]
    edit_menu: MenubarMenu,
    #[child]
    edit: MenubarTrigger,
}

fn strip(ctx: &mut BuildContext, theme: &Theme, state: &MenubarState) -> Box<Menubar<Strip>> {
    let mut bar = Menubar::<Strip>::build(ctx).unwrap();
    bar.configure(ctx, theme, state, Default::default())
        .unwrap();
    let group = bar.context();
    let body = bar.body_mut();
    for (menu, trigger, label) in [
        (&mut body.file_menu, &mut body.file, "File"),
        (&mut body.edit_menu, &mut body.edit, "Edit"),
    ] {
        menu.configure::<Text, _>(
            ctx,
            theme,
            &group,
            &Default::default(),
            Default::default(),
            Default::default(),
            |content, _, _| {
                content.body_mut().text("Menu item".to_owned());
                Ok(())
            },
        )
        .unwrap();
        trigger
            .configure(
                ctx,
                theme,
                &menu.context(),
                MenubarButtonProps {
                    label,
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            )
            .unwrap();
    }
    bar
}

#[test]
fn reconfiguring_a_trigger_keeps_its_authored_handlers_and_retires_only_the_old_action() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut bar = strip(ctx, &theme, &MenubarState::default());
        let body = bar.body_mut();
        let observer = Rc::new(());
        let retained = observer.clone();
        body.edit.action_mut().on_keyboard_input(ctx, move |_, _| {
            let _ = &retained;
            Ok(())
        });
        let old = Rc::new(());
        let retired = old.clone();
        let previous = MenubarTriggerEvents::new(move |_| {
            let _ = &retired;
            Ok(crate::checkable::ChangeDecision::Accept)
        });
        for events in [previous, MenubarTriggerEvents::default()] {
            body.edit
                .configure(
                    ctx,
                    &theme,
                    &body.edit_menu.context(),
                    Default::default(),
                    Default::default(),
                    events,
                )
                .unwrap();
        }
        assert_eq!(Rc::strong_count(&observer), 2);
        assert_eq!(Rc::strong_count(&old), 1);
    });
}

#[test]
fn rebinding_the_current_tab_stop_only_moves_it_if_the_trigger_becomes_unavailable() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut bar = strip(ctx, &theme, &MenubarState::default());
        let model = bar.context().model().unwrap();
        let body = bar.body_mut();
        model.focus_trigger(body.edit.id(), false).unwrap();
        let edit = body.edit.interaction_handle();
        let file = body.file.interaction_handle();
        assert!(edit.is_tab_stop() && !file.is_tab_stop());
        for disabled in [false, true] {
            body.edit
                .configure(
                    ctx,
                    &theme,
                    &body.edit_menu.context(),
                    MenubarButtonProps {
                        label: "Updated",
                        disabled: Some(&StateCell::new(disabled)),
                        ..Default::default()
                    },
                    Default::default(),
                    Default::default(),
                )
                .unwrap();
            assert_eq!(
                (file.is_tab_stop(), edit.is_tab_stop()),
                (disabled, !disabled)
            );
        }
    });
}

#[test]
fn bar_and_triggers_publish_live_source_attributes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = MenubarState::default();
        let mut bar = strip(ctx, &theme, &state);
        let body = bar.body_mut();
        let (file, edit) = (body.file_menu.context(), body.edit_menu.context());
        let (file_id, edit_id) = (body.file.id(), body.edit.id());
        let bar_id = bar.id();
        let data = Reading::new(ctx, Rc::downgrade(&bar.root.get_base().get_redraw_signal()));
        let settle = |bar: &mut Menubar<Strip>, ctx: &mut BuildContext| {
            settled_semantic_snapshot(bar, ctx, (400., 240.)).unwrap();
        };
        let check_open = |ctx: &BuildContext, open_trigger: Option<_>| {
            assert_eq!(
                data.value(ctx, bar_id, "has-submenu-open").as_deref(),
                open_trigger.map(|_| "")
            );
            for trigger in [file_id, edit_id] {
                let value = (open_trigger == Some(trigger)).then_some("");
                for key in ["pressed", "popup-open"] {
                    assert_eq!(data.value(ctx, trigger, key).as_deref(), value);
                }
            }
        };
        settle(&mut bar, ctx);
        assert!(data.matches(ctx, bar_id, "slot", "menubar"));
        assert!(data.matches(ctx, bar_id, "orientation", "horizontal"));
        assert!(data.matches(ctx, bar_id, "modal", ""));
        for trigger in [file_id, edit_id] {
            assert!(data.matches(ctx, trigger, "slot", "menubar-trigger"));
            assert!(!data.contains(ctx, trigger, "disabled"));
        }
        check_open(ctx, None);

        assert!(file.open(Some(file_id)).unwrap());
        settle(&mut bar, ctx);
        check_open(ctx, Some(file_id));
        assert!(edit.open(Some(edit_id)).unwrap());
        settle(&mut bar, ctx);
        check_open(ctx, Some(edit_id));
        assert!(edit.close().unwrap());
        settle(&mut bar, ctx);
        check_open(ctx, None);

        state.disabled.set(true);
        state.modal.set(false);
        state.orientation.set(Orientation::Vertical);
        settle(&mut bar, ctx);
        assert!(!data.contains(ctx, bar_id, "modal"));
        assert!(data.matches(ctx, bar_id, "orientation", "vertical"));
        for trigger in [file_id, edit_id] {
            assert!(data.matches(ctx, trigger, "disabled", ""));
        }
        check_open(ctx, None);
    });
}
