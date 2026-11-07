use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        semantics::{SemanticOrientation, SemanticPopup, SemanticRole},
        testing::with_build_context,
        var::StateCell,
    },
    menubar::*,
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

#[path = "support/frames.rs"]
mod frames;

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

fn popup(
    content: &mut Box<MenubarContent<Text>>,
    _: &mut BuildContext,
    _: &MenubarMenuContext,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    content.surface_mut().automation_id("popup");
    content.body_mut().text("Menu item".to_owned());
    Ok(())
}

#[test]
fn bar_publishes_semantics_and_live_group_availability() {
    with_build_context(|ctx| {
        let mut bar = Menubar::<Strip>::build(ctx).unwrap();
        let theme = Theme::default();
        let state = MenubarState::default();
        bar.configure(
            ctx,
            &theme,
            &state,
            MenubarProps {
                accessible_name: Some("Workspace"),
                ..Default::default()
            },
        )
        .unwrap();
        bar.automation_id("bar");
        let group = bar.context();
        let body = bar.body_mut();
        body.file_menu
            .configure(
                ctx,
                &theme,
                &group,
                &Default::default(),
                Default::default(),
                Default::default(),
                popup,
            )
            .unwrap();
        body.edit_menu
            .configure(
                ctx,
                &theme,
                &group,
                &Default::default(),
                Default::default(),
                Default::default(),
                popup,
            )
            .unwrap();
        let file = body.file_menu.context();
        body.file
            .configure(
                ctx,
                &theme,
                &file,
                MenubarButtonProps {
                    label: "File",
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            )
            .unwrap();
        body.file.automation_id("file");
        let edit = body.edit_menu.context();
        body.edit
            .configure(
                ctx,
                &theme,
                &edit,
                MenubarButtonProps {
                    label: "Edit",
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            )
            .unwrap();
        body.edit.automation_id("edit");
        let result = frames::idle(bar.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let bar_node = result.unique_node_by_automation_id("bar").unwrap();
        let file_node = result.unique_node_by_automation_id("file").unwrap();
        let edit_node = result.unique_node_by_automation_id("edit").unwrap();
        assert_eq!(bar_node.role, SemanticRole::MenuBar);
        assert_eq!(bar_node.orientation, Some(SemanticOrientation::Horizontal));
        assert_eq!(bar_node.name.as_deref(), Some("Workspace"));
        assert!(bar_node.children.contains(&file_node.id));
        assert_eq!(file_node.role, SemanticRole::MenuItem);
        assert_eq!(file_node.has_popup, Some(SemanticPopup::Menu));
        assert_eq!(file_node.expanded, Some(false));
        assert!(bar.body_mut().file.interaction_handle().is_tab_stop());
        assert!(!bar.body_mut().edit.interaction_handle().is_tab_stop());
        state.orientation.set(Orientation::Vertical);
        state.disabled.set(true);
        let result = frames::idle(bar.as_mut(), ctx, (400.0, 240.0)).unwrap();
        assert_eq!(
            result
                .unique_node_by_automation_id("bar")
                .unwrap()
                .orientation,
            Some(SemanticOrientation::Vertical)
        );
        for (id, node) in [("file", file_node.id), ("edit", edit_node.id)] {
            let trigger = result.unique_node_by_automation_id(id).unwrap();
            assert_eq!(trigger.id, node);
            assert!(trigger.disabled && !trigger.invokable);
        }
        assert!(!bar.body_mut().file.interaction_handle().is_tab_stop());
        state.disabled.set(false);
        assert!(bar.body_mut().file.interaction_handle().is_tab_stop());
        bar.body_mut().file.visible(false);
        frames::idle(bar.as_mut(), ctx, (400.0, 240.0)).unwrap();
        assert!(bar.body_mut().edit.interaction_handle().is_tab_stop());
        assert!(edit.open(Some(bar.body_mut().edit.id())).unwrap());
        let result = frames::idle(bar.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let menu = result.unique_node_by_automation_id("popup").unwrap();
        assert_eq!(menu.role, SemanticRole::Menu);
        assert_eq!(menu.orientation, Some(SemanticOrientation::Vertical));
    });
}

#[test]
fn canceled_or_uncommitted_open_leaves_the_previous_menu_active() {
    with_build_context(|ctx| {
        let mut bar = Menubar::<Strip>::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        bar.configure(ctx, &theme, &MenubarState::default(), Default::default())
            .unwrap();
        let group = bar.context();
        let log = Rc::new(RefCell::new(Vec::new()));
        let body = bar.body_mut();
        let observed = log.clone();
        body.file_menu
            .configure(
                ctx,
                &theme,
                &group,
                &Default::default(),
                Default::default(),
                MenubarMenuEvents::new(move |open, e| {
                    observed.borrow_mut().push(("file", open, e.reason));
                    Ok(())
                }),
                popup,
            )
            .unwrap();
        let open = StateCell::new(false);
        let observed = log.clone();
        let cancel = StateCell::new(true);
        let veto = cancel.clone();
        body.edit_menu
            .configure(
                ctx,
                &theme,
                &group,
                &MenubarMenuState::controlled(open.clone()),
                Default::default(),
                MenubarMenuEvents::new(move |open, e| {
                    observed.borrow_mut().push(("edit", open, e.reason));
                    if veto.get_val() {
                        e.cancel();
                    }
                    Ok(())
                }),
                popup,
            )
            .unwrap();
        let file = body.file_menu.context();
        let edit = body.edit_menu.context();
        body.file
            .configure(
                ctx,
                &theme,
                &file,
                MenubarButtonProps {
                    label: "File",
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            )
            .unwrap();
        body.edit
            .configure(
                ctx,
                &theme,
                &edit,
                MenubarButtonProps {
                    label: "Edit",
                    ..Default::default()
                },
                Default::default(),
                Default::default(),
            )
            .unwrap();
        let (file_id, edit_id) = (body.file.id(), body.edit.id());
        assert!(file.open(Some(file_id)).unwrap());
        assert_eq!(group.active_trigger(), Some(file_id));
        assert!(!edit.open(Some(edit_id)).unwrap());
        assert!(file.is_open() && !edit.is_open());
        cancel.set(false);
        assert!(edit.open(Some(edit_id)).unwrap());
        assert!(file.is_open() && !edit.is_open());
        open.set(true);
        assert_eq!(group.active_trigger(), Some(edit_id));
        assert!(!file.is_open() && edit.is_open());
        assert_eq!(
            log.borrow().last(),
            Some(&("file", false, MenubarChangeReason::SiblingOpen))
        );
        with_build_context(|foreign| {
            let mut menu = MenubarMenu::build(foreign).unwrap();
            assert!(
                menu.configure(
                    foreign,
                    &theme,
                    &group,
                    &Default::default(),
                    Default::default(),
                    Default::default(),
                    popup
                )
                .is_err()
            );
        });
    });
}
