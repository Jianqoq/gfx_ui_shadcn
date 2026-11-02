//! Public native roles, mounting, controlled ownership, fallback and retained configuration.
#[path = "../examples/support/tabs_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        animation::VisualTransition,
        build::Widget,
        semantics::SemanticRole,
        testing::with_build_context,
        var::{State, StateCell},
    },
    tabs::*,
    theme::{FONT_INTER, Theme},
};
use std::{cell::RefCell, rc::Rc};
fn theme() -> Theme {
    let t = Theme::default();
    t.motion.set(VisualTransition::Instant);
    t
}
#[test]
fn tabs_publish_native_roles_selected_disabled_and_bidirectional_panel_relations() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::new(Some("account".to_owned()));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        let s = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        let list = s.unique_node_by_automation_id("default-list").unwrap();
        assert_eq!(list.role, SemanticRole::TabList);
        let a = s.unique_node_by_automation_id("default-account").unwrap();
        let b = s.unique_node_by_automation_id("default-password").unwrap();
        let disabled = s.unique_node_by_automation_id("default-locked").unwrap();
        assert_eq!(a.role, SemanticRole::Tab);
        assert_eq!(a.selected, Some(true));
        assert_eq!(b.selected, Some(false));
        assert!(disabled.disabled && disabled.focusable);
        let panel = s
            .unique_node_by_automation_id("default-panel-account")
            .unwrap();
        assert_eq!(panel.role, SemanticRole::TabPanel);
        assert_eq!(a.controls, vec![panel.id]);
        assert_eq!(panel.labelled_by, vec![a.id]);
        assert!(panel.focusable && !panel.invokable);
        assert!(
            s.unique_node_by_automation_id("default-panel-password")
                .is_none()
        );
        assert!(!group.password_panel.is_mounted());
        state.value.set(Some("password".to_owned()));
        let s = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert!(
            s.unique_node_by_automation_id("default-panel-account")
                .is_none()
        );
        assert!(!group.account_panel.is_mounted());
        assert!(group.password_panel.is_mounted());
        assert_eq!(
            s.unique_node_by_automation_id("default-password")
                .unwrap()
                .selected,
            Some(true)
        );
    });
}
#[test]
fn uncontrolled_fallback_commits_before_automatic_notifications_and_ignores_cancel() {
    with_build_context(|ctx| {
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::automatic();
        let disabled = StateCell::new(false);
        let events = Rc::new(RefCell::new(Vec::new()));
        let log = events.clone();
        let value = state.value.clone();
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::new(move |next, e| {
                    assert_eq!(value.get_ref().as_ref(), next);
                    log.borrow_mut().push((next.cloned(), e.reason));
                    e.cancel();
                    Ok(())
                }),
                fixture::GroupProps {
                    disabled: &disabled,
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert_eq!(state.value.get_ref().as_deref(), Some("account"));
        disabled.set(true);
        frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert_eq!(state.value.get_ref().as_deref(), Some("password"));
        group
            .list
            .root
            .handle()
            .remove(group.password.take().unwrap())
            .unwrap();
        frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert_eq!(state.value.get_ref().as_deref(), Some("billing"));
        assert_eq!(
            *events.borrow(),
            vec![
                (Some("account".into()), TabsChangeReason::Initial),
                (Some("password".into()), TabsChangeReason::Disabled),
                (Some("billing".into()), TabsChangeReason::Missing)
            ]
        );
    });
}
#[test]
fn explicit_disabled_defaults_and_controlled_missing_values_keep_their_ownership() {
    with_build_context(|ctx| {
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::new(Some("locked".to_owned()));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        let s = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert_eq!(
            s.unique_node_by_automation_id("default-locked")
                .unwrap()
                .selected,
            Some(true)
        );
        let state = TabsState::controlled(State::new(Some("absent".to_owned())));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        let s = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert!(
            !s.nodes
                .iter()
                .any(|n| n.role == SemanticRole::Tab && n.selected == Some(true))
        );
        assert_eq!(state.value.get_ref().as_deref(), Some("absent"));
    });
}
#[test]
fn keep_mounted_preserves_the_same_native_body_across_selection() {
    with_build_context(|ctx| {
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::new(Some("account".to_owned()));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: true,
                    all_disabled: false,
                },
            )
            .unwrap();
        let first = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        let id = first
            .unique_node_by_automation_id("default-action-account")
            .unwrap()
            .id;
        assert!(group.password_panel.is_mounted());
        state.value.set(Some("password".into()));
        let s = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert!(
            s.unique_node_by_automation_id("default-action-account")
                .is_none()
        );
        assert!(group.account_panel.is_mounted());
        state.value.set(Some("account".into()));
        let s = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert_eq!(
            s.unique_node_by_automation_id("default-action-account")
                .unwrap()
                .id,
            id
        );
    });
}
#[test]
fn removed_roots_retire_their_weak_contexts() {
    with_build_context(|ctx| {
        let mut root = Tabs::<String>::build(ctx).unwrap();
        root.configure(ctx, &TabsState::new(None), TabsEvents::default())
            .unwrap();
        let context = root.context();
        assert!(context.value().is_ok());
        ctx.remove(root.id()).unwrap();
        assert!(context.value().is_err());
    });
}

