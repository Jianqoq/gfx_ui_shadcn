use gfx_ui_shadcn::{
    button::{Button, ButtonProps},
    dropdown_menu::*,
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, Rect},
        macros::component,
        motion::MotionPolicy,
        semantics::{SemanticPopup, SemanticRole},
        testing::with_build_context,
        var::{State, StateCell},
    },
    theme::Theme,
};
use std::{cell::Cell, rc::Rc};

#[path = "support/frames.rs"]
mod frames;

#[component(hierarchy:root {menu trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    menu: DropdownMenu,
    #[child]
    trigger: DropdownMenuTrigger<Button>,
}

#[test]
fn committed_groups_publish_named_roles_and_reactive_selection_without_recreating_rows() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = DropdownMenuState::new(true);
        let disabled = StateCell::new(true);
        let checked = StateCell::new(true);
        let selected = State::new(Some("first".to_owned()));
        let body_theme = theme.clone();
        let (body_disabled, body_checked, body_selected) =
            (disabled.clone(), checked.clone(), selected.clone());
        scene
            .menu
            .configure::<DynChildren, _>(
                ctx,
                &theme,
                &state,
                DropdownMenuProps::default(),
                DropdownMenuEvents::default(),
                move |popup, _, menu| {
                    popup.surface_mut().automation_id("menu");
                    let menu_theme = body_theme.clone();
                    let menu_context = menu.clone();
                    let (disabled, checked) = (body_disabled.clone(), body_checked.clone());
                    popup
                        .body()
                        .push_with::<DropdownMenuCheckboxItem, _>(move |row, ctx| {
                            row.configure(
                                ctx,
                                &menu_theme,
                                &menu_context,
                                DropdownMenuItemProps {
                                    disabled: Some(&disabled),
                                    ..DropdownMenuItemProps::new("Show grid")
                                },
                                &DropdownMenuCheckboxState::controlled(checked.clone()),
                                Default::default(),
                            )?;
                            row.automation_id("grid");
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    let menu = menu.clone();
                    let theme = body_theme.clone();
                    let selected = body_selected.clone();
                    popup
                        .body()
                        .push_with::<DropdownMenuRadioGroup, _>(move |group, ctx| {
                            group.configure(
                                ctx,
                                &menu,
                                &DropdownMenuRadioState::controlled(selected.clone()),
                                Default::default(),
                            )?;
                            let group_ctx = group.context();
                            let theme = theme.clone();
                            group
                                .body()
                                .push_with::<DropdownMenuRadioItem, _>(move |row, ctx| {
                                    row.configure(
                                        ctx,
                                        &theme,
                                        &group_ctx,
                                        "first".to_owned(),
                                        DropdownMenuItemProps::new("First"),
                                    )?;
                                    row.automation_id("first");
                                    Ok(())
                                })
                                .map_err(anyhow::Error::from)?;
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                    Ok(())
                },
            )
            .unwrap();
        let menu = scene.menu.context();
        scene
            .trigger
            .configure(
                ctx,
                &theme,
                &menu,
                ButtonProps {
                    label: "Actions",
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        scene.trigger.automation_id("trigger");
        let snapshot = frames::idle(scene.as_mut(), ctx, (480.0, 320.0)).unwrap();
        let trigger = snapshot.unique_node_by_automation_id("trigger").unwrap();
        let popup = snapshot.unique_node_by_automation_id("menu").unwrap();
        let grid = snapshot.unique_node_by_automation_id("grid").unwrap();
        let first = snapshot.unique_node_by_automation_id("first").unwrap();
        assert_eq!(trigger.has_popup, Some(SemanticPopup::Menu));
        assert_eq!(trigger.expanded, Some(true));
        assert_eq!(popup.role, SemanticRole::Menu);
        assert_eq!(popup.labelled_by, vec![trigger.id]);
        assert_eq!(grid.role, SemanticRole::MenuItemCheckbox);
        assert_eq!(grid.checked, Some(true));
        assert!(grid.disabled && grid.focusable && !grid.clickable && !grid.invokable);
        assert_eq!(first.role, SemanticRole::MenuItemRadio);
        assert_eq!(first.checked, Some(true));
        disabled.set(false);
        checked.set(false);
        selected.set(Some("elsewhere".to_owned()));
        let updated = frames::idle(scene.as_mut(), ctx, (480.0, 320.0)).unwrap();
        let updated_grid = updated.unique_node_by_automation_id("grid").unwrap();
        let updated_first = updated.unique_node_by_automation_id("first").unwrap();
        assert_eq!(updated_grid.id, grid.id);
        assert_eq!(updated_first.id, first.id);
        assert!(updated_grid.invokable && updated_grid.clickable);
        assert_eq!(updated_grid.checked, Some(false));
        assert_eq!(updated_first.checked, Some(false));
        assert!(menu.close().unwrap());
        let closed = frames::idle(scene.as_mut(), ctx, (480.0, 320.0)).unwrap();
        assert!(closed.unique_node_by_automation_id("menu").is_none());
        assert!(closed.unique_node_by_automation_id("grid").is_none());
    });
}

#[test]
fn canceled_open_never_constructs_and_foreign_triggers_cannot_attach() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let state = DropdownMenuState::default();
        let builds = Rc::new(Cell::new(0));
        let body = builds.clone();
        scene
            .menu
            .configure::<DynChildren, _>(
                ctx,
                &theme,
                &state,
                Default::default(),
                DropdownMenuEvents::new(|open, event| {
                    if open {
                        event.cancel();
                    }
                    Ok(())
                }),
                move |_, _, _| {
                    body.set(body.get() + 1);
                    Ok(())
                },
            )
            .unwrap();
        let menu = scene.menu.context();
        assert!(!menu.open(Some(scene.trigger.id())).unwrap());
        assert!(!state.open.get_val());
        frames::idle(scene.as_mut(), ctx, (480.0, 320.0)).unwrap();
        assert_eq!(builds.get(), 0);
        with_build_context(|other| {
            let mut trigger = DropdownMenuTrigger::<Button>::build(other).unwrap();
            assert!(
                trigger
                    .configure(
                        other,
                        &theme,
                        &menu,
                        ButtonProps {
                            label: "Foreign",
                            ..Default::default()
                        },
                        Default::default()
                    )
                    .is_err()
            );
        });
    });
}
