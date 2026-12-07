use super::*;
use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context, var::StateCell};
use std::rc::Rc;

#[test]
fn authored_expansion_rebinds_without_changing_data_and_honors_an_outer_false() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let inner = Provider::new(ctx, root.as_ref()).unwrap();
        let outer = Provider::new(ctx, root.as_ref()).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let ordinary = reading.revision();
        let old = StateCell::new(true);
        let current = StateCell::new(false);
        inner.bind_source_expanded(Some(&old));
        assert!(reading.aria_markers(ctx)[0].expanded);
        outer.set_source_expanded(Some(false));
        assert!(reading.aria_markers(ctx).is_empty());
        inner.bind_source_expanded(Some(&current));
        outer.set_source_expanded(None);
        let rebound = reading.aria_revision();
        old.set(false);
        old.set(true);
        assert_eq!(reading.aria_revision(), rebound);
        assert!(reading.aria_markers(ctx).is_empty());
        current.set(true);
        assert!(reading.aria_markers(ctx)[0].expanded);
        assert_eq!(reading.revision(), ordinary);
        drop(inner);
        assert!(reading.aria_markers(ctx).is_empty());
        let retired = reading.aria_revision();
        current.set(false);
        assert_eq!(reading.aria_revision(), retired);
    });
}

#[test]
fn source_ancestors_edges_and_retirement_follow_the_physical_portal() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let owner = Rect::build(ctx).unwrap();
        let surface = Rect::build(ctx).unwrap();
        let child = Rect::build(ctx).unwrap();
        let image = Rect::build(ctx).unwrap();
        ctx.tree
            .set_children(root.id(), &[owner.id(), image.id()])
            .unwrap();
        ctx.tree.set_children(owner.id(), &[surface.id()]).unwrap();
        ctx.tree.set_children(surface.id(), &[child.id()]).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal()));
        let before = reading.presence_revision();
        let portal = Portal::new(ctx, owner.as_ref(), surface.as_ref()).unwrap();
        assert!(reading.presence_revision() > before);
        assert_eq!(
            reading
                .source_ancestors(ctx, child.id())
                .unwrap()
                .collect::<Vec<_>>(),
            vec![child.id(), surface.id()]
        );
        assert_eq!(reading.source_parent(ctx, surface.id()).unwrap(), None);
        assert_eq!(
            reading.source_parent(ctx, child.id()).unwrap(),
            Some(surface.id())
        );
        assert_eq!(
            reading.source_child_edges(ctx, root.id()).unwrap(),
            Some((image.id(), image.id()))
        );
        assert_eq!(reading.source_child_edges(ctx, owner.id()).unwrap(), None);
        let before = reading.presence_revision();
        drop(portal);
        assert!(reading.presence_revision() > before);
        assert_eq!(
            reading
                .source_ancestors(ctx, child.id())
                .unwrap()
                .collect::<Vec<_>>(),
            vec![child.id(), surface.id(), owner.id(), root.id()]
        );
        assert_eq!(
            reading.source_child_edges(ctx, root.id()).unwrap(),
            Some((owner.id(), image.id()))
        );
    });
}
#[test]
fn nested_portals_stop_css_but_presence_still_follows_logical_ownership() {
    with_build_context(|ctx| {
        let outer = Rect::build(ctx).unwrap();
        let surface = Rect::build(ctx).unwrap();
        let inner = Rect::build(ctx).unwrap();
        let inner_surface = Rect::build(ctx).unwrap();
        let child = Rect::build(ctx).unwrap();
        ctx.tree.set_children(outer.id(), &[surface.id()]).unwrap();
        ctx.tree.set_children(surface.id(), &[inner.id()]).unwrap();
        ctx.tree
            .set_children(inner.id(), &[inner_surface.id()])
            .unwrap();
        ctx.tree
            .set_children(inner_surface.id(), &[child.id()])
            .unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&outer.get_base().get_redraw_signal()));
        let _outer = Portal::new(ctx, outer.as_ref(), surface.as_ref()).unwrap();
        let _inner = Portal::new(ctx, inner.as_ref(), inner_surface.as_ref()).unwrap();
        let present = StateCell::new(true);
        let _presence = crate::data::Presence::new(ctx, outer.as_ref(), &present).unwrap();
        assert_eq!(
            reading
                .source_ancestors(ctx, child.id())
                .unwrap()
                .collect::<Vec<_>>(),
            vec![child.id(), inner_surface.id()]
        );
        assert!(reading.is_mounted(ctx, child.id()));
        present.set(false);
        assert!(
            !reading.is_mounted(ctx, child.id()),
            "render-null removes the logically owned Portal as well"
        );
        present.set(true);
        assert!(reading.is_mounted(ctx, child.id()));
        ctx.tree
            .set_children(surface.id(), &[inner.id(), child.id()])
            .unwrap();
        assert_eq!(
            reading
                .source_ancestors(ctx, child.id())
                .unwrap()
                .collect::<Vec<_>>(),
            vec![child.id(), surface.id()]
        );
        ctx.remove(inner.id()).unwrap();
        assert_eq!(
            reading
                .source_ancestors(ctx, child.id())
                .unwrap()
                .collect::<Vec<_>>(),
            vec![child.id(), surface.id()]
        );
    });
}
#[test]
fn portal_rejects_foreign_or_aliased_surfaces_before_changing_source_projection() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let reading = Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal()));
        let before = reading.presence_revision();
        assert!(Portal::new(ctx, owner.as_ref(), owner.as_ref()).is_err());
        with_build_context(|other| {
            let foreign = Rect::build(other).unwrap();
            assert!(Portal::new(ctx, owner.as_ref(), foreign.as_ref()).is_err());
            assert!(
                reading
                    .source_ancestors(other, foreign.id())
                    .unwrap()
                    .next()
                    .is_none()
            );
        });
        assert_eq!(reading.presence_revision(), before);
        assert_eq!(
            reading
                .source_ancestors(ctx, owner.id())
                .unwrap()
                .collect::<Vec<_>>(),
            vec![owner.id()]
        );
    });
}
