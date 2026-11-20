use super::*;
use gfx_ui::{
    build::Widget,
    elements::{DynChildren, Rect},
    testing::{semantic_snapshot, with_build_context},
};
#[test]
fn alias_priority_absence_empty_values_and_live_sources_follow_retained_ownership() {
    with_build_context(|ctx| {
        let node = DataAttributes::<DataAttributes<Rect>>::build(ctx).unwrap();
        assert_eq!(node.id(), node.root.id());
        assert_eq!(node.id(), node.root.root.id());
        let reading = Reading::new(ctx, Rc::downgrade(&node.get_base().get_redraw_signal()));
        let inner = State::new(Attributes::default().with("size", "sm"));
        let outer = State::new(Attributes::default().with("size", "xs"));
        node.root.configure(ctx, &inner).unwrap();
        node.configure(ctx, &outer).unwrap();
        assert!(reading.matches(ctx, node.id(), "size", "xs"));
        inner.set(Attributes::default().with("size", "default"));
        assert!(reading.matches(ctx, node.id(), "size", "xs"));
        outer.set(Attributes::default());
        assert!(reading.matches(ctx, node.id(), "size", "default"));
        outer.set(Attributes::default().with("size", ""));
        assert!(reading.matches(ctx, node.id(), "size", ""));
        assert!(!reading.matches(ctx, node.id(), "size", "default"));

        outer.set(Attributes::default().without("size"));
        assert!(!reading.contains(ctx, node.id(), "size"));
        assert!(
            reading
                .matching_values(ctx, "size", &["default", ""])
                .is_empty()
        );
        inner.set(Attributes::default().with("size", "later"));
        assert_eq!(reading.value(ctx, node.id(), "size"), None);
        outer.set(Attributes::default());
        assert!(reading.matches(ctx, node.id(), "size", "later"));
        ctx.remove(node.id()).unwrap();
        assert!(!reading.matches(ctx, node.id(), "size", ""));
        assert!(node.configure(ctx, &inner).is_err());
    });
}
#[test]
fn foreign_and_rejected_candidate_configuration_cannot_replace_committed_attributes() {
    with_build_context(|ctx| {
        let node = Rc::new(DataAttributes::<Rect>::build(ctx).unwrap());
        let source = State::new(Attributes::default().with("size", "sm"));
        node.configure(ctx, &source).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&node.get_base().get_redraw_signal()));
        with_build_context(|foreign| {
            assert!(
                node.configure(foreign, &State::new(Attributes::default()))
                    .is_err()
            )
        });
        let committed = node.clone();
        let mut candidate = DynChildren::build(ctx).unwrap();
        candidate
            .handle()
            .push_with::<Rect, _>(move |_, ctx| {
                committed.configure(ctx, &State::new(Attributes::default().with("size", "xs")))?;
                Ok(())
            })
            .unwrap();
        assert!(semantic_snapshot(candidate.as_mut(), ctx, (100., 100.)).is_err());
        source.set(Attributes::default().with("size", "xs"));
        assert!(reading.matches(ctx, node.id(), "size", "xs"));
    });
}
#[test]
fn copied_notifications_from_a_replaced_source_cannot_overwrite_the_new_attributes() {
    with_build_context(|ctx| {
        let node = DataAttributes::<Rect>::build(ctx).unwrap();
        let source = State::new(Attributes::default());
        let next = State::new(Attributes::default().with("size", "xs"));
        let entry = Rc::downgrade(&node.provider.as_ref().unwrap().0);
        let replaced = next.clone();
        let _first = source.watch(move || {
            let entry = entry.upgrade().unwrap();
            entry.bind_source(&replaced);
        });
        node.configure(ctx, &source).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&node.get_base().get_redraw_signal()));
        source.set(Attributes::default().with("size", "sm"));
        assert!(reading.matches(ctx, node.id(), "size", "xs"));
    });
}

#[test]
fn dropping_a_provider_releases_attributes_while_its_native_node_is_still_alive() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let provider = Provider::new(ctx, root.as_ref()).unwrap();
        provider
            .bind(ctx, &State::new(Attributes::default().with("size", "sm")))
            .unwrap();
        assert!(reading.matches(ctx, root.id(), "size", "sm"));
        drop(provider);
        assert!(ctx.tree.has_node(root.id()));
        assert!(!reading.matches(ctx, root.id(), "size", "sm"));
    });
}

#[test]
fn render_presence_follows_current_ancestry_and_cannot_be_overridden_by_alias_attributes() {
    with_build_context(|ctx| {
        let parent = Rect::build(ctx).unwrap();
        let other = Rect::build(ctx).unwrap();
        let child = DataAttributes::<Rect>::build(ctx).unwrap();
        child
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "child")),
            )
            .unwrap();
        ctx.tree.set_children(parent.id(), &[child.id()]).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&parent.get_base().get_redraw_signal()));
        let present = gfx_ui::var::StateCell::new(false);
        let _presence = Presence::new(ctx, parent.as_ref(), &present).unwrap();
        assert!(!reading.matches(ctx, child.id(), "slot", "child"));
        present.set(true);
        assert!(reading.matches(ctx, child.id(), "slot", "child"));
        present.set(false);
        ctx.tree.set_children(parent.id(), &[]).unwrap();
        ctx.tree.set_children(other.id(), &[child.id()]).unwrap();
        assert!(
            reading.matches(ctx, child.id(), "slot", "child"),
            "reparenting never uses a stale ancestry cache"
        );
        with_build_context(|foreign| {
            assert!(!reading.contains(foreign, child.id(), "slot"));
        });
        ctx.remove(child.id()).unwrap();
        let revision = reading.revision();
        present.set(true);
        assert!(!reading.contains(ctx, child.id(), "slot"));
        assert!(
            reading.revision() > revision,
            "the still-live ancestor updates, while its removed child stays absent"
        );
    });
}

