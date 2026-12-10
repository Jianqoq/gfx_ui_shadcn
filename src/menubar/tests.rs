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

#[test]
fn bar_and_triggers_publish_live_source_attributes() {
    with_build_context(|ctx| {
        let mut bar = Menubar::<Strip>::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = MenubarState::default();
        bar.configure(ctx, &theme, &state, Default::default())
            .unwrap();
        let group = bar.context();
        let body = bar.body_mut();
        for (menu, trigger, label) in [
            (&mut body.file_menu, &mut body.file, "File"),
            (&mut body.edit_menu, &mut body.edit, "Edit"),
        ] {
            menu.configure::<Text, _>(
                ctx,
                &theme,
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
                    &theme,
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
