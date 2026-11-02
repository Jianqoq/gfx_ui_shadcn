//! Real logical native ancestry and type/window isolation of nonvisual provider scopes.
use super::*;
use gfx_ui::{build::Widget, elements::Rect, macros::component, testing::with_build_context};
#[component(hierarchy:root {left {child} right})]
struct Tree {
    #[child]
    root: Rect,
    #[child]
    left: Rect,
    #[child]
    child: Rect,
    #[child]
    right: Rect,
}
#[test]
fn typed_contexts_share_topology_without_sharing_values_or_rebuilding_descendants() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let number = Provider::<u64>::new(ctx, tree.left.as_ref()).unwrap();
        let flag = Provider::<bool>::new(ctx, tree.left.as_ref()).unwrap();
        number.value().set(73);
        flag.value().set(true);
        let n = Reading::<u64>::new(ctx, tree.child.as_ref()).unwrap();
        let f = Reading::<bool>::new(ctx, tree.child.as_ref()).unwrap();
        assert_eq!(n.value().get_val(), 73);
        assert!(f.value().get_val());
        let structure = ctx.tree.structure_generation();
        number.value().set(94);
        assert_eq!(n.value().get_val(), 94);
        assert!(f.value().get_val());
        assert_eq!(ctx.tree.structure_generation(), structure);
        ctx.tree
            .set_children(tree.right.id(), &[tree.child.id()])
            .unwrap();
        n.prepare(ctx).unwrap();
        f.prepare(ctx).unwrap();
        assert_eq!(n.value().get_val(), 0);
        assert!(!f.value().get_val());
        number.value().set(100);
        flag.value().set(false);
        assert_eq!(n.value().get_val(), 0);
        ctx.tree
            .set_children(tree.left.id(), &[tree.child.id()])
            .unwrap();
        n.prepare(ctx).unwrap();
        f.prepare(ctx).unwrap();
        assert_eq!(n.value().get_val(), 100);
        assert!(!f.value().get_val());
    });
}
#[test]
fn alias_priority_and_retirement_are_scoped_to_the_real_owner_window() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let inner = Provider::<Option<u64>>::new(ctx, owner.as_ref()).unwrap();
        let outer = Provider::<Option<u64>>::new(ctx, owner.as_ref()).unwrap();
        inner.value().set(Some(1));
        outer.value().set(Some(2));
        let reading = Reading::<Option<u64>>::new(ctx, owner.as_ref()).unwrap();
        assert_eq!(reading.value().get_val(), Some(1));
        with_build_context(|other| {
            let _collision = Rect::build(other).unwrap();
            assert!(inner.validate(other).is_err());
            assert!(reading.prepare(other).is_err());
        });
        drop(inner);
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.value().get_val(), Some(2));
        let retained = reading.value();
        ctx.remove(owner.id()).unwrap();
        outer.value().set(Some(3));
        assert_eq!(retained.get_val(), Some(2));
        assert!(outer.validate(ctx).is_err());
        assert!(reading.prepare(ctx).is_err());
    });
}
