//! Public context behavior: real native ancestry, alias composition, lifetime and consumers.
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider, DirectionReading, use_direction},
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        macros::component,
        testing::with_build_context,
        var::StateCell,
    },
    theme::{FONT_INTER, Theme},
    toggle::{ToggleEvents, ToggleProps, ToggleState},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};
#[component(hierarchy:root {label},initialize:initialize,prepare:prepare)]
struct Probe {
    #[child]
    root: Rect,
    #[child]
    label: Text,
    #[default(None)]
    reading: Option<DirectionReading>,
    #[default(None)]
    rendered: Option<Direction>,
}
impl Probe {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.reading = Some(use_direction(ctx, self.root.as_ref())?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let reading = self.reading.as_ref().unwrap();
        reading.prepare(ctx)?;
        let value = reading.source().get_val();
        if self.rendered != Some(value) {
            self.label.text(format!("{value:?}"));
            self.rendered = Some(value);
        }
        Ok(())
    }
    fn value(&self) -> Direction {
        self.reading.as_ref().unwrap().source().get_val()
    }
}
#[component(hierarchy:root {outside outer {inside nested {nested_value} portal {portal_value}} sibling {sibling_value}})]
struct Tree {
    #[child]
    root: Rect,
    #[child]
    outside: Probe,
    #[child]
    outer: DirectionProvider,
    #[child]
    inside: Probe,
    #[child]
    nested: DirectionProvider,
    #[child]
    nested_value: Probe,
    #[child]
    #[portal]
    portal: Rect,
    #[child]
    portal_value: Probe,
    #[child]
    sibling: DirectionProvider,
    #[child]
    sibling_value: Probe,
}
#[test]
fn default_nested_reset_portal_inheritance_and_sibling_isolation_follow_logical_ancestry() {
    with_build_context(|ctx| {
        let mut tree = Tree::build(ctx).unwrap();
        let rtl = StateCell::new(Direction::Rtl);
        tree.outer.configure(ctx, Some(&rtl)).unwrap();
        frames::idle(tree.as_mut(), ctx, (600.0, 400.0)).unwrap();
        assert_eq!(tree.outside.value(), Direction::Ltr);
        assert_eq!(tree.inside.value(), Direction::Rtl);
        assert_eq!(tree.nested_value.value(), Direction::Ltr);
        assert_eq!(tree.portal_value.value(), Direction::Rtl);
        assert_eq!(tree.sibling_value.value(), Direction::Ltr);
        let generation = ctx.tree.structure_generation();
        rtl.set(Direction::Ltr);
        assert_eq!(
            tree.inside.value(),
            Direction::Ltr,
            "live context updates before another layout"
        );
        assert_eq!(tree.portal_value.value(), Direction::Ltr);
        rtl.set(Direction::Rtl);
        assert_eq!(tree.inside.value(), Direction::Rtl);
        assert_eq!(tree.nested_value.value(), Direction::Ltr);
        assert_eq!(
            ctx.tree.structure_generation(),
            generation,
            "direction cannot rebuild descendants"
        );
    });
}
#[test]
fn provider_aliases_add_no_node_and_the_inner_alias_wins_even_at_the_same_physical_root() {
    with_build_context(|ctx| {
        let mut tree = DirectionProvider::<DirectionProvider<Probe>>::build(ctx).unwrap();
        assert_eq!(tree.id(), tree.root.id());
        assert_eq!(tree.id(), tree.root.root.id());
        assert_eq!(
            ctx.tree
                .node(tree.id())
                .unwrap()
                .child_ids()
                .collect::<Vec<_>>(),
            vec![tree.root.root.label.id()]
        );
        tree.configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        frames::idle(tree.as_mut(), ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.root.root.value(), Direction::Ltr);
        let inner = StateCell::new(Direction::Rtl);
        tree.root.configure(ctx, Some(&inner)).unwrap();
        assert_eq!(tree.root.root.value(), Direction::Rtl);
        tree.root.configure(ctx, None).unwrap();
        inner.set(Direction::Rtl);
        assert_eq!(
            tree.root.root.value(),
            Direction::Ltr,
            "omitted prop resets instead of inheriting"
        );
    });
}
#[test]
fn reparenting_rebinds_to_the_nearest_provider_and_releases_old_sources() {
    with_build_context(|ctx| {
        let mut tree = Tree::build(ctx).unwrap();
        let old = StateCell::new(Direction::Rtl);
        let next = StateCell::new(Direction::Ltr);
        tree.outer.configure(ctx, Some(&old)).unwrap();
        tree.sibling.configure(ctx, Some(&next)).unwrap();
        frames::idle(tree.as_mut(), ctx, (500.0, 400.0)).unwrap();
        let reading = tree.inside.reading.as_ref().unwrap();
        assert_eq!(tree.inside.value(), Direction::Rtl);
        ctx.tree
            .set_children(
                tree.sibling.id(),
                &[tree.sibling_value.id(), tree.inside.id()],
            )
            .unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(tree.inside.value(), Direction::Ltr);
        old.set(Direction::Ltr);
        old.set(Direction::Rtl);
        assert_eq!(tree.inside.value(), Direction::Ltr);
        next.set(Direction::Rtl);
        assert_eq!(tree.inside.value(), Direction::Rtl);
        let replacement = StateCell::new(Direction::Ltr);
        tree.sibling.configure(ctx, Some(&replacement)).unwrap();
        next.set(Direction::Ltr);
        next.set(Direction::Rtl);
        assert_eq!(tree.inside.value(), Direction::Ltr);
        ctx.tree
            .set_children(tree.root.id(), &[tree.inside.id()])
            .unwrap();
        reading.prepare(ctx).unwrap();
        replacement.set(Direction::Rtl);
        assert_eq!(
            tree.inside.value(),
            Direction::Ltr,
            "moving outside all providers restores the default"
        );
    });
}
#[test]
fn reading_drop_node_removal_and_window_teardown_retire_subscriptions_and_reject_other_windows() {
    let retained = with_build_context(|ctx| {
        let mut tree = DirectionProvider::<Rect>::build(ctx).unwrap();
        let rtl = StateCell::new(Direction::Rtl);
        tree.configure(ctx, Some(&rtl)).unwrap();
        let reading = use_direction(ctx, tree.root.as_ref()).unwrap();
        let value = reading.source();
        assert_eq!(value.get_val(), Direction::Rtl);
        with_build_context(|other| assert!(reading.prepare(other).is_err()));
        drop(reading);
        rtl.set(Direction::Ltr);
        assert_eq!(
            value.get_val(),
            Direction::Rtl,
            "dropped hooks must release provider watchers"
        );
        let reading = use_direction(ctx, tree.root.as_ref()).unwrap();
        let retained = reading.source();
        ctx.remove(tree.id()).unwrap();
        rtl.set(Direction::Rtl);
        assert_eq!(retained.get_val(), Direction::Ltr);
        assert!(reading.prepare(ctx).is_err());
        assert!(tree.configure(ctx, None).is_err());
        (reading, retained)
    });
    with_build_context(|other| assert!(retained.0.prepare(other).is_err()));
}
#[test]
fn provider_direction_controls_behavior_without_mirroring_css_layout_or_remounting_the_group() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut provider = DirectionProvider::<ToggleGroup>::build(ctx).unwrap();
        let direction = StateCell::new(Direction::Rtl);
        provider.configure(ctx, Some(&direction)).unwrap();
        let theme = Theme::default();
        provider
            .root
            .configure(
                &theme,
                &ToggleGroupState::default(),
                ToggleGroupProps::default(),
                ToggleGroupEvents::default(),
            )
            .unwrap();
        for label in ["A", "B"] {
            let theme = theme.clone();
            provider
                .root
                .handle()
                .push_with(label, move |item, ctx| {
                    item.configure(
                        ctx,
                        &theme,
                        &ToggleState::default(),
                        ToggleProps {
                            label,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )
                })
                .unwrap();
        }
        let snapshot = frames::idle(provider.as_mut(), ctx, (400.0, 240.0)).unwrap();
        let a = snapshot
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("A"))
            .unwrap();
        let b = snapshot
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("B"))
            .unwrap();
        // Base's Provider only supplies useDirection. DOM/CSS `dir` is a separate declaration.
        assert!(
            a.bounds.x < b.bounds.x,
            "a direction context cannot reverse the CSS row"
        );
        let ids = (a.id, b.id);
        direction.set(Direction::Ltr);
        let next = frames::idle(provider.as_mut(), ctx, (400.0, 240.0)).unwrap();
        assert_eq!(
            next.nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("A"))
                .unwrap()
                .id,
            ids.0
        );
        assert_eq!(
            next.nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("B"))
                .unwrap()
                .id,
            ids.1
        );
    });
}