#[test]
fn source_parent_skips_only_assembly_hosts_and_restores_authored_empty_elements_and_retirement() {
    #[gfx_ui::macros::component(hierarchy:root {host {child}})]
    struct Host {
        #[child]
        root: gfx_ui::elements::Rect,
        #[child]
        host: gfx_ui::elements::Rect,
        #[child]
        child: gfx_ui::elements::Rect,
    }
    gfx_ui::testing::with_build_context(|ctx| {
        use gfx_ui::build::Widget;
        let host = Host::build(ctx).unwrap();
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&host.root.get_base().get_redraw_signal()),
        );
        let transparent = Provider::children_host(ctx, host.host.as_ref()).unwrap();
        assert_eq!(
            reading.source_parent(ctx, host.child.id()).unwrap(),
            Some(host.root.id())
        );
        let authored = Provider::new(ctx, host.host.as_ref()).unwrap();
        authored
            .bind(ctx, &gfx_ui::var::State::new(Attributes::default()))
            .unwrap();
        assert_eq!(
            reading.source_parent(ctx, host.child.id()).unwrap(),
            Some(host.host.id()),
            "an authored element need not have a data-slot"
        );
        assert_eq!(
            reading.source_child_edges(ctx, host.root.id()).unwrap(),
            Some((host.host.id(), host.host.id()))
        );
        drop(authored);
        assert_eq!(
            reading.source_parent(ctx, host.child.id()).unwrap(),
            Some(host.root.id())
        );
        assert_eq!(
            reading.source_child_edges(ctx, host.root.id()).unwrap(),
            Some((host.child.id(), host.child.id()))
        );
        drop(transparent);
        assert_eq!(
            reading.source_parent(ctx, host.child.id()).unwrap(),
            Some(host.host.id())
        );
        gfx_ui::testing::with_build_context(|other| {
            let foreign = Host::build(other).unwrap();
            assert!(
                reading
                    .source_parent(other, foreign.child.id())
                    .unwrap()
                    .is_none()
            );
        });
    });
}

#[test]
fn effective_value_reads_preserve_live_priority_empty_absence_and_window_identity() {
    with_build_context(|ctx| {
        let node = DataAttributes::<DataAttributes<Rect>>::build(ctx).unwrap();
        let inner = State::new(Attributes::default().with("message-id", "inner"));
        let outer = State::new(Attributes::default().with("message-id", "outer"));
        node.root.configure(ctx, &inner).unwrap();
        node.configure(ctx, &outer).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&node.get_base().get_redraw_signal()));
        assert_eq!(
            reading.value(ctx, node.id(), "message-id").as_deref(),
            Some("outer")
        );
        outer.set(Attributes::default().with("message-id", ""));
        assert_eq!(
            reading.value(ctx, node.id(), "message-id").as_deref(),
            Some("")
        );
        outer.set(Attributes::default());
        assert_eq!(
            reading.value(ctx, node.id(), "message-id").as_deref(),
            Some("inner")
        );
        assert_eq!(reading.value(ctx, node.id(), "absent"), None);
        with_build_context(|foreign| {
            assert_eq!(reading.value(foreign, node.id(), "message-id"), None)
        });
        ctx.remove(node.id()).unwrap();
        assert_eq!(reading.value(ctx, node.id(), "message-id"), None);
    });
}

#[test]
fn foreign_widget_cannot_install_local_structural_data_with_a_reused_id() {
    with_build_context(|ctx| {
        let local = Rect::build(ctx).unwrap();
        with_build_context(|other| {
            let foreign = Rect::build(other).unwrap();
            assert_eq!(local.id(), foreign.id());
            let result = Provider::new(ctx, foreign.as_ref());
            assert!(
                result.is_err(),
                "a foreign widget acquired a local data provider"
            );
        });
        let accepted = Provider::new(ctx, local.as_ref()).unwrap();
        accepted.validate(ctx).unwrap();
    });
}

#[test]
fn slot_revision_ignores_unrelated_attributes_and_resolves_alias_removal() {
    with_build_context(|ctx| {
        let root = DataAttributes::<DataAttributes<Rect>>::build(ctx).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let authored = Attributes::default();
        let inner = State::new(authored.clone().with("slot", "button"));
        let outer = State::new(authored.clone());
        root.root.configure(ctx, &inner).unwrap();
        root.configure(ctx, &outer).unwrap();
        let first = reading.slot_revision();
        outer.set(authored.clone().with("state", "open"));
        assert_eq!(reading.slot_revision(), first);
        let current = || reading.read_declaration(ctx, root.id(), "slot", str::to_owned);
        assert_eq!(current(), Some(Some("button".to_owned())));
        outer.set(authored.clone().without("slot"));
        assert_ne!(reading.slot_revision(), first);
        assert_eq!(current(), Some(None));
        outer.set(authored.clone().with("slot", ""));
        assert_eq!(current(), Some(Some(String::new())));
        outer.set(authored);
        assert_eq!(current(), Some(Some("button".to_owned())));
    });
}
