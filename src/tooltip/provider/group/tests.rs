use super::*;
use crate::{theme::FONT_INTER, tooltip::TooltipProvider};
use gfx_ui::{
    build::Widget,
    elements::{Rect, Text},
    macros::component,
    testing::{semantic_snapshot, with_build_context},
};
use std::time::Duration;
#[component(hierarchy:root {a b})]
struct Tree {
    #[child]
    root: Rect,
    #[child]
    a: Rect,
    #[child]
    b: Rect,
}
fn member(id: ElementId) -> (Rc<Member>, StateCell<bool>, Rc<Cell<u32>>) {
    let open = StateCell::new(true);
    let input = open.clone();
    let closed = Rc::new(Cell::new(0));
    let count = closed.clone();
    let output = open.clone();
    let member = Member::new(
        id,
        move || input.get_val(),
        move || {
            count.set(count.get() + 1);
            output.set(false);
            Ok(())
        },
    );
    (member, open, closed)
}
#[test]
fn first_open_preserves_animation_and_peer_takeover_is_instant_without_resetting_the_winner() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let owner = Owner::new(ctx, tree.root.as_ref()).unwrap();
        let g = owner.group();
        g.configure(TooltipProviderProps {
            delay: Duration::from_millis(100),
            timeout: Duration::ZERO,
            ..Default::default()
        })
        .unwrap();
        let (a, _, count) = member(tree.a.id());
        let (b, open, _) = member(tree.b.id());
        g.opened(&a).unwrap();
        assert!(!a.instant.get_val());
        assert_eq!(g.delays.get_val().delay, Duration::ZERO);
        g.opened(&b).unwrap();
        assert!(a.instant.get_val());
        assert!(b.instant.get_val());
        assert_eq!(count.get(), 1);
        g.closed(&a).unwrap();
        assert!(g.is_current(&b));
        assert_eq!(g.delays.get_val().delay, Duration::ZERO);
        open.set(false);
        g.closed(&b).unwrap();
        assert!(g.current.borrow().is_none());
        assert!(!b.instant.get_val());
        assert_eq!(g.delays.get_val().delay, Duration::from_millis(100));
    });
}
#[test]
fn a_closed_member_keeps_the_source_grace_delay_and_a_new_owner_cancels_its_reset() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let owner = Owner::new(ctx, tree.root.as_ref()).unwrap();
        let g = owner.group();
        g.configure(TooltipProviderProps {
            delay: Duration::from_millis(600),
            ..Default::default()
        })
        .unwrap();
        let (a, open, _) = member(tree.a.id());
        let (b, _, _) = member(tree.b.id());
        g.opened(&a).unwrap();
        open.set(false);
        g.closed(&a).unwrap();
        assert!(g.pending.get().is_some());
        assert_eq!(g.delays.get_val().delay, Duration::ZERO);
        g.left(&a);
        assert_eq!(g.current.borrow().as_ref().unwrap().id, a.id);
        assert!(
            g.current
                .borrow()
                .as_ref()
                .unwrap()
                .member
                .upgrade()
                .is_none()
        );
        g.opened(&b).unwrap();
        assert!(g.pending.get().is_none());
        g.fire();
        assert!(g.is_current(&b));
        g.left(&b);
        assert_eq!(g.delays.get_val().delay, Duration::from_millis(600));
        assert!(g.current.borrow().is_none());
    });
}
#[test]
fn peer_close_callbacks_may_reenter_without_overwriting_the_newer_group_owner() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let owner = Owner::new(ctx, tree.root.as_ref()).unwrap();
        let g = owner.group();
        let (c, _, _) = member(tree.root.id());
        let weak_c = Rc::downgrade(&c);
        let weak_g = Rc::downgrade(&g);
        let a = Member::new(
            tree.a.id(),
            || true,
            move || weak_g.upgrade().unwrap().opened(&weak_c.upgrade().unwrap()),
        );
        let (b, _, _) = member(tree.b.id());
        g.opened(&a).unwrap();
        g.opened(&b).unwrap();
        assert!(g.is_current(&c));
        assert!(c.instant.get_val());
        assert_eq!(g.delays.get_val().delay, Duration::ZERO);
    });
}
#[test]
fn provider_removal_retires_group_readings_timers_and_callbacks_even_when_widgets_are_retained() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let scope = scoped::Provider::<GroupId>::new(ctx, tree.root.as_ref()).unwrap();
        let owner = Owner::new(ctx, tree.root.as_ref()).unwrap();
        let g = owner.group();
        scope.value().set(owner.id());
        let reading = GroupReading::new(ctx, tree.a.as_ref()).unwrap();
        assert!(Rc::ptr_eq(&reading.get().unwrap(), &g));
        let (a, open, closed) = member(tree.a.id());
        g.opened(&a).unwrap();
        open.set(false);
        g.closed(&a).unwrap();
        assert!(g.pending.get().is_some());
        ctx.remove(tree.root.id()).unwrap();
        assert!(!g.alive.get());
        assert!(g.pending.get().is_none());
        assert!(reading.get().is_none());
        assert!(g.configure(TooltipProviderProps::default()).is_err());
        assert!(g.opened(&a).is_err());
        g.fire();
        assert_eq!(closed.get(), 0);
    });
}
#[test]
fn provider_keeps_authored_layout_and_rejected_rebinding_keeps_the_previous_live_settings() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut provider = TooltipProvider::<Text>::build(ctx).unwrap();
        let id = provider.root.id();
        assert_eq!(id, provider.id());
        provider
            .root
            .text("Author content".to_owned())
            .font_size(14.0)
            .automation_id("body");
        let original = StateCell::new(TooltipProviderProps {
            delay: Duration::from_millis(100),
            ..Default::default()
        });
        provider.configure_source(ctx, &original).unwrap();
        let group = provider.group.as_ref().unwrap().group();
        let invalid = TooltipProviderProps {
            delay: Duration::MAX,
            ..Default::default()
        };
        assert!(provider.configure(ctx, invalid).is_err());
        original.set(TooltipProviderProps {
            delay: Duration::from_millis(200),
            ..Default::default()
        });
        assert_eq!(group.delays.get_val().delay, Duration::from_millis(200));
        let snapshot = semantic_snapshot(provider.as_mut(), ctx, (400.0, 300.0)).unwrap();
        assert!(snapshot.unique_node_by_automation_id("body").is_some());
        assert_eq!(provider.root.id(), id);
        with_build_context(|other| {
            assert!(
                provider
                    .configure(other, TooltipProviderProps::default())
                    .is_err()
            )
        });
    });
}