#[test]
fn a_context_publication_cannot_resubscribe_another_hook_retired_by_an_observer() {
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let mut provider = DirectionProvider::<Rect>::build(ctx).unwrap();
        provider
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        let a = Rect::build(ctx).unwrap();
        let b = Rect::build(ctx).unwrap();
        let driver = Rect::build(ctx).unwrap();
        let first = use_direction(ctx, a.as_ref()).unwrap();
        let first_value = first.source();
        let second = use_direction(ctx, b.as_ref()).unwrap();
        let second_value = second.source();
        let first = Rc::new(RefCell::new(Some(first)));
        let second = Rc::new(RefCell::new(Some(second)));
        let other = second.clone();
        let _watch_first = first_value.watch(move |value| {
            if value == Direction::Rtl {
                other.borrow_mut().take();
            }
        });
        let other = first.clone();
        let _watch_second = second_value.watch(move |value| {
            if value == Direction::Rtl {
                other.borrow_mut().take();
            }
        });
        let driver = use_direction(ctx, driver.as_ref()).unwrap();
        ctx.tree
            .set_children(provider.id(), &[a.id(), b.id()])
            .unwrap();
        driver.prepare(ctx).unwrap();
        // Whichever observer runs first retires the other hook. Publishing a cached work list
        // must not rebind that retired hook, independent of the registry's iteration order.
        assert_eq!(
            [first_value.get_val(), second_value.get_val()]
                .iter()
                .filter(|&&d| d == Direction::Rtl)
                .count(),
            1
        );
    });
}