#[test]
fn panel_text_inherits_its_callers_color_instead_of_resetting_it_at_the_tabs_root() {
    use gfx_ui_shadcn::gfx_ui::{
        self, Brush, Color,
        build::BuildContext,
        elements::Rect,
        macros::component,
        text::{TextColorScope, TextStyle},
    };
    #[component(hierarchy:root {group})]
    struct Host {
        #[child]
        root: Rect,
        #[child]
        group: fixture::Group,
    }
    with_build_context(|ctx: &mut BuildContext| {
        let mut host = Host::build(ctx).unwrap();
        ctx.provide_text_style(
            host.root.id(),
            TextStyle {
                color: Some(Brush::Solid(Color::rgb(180, 35, 24))),
                ..Default::default()
            },
        )
        .unwrap();
        let state = TabsState::new(Some("account".to_owned()));
        host.group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        frames::idle(host.as_mut(), ctx, (640.0, 520.0)).unwrap();
        let reading = ctx
            .text_color_reader(
                host.group.account_panel.surface().id(),
                TextColorScope::SelfAndAncestors,
            )
            .unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(
            *reading.source().get_ref(),
            Some(Brush::Solid(Color::rgb(180, 35, 24)))
        );
    });
}
#[test]
fn a_panel_factory_that_switches_tabs_cannot_expose_its_obsolete_candidate() {
    use gfx_ui_shadcn::gfx_ui::elements::Text;
    with_build_context(|ctx| {
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::new(Some("account".to_owned()));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        let value = state.value.clone();
        group
            .account_panel
            .configure::<Text, _>(
                ctx,
                &group.root.context(),
                TabsContentProps::new("account".to_owned()),
                move |body, _| {
                    body.text("Obsolete".to_owned()).automation_id("obsolete");
                    value.set(Some("password".into()));
                    Ok(())
                },
            )
            .unwrap();
        let snapshot = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert!(snapshot.unique_node_by_automation_id("obsolete").is_none());
        assert!(
            snapshot
                .unique_node_by_automation_id("default-panel-account")
                .is_none()
        );
        assert!(
            snapshot
                .unique_node_by_automation_id("default-panel-password")
                .is_some()
        );
        assert!(!group.account_panel.is_mounted());
    });
}
#[test]
fn removed_owners_release_captured_factories_even_when_the_widget_box_is_retained() {
    use gfx_ui_shadcn::gfx_ui::elements::Text;
    with_build_context(|ctx| {
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::new(Some("account".to_owned()));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        let capture = Rc::new(());
        let weak = Rc::downgrade(&capture);
        group
            .account_panel
            .configure::<Text, _>(
                ctx,
                &group.root.context(),
                TabsContentProps::new("account".to_owned()),
                move |body, _| {
                    let _ = capture.as_ref();
                    body.text("Owned".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
        assert!(weak.upgrade().is_some());
        let context = group.root.context();
        ctx.remove(group.id()).unwrap();
        assert!(weak.upgrade().is_none());
        assert!(context.value().is_err());
    });
}

#[test]
fn parts_reject_another_window_before_mutating_existing_owners() {
    use gfx_ui_shadcn::gfx_ui::elements::{Rect, Text};
    with_build_context(|first| {
        let mut list = TabsList::<usize>::build(first).unwrap();
        let mut tab = TabsTrigger::<usize>::build(first).unwrap();
        let mut panel = TabsContent::<usize>::build(first).unwrap();
        with_build_context(|second| {
            let mut root = Tabs::<usize>::build(second).unwrap();
            root.configure(second, &TabsState::default(), TabsEvents::default())
                .unwrap();
            let mut foreign_list = TabsList::<usize>::build(second).unwrap();
            foreign_list
                .configure(
                    second,
                    &theme(),
                    &root.context(),
                    &TabsListState::default(),
                    None,
                )
                .unwrap();
            let mut placeholders = Vec::new();
            for _ in 0..12 {
                placeholders.push(Rect::build(second).unwrap());
            }
            assert!(
                list.configure(
                    second,
                    &theme(),
                    &root.context(),
                    &TabsListState::default(),
                    None
                )
                .is_err(),
                "a live List cannot bind into a second window with colliding node IDs"
            );
            assert!(
                tab.configure(
                    second,
                    &theme(),
                    &foreign_list.context().unwrap(),
                    TabsTriggerProps::new(0, "Wrong window")
                )
                .is_err()
            );
            assert!(
                panel
                    .configure::<Text, _>(
                        second,
                        &root.context(),
                        TabsContentProps::new(0),
                        |_, _| Ok(())
                    )
                    .is_err()
            );
        });
    });
}

#[test]
fn pending_panel_setup_does_not_retain_application_captures_after_root_exit() {
    use gfx_ui_shadcn::gfx_ui::elements::Text;
    with_build_context(|ctx| {
        let mut group = fixture::Group::build(ctx).unwrap();
        let state = TabsState::new(Some("account".to_owned()));
        group
            .configure(
                ctx,
                &theme(),
                &state,
                &TabsListState::default(),
                TabsEvents::default(),
                fixture::GroupProps {
                    disabled: &StateCell::new(false),
                    prefix: "default",
                    keep_mounted: false,
                    all_disabled: false,
                },
            )
            .unwrap();
        let capture = Rc::new(());
        let weak = Rc::downgrade(&capture);
        group
            .account_panel
            .configure::<Text, _>(
                ctx,
                &group.root.context(),
                TabsContentProps::new("account".to_owned()),
                move |_, _| {
                    let _ = capture.as_ref();
                    Ok(())
                },
            )
            .unwrap();
        group
            .account_panel
            .before_compute_layout(ctx, true)
            .unwrap();
        ctx.remove(group.id()).unwrap();
        assert!(
            weak.upgrade().is_none(),
            "a canceled queued setup must hold only a weak factory lease"
        );
    });
}

#[test]
fn list_padding_reserves_both_edges_in_every_style_variant_and_orientation() {
    use gfx_ui_shadcn::style::Style;
    for style in [Style::Nova, Style::Vega] {
        for variant in [TabsVariant::Default, TabsVariant::Line] {
            for orientation in [TabsOrientation::Horizontal, TabsOrientation::Vertical] {
                with_build_context(|ctx| {
                    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                    let theme = theme();
                    theme.style.set(style);
                    let state = TabsState::new(Some("account".to_owned()));
                    state.orientation.set(orientation);
                    let list = TabsListState {
                        variant: StateCell::new(variant),
                        ..Default::default()
                    };
                    let mut group = fixture::Group::build(ctx).unwrap();
                    group
                        .configure(
                            ctx,
                            &theme,
                            &state,
                            &list,
                            TabsEvents::default(),
                            fixture::GroupProps {
                                disabled: &StateCell::new(false),
                                prefix: "padding",
                                keep_mounted: false,
                                all_disabled: false,
                            },
                        )
                        .unwrap();
                    let snapshot = frames::idle(group.as_mut(), ctx, (640.0, 520.0)).unwrap();
                    let bounds = |id| snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                    let list = bounds("padding-list");
                    let first = bounds("padding-account");
                    let last = bounds("padding-billing");
                    let (leading, trailing) = if orientation == TabsOrientation::Horizontal {
                        (first.x - list.x, list.x + list.width - last.x - last.width)
                    } else {
                        (
                            first.y - list.y,
                            list.y + list.height - last.y - last.height,
                        )
                    };
                    assert!(
                        (leading - 3.0).abs() < 0.001 && (trailing - 3.0).abs() < 0.001,
                        "source p-0.75 must reserve both edges: {style:?} {variant:?} {orientation:?}: {leading} {trailing}"
                    );
                });
            }
        }
    }
}
