use super::*;
use crate::data::{Presence, Provider, source::Portal};
use gfx_ui::{elements::Rect, layout::StyleExt, testing::with_build_context};

fn field(ctx: &mut BuildContext, widget: &impl Widget) -> Provider {
    let provider = Provider::new(ctx, widget).unwrap();
    provider.set_named_group(NamedGroup::Field);
    provider
}

fn update(ctx: &BuildContext, readers: &[&FieldOpacity]) -> Vec<f32> {
    readers
        .iter()
        .map(|reader| {
            reader.prepare(ctx).unwrap();
            reader.opacity().get_val()
        })
        .collect()
}

#[test]
fn disabled_native_members_update_nested_groups_on_reparent_and_retirement() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let outer = Rect::build(ctx).unwrap();
        let inner = Rect::build(ctx).unwrap();
        let other = Rect::build(ctx).unwrap();
        let owner = Rect::build(ctx).unwrap();
        let outer_check = Rect::build(ctx).unwrap();
        let inner_check = Rect::build(ctx).unwrap();
        let other_check = Rect::build(ctx).unwrap();
        ctx.tree
            .set_children(root.id(), &[outer.id(), other.id()])
            .unwrap();
        ctx.tree
            .set_children(outer.id(), &[outer_check.id(), inner.id()])
            .unwrap();
        ctx.tree
            .set_children(inner.id(), &[inner_check.id(), owner.id()])
            .unwrap();
        ctx.tree
            .set_children(other.id(), &[other_check.id()])
            .unwrap();
        let _fields = [
            field(ctx, outer.as_ref()),
            field(ctx, inner.as_ref()),
            field(ctx, other.as_ref()),
        ];
        let outer_opacity = FieldOpacity::new(ctx, outer_check.as_ref());
        let inner_opacity = FieldOpacity::new(ctx, inner_check.as_ref());
        let other_opacity = FieldOpacity::new(ctx, other_check.as_ref());
        let readers = [&outer_opacity, &inner_opacity, &other_opacity];

        let first = Bindings::default();
        let second = Bindings::default();
        first.attach(ctx, owner.id()).unwrap();
        second.attach(ctx, owner.id()).unwrap();
        let state = StateCell::new(false);
        let control = NativeDisabledControl::new(ctx, owner.as_ref());
        control.bind(&first, &state);
        control.bind(&second, &StateCell::new(true));
        assert_eq!(update(ctx, &readers), [0.5, 0.5, 1.]);
        state.set(true);
        second.clear();
        assert_eq!(update(ctx, &readers), [0.5, 0.5, 1.]);

        ctx.tree
            .set_children(inner.id(), &[inner_check.id()])
            .unwrap();
        ctx.tree
            .set_children(other.id(), &[other_check.id(), owner.id()])
            .unwrap();
        assert_eq!(update(ctx, &readers), [1., 1., 0.5]);
        ctx.remove(owner.id()).unwrap();
        state.set(false);
        state.set(true);
        assert_eq!(update(ctx, &readers), [1., 1., 1.]);
    });
}

#[test]
fn hidden_members_remain_css_descendants_but_portals_and_removed_source_nodes_do_not() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let check = Rect::build(ctx).unwrap();
        let mut owner = Rect::build(ctx).unwrap();
        let surface = Rect::build(ctx).unwrap();
        let hidden = Rect::build(ctx).unwrap();
        ctx.tree
            .set_children(root.id(), &[check.id(), owner.id()])
            .unwrap();
        ctx.tree.set_children(owner.id(), &[surface.id()]).unwrap();
        ctx.tree.set_children(surface.id(), &[hidden.id()]).unwrap();
        let _field = field(ctx, root.as_ref());
        let opacity = FieldOpacity::new(ctx, check.as_ref());
        let scope = Bindings::default();
        scope.attach(ctx, hidden.id()).unwrap();
        let input = NativeDisabledControl::new(ctx, hidden.as_ref());
        input.bind(&scope, &StateCell::new(true));
        owner.visible(false);
        assert_eq!(update(ctx, &[&opacity]), [0.5]);

        let present = StateCell::new(true);
        let _presence = Presence::new(ctx, owner.as_ref(), &present).unwrap();
        present.set(false);
        assert_eq!(update(ctx, &[&opacity]), [1.]);
        present.set(true);
        assert_eq!(update(ctx, &[&opacity]), [0.5]);

        let portal = Portal::new(ctx, owner.as_ref(), surface.as_ref()).unwrap();
        assert_eq!(update(ctx, &[&opacity]), [1.]);
        drop(portal);
        assert_eq!(update(ctx, &[&opacity]), [0.5]);
    });
}