#[component(hierarchy:root {consumer})]
struct OwnedScope {
    #[child]
    root: Rect,
    #[child]
    consumer: Probe,
}
#[test]
fn removing_a_provider_subtree_does_not_publish_a_transient_default_to_retiring_consumers() {
    with_build_context(|ctx| {
        let mut provider = DirectionProvider::<OwnedScope>::build(ctx).unwrap();
        provider
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        frames::idle(provider.as_mut(), ctx, (300.0, 200.0)).unwrap();
        let reading = provider.root.consumer.reading.as_ref().unwrap();
        let value = reading.source();
        assert_eq!(value.get_val(), Direction::Rtl);
        provider.drop_widget(ctx).unwrap();
        assert_eq!(
            value.get_val(),
            Direction::Rtl,
            "unmount must retire subscriptions without a last spurious LTR publication"
        );
    });
}

#[test]
fn programmatic_direction_changes_schedule_native_preparation_without_an_input_event() {
    with_build_context(|ctx| {
        let mut provider = DirectionProvider::<Probe>::build(ctx).unwrap();
        let source = StateCell::new(Direction::Rtl);
        provider.configure(ctx, Some(&source)).unwrap();
        frames::idle(provider.as_mut(), ctx, (300.0, 200.0)).unwrap();
        let redraw = provider.get_base().get_redraw_signal();
        redraw.set(false);
        source.set(Direction::Ltr);
        assert!(
            redraw.get(),
            "a context hook must schedule its native consumer preparation after a programmatic value change"
        );
        frames::idle(provider.as_mut(), ctx, (300.0, 200.0)).unwrap();
        redraw.set(false);
        source.set(Direction::Ltr);
        assert!(
            !redraw.get(),
            "an equal context publication cannot request another frame"
        );
    });
}