#[component(hierarchy:root {trigger tip})]
struct NativeRoot {
    #[child]
    root: Rect,
    #[child]
    trigger: crate::tooltip::TooltipTrigger,
    #[child]
    tip: crate::tooltip::Tooltip,
}
#[test]
fn closed_trigger_ownership_changes_do_not_restart_the_provider_grace_phase() {
    use crate::theme::Theme;
    use crate::tooltip::*;
    with_build_context(|ctx| {
        let mut provider = TooltipProvider::<NativeRoot>::build(ctx).unwrap();
        provider
            .configure(
                ctx,
                TooltipProviderProps {
                    timeout: Duration::from_secs(5),
                    ..Default::default()
                },
            )
            .unwrap();
        let active = StateCell::new(Some(provider.root.trigger.id()));
        let state = TooltipState::new(true).with_controlled_trigger(active.clone());
        provider
            .root
            .tip
            .configure::<Text, _>(
                ctx,
                &Theme::default(),
                &state,
                TooltipProps::default(),
                TooltipEvents::default(),
                |_, _, _| Ok(()),
            )
            .unwrap();
        provider
            .root
            .trigger
            .configure(
                ctx,
                &Theme::default(),
                &provider.root.tip.context(),
                TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Trigger",
                    ..Default::default()
                }),
                TooltipActionEvents::default(),
            )
            .unwrap();
        semantic_snapshot(provider.as_mut(), ctx, (640.0, 480.0)).unwrap();
        let group = provider.group.as_ref().unwrap().group();
        assert!(group.current.borrow().is_some());
        state.open.set(false);
        let pending = group.pending.get();
        assert!(pending.is_some());
        active.set(None);
        assert_eq!(
            group.pending.get(),
            pending,
            "clearing an already closed trigger cannot extend the source grace timeout"
        );
    });
}

#[test]
fn changing_only_provider_delays_keeps_the_existing_grace_deadline() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let owner = Owner::new(ctx, tree.root.as_ref()).unwrap();
        let group = owner.group();
        let (a, open, _) = member(tree.a.id());
        group.opened(&a).unwrap();
        open.set(false);
        group.closed(&a).unwrap();
        let pending = group.pending.get();
        assert!(pending.is_some());
        group
            .configure(TooltipProviderProps {
                delay: Duration::from_millis(100),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(
            group.pending.get(),
            pending,
            "delay changes do not retrigger the source timeout effect"
        );
        group
            .configure(TooltipProviderProps {
                delay: Duration::from_millis(100),
                timeout: Duration::from_millis(500),
                ..Default::default()
            })
            .unwrap();
        assert_ne!(
            group.pending.get(),
            pending,
            "a changed timeout does restart the closing owner's grace reservation"
        );
    });
}
#[test]
fn a_retained_retired_member_keeps_grace_identity_without_retaining_a_peer_close_callback() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let owner = Owner::new(ctx, tree.root.as_ref()).unwrap();
        let group = owner.group();
        let (a, open, closed) = member(tree.a.id());
        let (b, _, _) = member(tree.b.id());
        group.opened(&a).unwrap();
        open.set(false);
        group.closed(&a).unwrap();
        let pending = group.pending.get();
        group.left(&a);
        assert_eq!(group.pending.get(), pending);
        assert_eq!(group.delays.get_val().delay, Duration::ZERO);
        group.opened(&b).unwrap();
        assert!(b.instant.get_val());
        assert_eq!(
            closed.get(),
            0,
            "a closed unmounted tooltip no longer has the source group close context, even if its native box survives"
        );
    });
}
