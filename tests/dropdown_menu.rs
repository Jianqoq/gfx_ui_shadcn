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

#[component(hierarchy:root {group})]
struct LabelScene {
    #[child]
    root: Rect,
    #[child]
    group: DropdownMenuGroup,
}

#[test]
fn group_label_follows_the_nearest_group_and_its_committed_lifetime() {
    with_build_context(|ctx| {
        let mut scene = LabelScene::build(ctx).unwrap();
        scene.group.automation_id("editing");
        let theme = Theme::default();
        let body = scene.group.body();
        let label_theme = theme.clone();
        let (text, _) = body
            .push_with::<DropdownMenuLabel, _>(move |label, _| {
                label.configure(&label_theme, "Editing", false);
                label.automation_id("editing-label");
                Ok(())
            })
            .unwrap();
        let explicit_label = Rc::new(Cell::new(None));
        let label_element = explicit_label.clone();
        body.push_with::<DropdownMenuRadioGroup, _>(move |radio, _| {
            radio.automation_id("order");
            radio
                .body()
                .push_with::<DropdownMenuLabel, _>(move |label, _| {
                    label.configure(&theme, "Sort order", false);
                    label.automation_id("order-label");
                    label_element.set(Some(label.id()));
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
            Ok(())
        })
        .unwrap();

        let frame =
            |scene: &mut LabelScene, ctx: &mut _| frames::idle(scene, ctx, (480.0, 320.0)).unwrap();
        let snapshot = frame(&mut scene, ctx);
        let editing = snapshot.unique_node_by_automation_id("editing").unwrap();
        let editing_label = snapshot
            .unique_node_by_automation_id("editing-label")
            .unwrap();
        let order = snapshot.unique_node_by_automation_id("order").unwrap();
        let order_label = snapshot
            .unique_node_by_automation_id("order-label")
            .unwrap();
        assert_eq!(editing.labelled_by, [editing_label.id]);
        assert_eq!(order.labelled_by, [order_label.id]);

        body.remove(text).unwrap();
        let snapshot = frame(&mut scene, ctx);
        assert!(
            snapshot
                .unique_node_by_automation_id("editing")
                .unwrap()
                .labelled_by
                .is_empty()
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("order")
                .unwrap()
                .labelled_by,
            [order_label.id]
        );

        let label_theme = Theme::default();
        body.push_with::<DropdownMenuLabel, _>(move |label, _| {
            label.configure(&label_theme, "File actions", false);
            label.automation_id("replacement-label");
            Ok(())
        })
        .unwrap();
        let snapshot = frame(&mut scene, ctx);
        let replacement = snapshot
            .unique_node_by_automation_id("replacement-label")
            .unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("editing")
                .unwrap()
                .labelled_by,
            [replacement.id]
        );

        // Explicit attribution is author-controlled, even when an automatic label is present.
        scene.group.label_by(explicit_label.get().unwrap());
        let snapshot = frame(&mut scene, ctx);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("editing")
                .unwrap()
                .labelled_by,
            [order_label.id]
        );
    });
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

#[test]
fn tall_menu_offsets_measure_the_capped_popup_and_preserve_the_body_on_resize() {
    use gfx_ui_shadcn::{
        direction::Direction,
        gfx_ui::{layout::StyleExt, lib::taffy::Dimension, prelude::*},
    };

    let profiles: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("fixtures/menu-offsets-browser.json")).unwrap();
    for profile in profiles
        .iter()
        .filter(|profile| profile["kind"] == "dropdown")
    {
        with_build_context(|ctx| {
            let mut scene = Scene::build(ctx).unwrap();
            let theme = Theme::default();
            theme.motion.set(MotionPolicy::Instant);
            scene.root.width(px(328.0)).height(px(234.0));
            let state = DropdownMenuState::new(true);
            let flow = StateCell::new(if profile["dir"] == "rtl" {
                Direction::Rtl
            } else {
                Direction::Ltr
            });
            let height = StateCell::new(Dimension::length(48.0));
            let offsets = State::new(PositionOffsets::default());
            let publish_offsets = |phase: f64| {
                offsets.set(
                    PositionOffsets::default()
                        .with_side(move |context| {
                            let base = if context.side == Side::Top { 4.0 } else { 7.0 };
                            base + context.positioner.height / 8.0 + phase
                        })
                        .with_align(|context| {
                            context.positioner.width / 16.0
                                + if context.align == Align::End {
                                    2.0
                                } else {
                                    4.0
                                }
                        }),
                );
            };
            publish_offsets(0.0);
            let builds = Rc::new(Cell::new(0));
            let mounted = Rc::new(std::cell::RefCell::new(None));
            let (authored_height, body_builds, output) =
                (height.clone(), builds.clone(), mounted.clone());
            scene
                .menu
                .configure::<Rect, _>(
                    ctx,
                    &theme,
                    &state,
                    DropdownMenuProps {
                        offsets: Some(&offsets),
                        layout_direction: Some(&flow),
                        ..Default::default()
                    },
                    Default::default(),
                    move |popup, _, _| {
                        body_builds.set(body_builds.get() + 1);
                        let popup_id = popup.popup_id();
                        let placement = popup.placement();
                        let body = popup.body_mut();
                        body.height(&authored_height);
                        output.replace(Some((popup_id, body.id(), placement)));
                        popup
                            .surface_mut()
                            .width(px(144.0))
                            .automation_id("offset-menu");
                        Ok(())
                    },
                )
                .unwrap();
            scene
                .trigger
                .configure(
                    ctx,
                    &theme,
                    &scene.menu.context(),
                    ButtonProps {
                        label: "Actions",
                        ..Default::default()
                    },
                    Default::default(),
                )
                .unwrap();
            scene
                .trigger
                .position(absolute())
                .inset_left(px(136.0))
                .inset_top(px(170.0))
                .width(px(144.0))
                .height(px(28.0));

            let mut popup = None;
            for (i, expected) in profile["phases"].as_array().unwrap().iter().enumerate() {
                gfx_ui_shadcn::gfx_ui::var::batch(|| {
                    height.set(Dimension::length([48.0, 250.0, 30.0][i]));
                    publish_offsets(i as f64);
                });
                let snapshot = frames::idle(scene.as_mut(), ctx, (328.0, 234.0)).unwrap();
                let id = snapshot
                    .unique_node_by_automation_id("offset-menu")
                    .unwrap()
                    .id;
                assert_eq!(*popup.get_or_insert(id), id);
                let native = mounted.borrow();
                let (layout_id, body_id, placement) = native.as_ref().unwrap();
                let p = placement.get_val().unwrap();
                let measured = ctx.tree.layout(*layout_id).unwrap().size;
                let field = |i| expected["popup"][i].as_f64().unwrap();
                assert_eq!(p.side, Side::Top);
                assert_eq!(
                    ((p.x + 0.5).floor(), (p.y + 0.5).floor()),
                    (field(0_usize), field(1_usize))
                );
                assert!(
                    (f64::from(measured.height) - field(3_usize)).abs() < 0.035,
                    "{:?} phase {i}: {} != {}",
                    profile["dir"],
                    measured.height,
                    field(3_usize)
                );
                // The headless oracle supplies the outer positioner. A visible Windows
                // browser takes the classic scrollbar width from that same outer box.
                let gutter = if cfg!(windows) && i == 1 { 15.0 } else { 0.0 };
                assert_eq!(measured.width, 144.0);
                assert_eq!(
                    ctx.tree.layout(*body_id).unwrap().size.width,
                    144.0 - gutter
                );
                assert_eq!(builds.get(), 1);
            }
        });
    }
}
