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
fn ancestor_queries_skip_their_own_container_and_follow_reparenting() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let outer = Provider::<Option<u32>>::new(ctx, tree.root.as_ref()).unwrap();
        let inner = Provider::<Option<u32>>::new(ctx, tree.left.as_ref()).unwrap();
        let sibling = Provider::<Option<u32>>::new(ctx, tree.right.as_ref()).unwrap();
        outer.value().set(Some(260));
        inner.value().set(Some(140));
        sibling.value().set(Some(190));

        let from_root =
            Reading::<Option<u32>>::new_source_ancestor(ctx, tree.root.as_ref()).unwrap();
        let from_inner =
            Reading::<Option<u32>>::new_source_ancestor(ctx, tree.left.as_ref()).unwrap();
        let from_child =
            Reading::<Option<u32>>::new_source_ancestor(ctx, tree.child.as_ref()).unwrap();
        assert_eq!(from_root.value().get_val(), None);
        assert_eq!(from_inner.value().get_val(), Some(260));
        assert_eq!(from_child.value().get_val(), Some(140));

        ctx.tree
            .set_children(tree.right.id(), &[tree.child.id()])
            .unwrap();
        from_child.prepare(ctx).unwrap();
        assert_eq!(from_child.value().get_val(), Some(190));
        inner.value().set(Some(150));
        assert_eq!(from_child.value().get_val(), Some(190));
        drop(sibling);
        from_child.prepare(ctx).unwrap();
        assert_eq!(from_child.value().get_val(), Some(260));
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

#[test]
fn a_foreign_provider_owner_is_rejected_even_when_its_numeric_id_exists_locally() {
    with_build_context(|ctx| {
        let local = Rect::build(ctx).unwrap();
        let provider = Provider::<u64>::new(ctx, local.as_ref()).unwrap();
        provider.value().set(71);
        let reading = Reading::<u64>::new(ctx, local.as_ref()).unwrap();
        with_build_context(|other| {
            let foreign = Rect::build(other).unwrap();
            assert_eq!(local.id(), foreign.id(), "exercise actual native ID reuse");
            let result = Provider::<u64>::new(ctx, foreign.as_ref());
            assert!(
                result.is_err(),
                "a foreign widget was registered against the local node"
            );
        });
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.value().get_val(), 71);
    });
}

#[test]
fn a_foreign_reading_owner_cannot_seed_a_local_context_registry() {
    with_build_context(|ctx| {
        let local = Rect::build(ctx).unwrap();
        with_build_context(|other| {
            let foreign = Rect::build(other).unwrap();
            assert_eq!(local.id(), foreign.id(), "exercise actual native ID reuse");
            let result = Reading::<bool>::new(ctx, foreign.as_ref());
            assert!(
                result.is_err(),
                "a foreign widget seeded a local hook and redraw owner"
            );
        });
        let provider = Provider::<bool>::new(ctx, local.as_ref()).unwrap();
        provider.value().set(true);
        let reading = Reading::<bool>::new(ctx, local.as_ref()).unwrap();
        assert!(reading.value().get_val());
    });
}

#[test]
fn recreated_context_handles_reuse_the_native_owner_cleanup_registration() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let registry = Registry::<u32>::get(ctx, tree.left.as_ref())
            .unwrap()
            .upgrade()
            .unwrap();
        let provider = Provider::<u32>::new(ctx, tree.left.as_ref()).unwrap();
        let reading = Reading::<u32>::new(ctx, tree.left.as_ref()).unwrap();
        drop((provider, reading));
        let baseline = (Rc::strong_count(&registry), Rc::weak_count(&registry));
        for value in 1..=200 {
            let provider = Provider::<u32>::new(ctx, tree.left.as_ref()).unwrap();
            provider.value().set(value);
            let reading = Reading::<u32>::new(ctx, tree.left.as_ref()).unwrap();
            assert_eq!(reading.value().get_val(), value);
            drop((provider, reading));
        }
        assert_eq!(
            (Rc::strong_count(&registry), Rc::weak_count(&registry)),
            baseline,
            "recreating handles on one live owner must not accumulate native cleanup leases"
        );
    });
}

#[test]
fn adding_and_removing_forest_roots_reuses_cleanup_and_releases_memberships() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let reading = Reading::<u32>::new(ctx, tree.child.as_ref()).unwrap();
        let registry = Registry::<u32>::get(ctx, tree.root.as_ref())
            .unwrap()
            .upgrade()
            .unwrap();
        let scope = ProviderRoots::<u32>::new(ctx, tree.root.as_ref()).unwrap();
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.remove_root(ctx, tree.left.as_ref()).unwrap();
        drop(scope);
        reading.prepare(ctx).unwrap();
        let baseline = (Rc::strong_count(&registry), Rc::weak_count(&registry));
        for value in 1..=200 {
            let scope = ProviderRoots::<u32>::new(ctx, tree.root.as_ref()).unwrap();
            scope.configure(ctx, Some(&StateCell::new(value))).unwrap();
            scope.add_root(ctx, tree.left.as_ref()).unwrap();
            assert_eq!(reading.value().get_val(), value);
            scope.remove_root(ctx, tree.left.as_ref()).unwrap();
            assert_eq!(reading.value().get_val(), 0);
            scope.add_root(ctx, tree.left.as_ref()).unwrap();
            drop(scope);
            reading.prepare(ctx).unwrap();
            assert_eq!(reading.value().get_val(), 0);
        }
        assert_eq!(
            (Rc::strong_count(&registry), Rc::weak_count(&registry)),
            baseline
        );
        assert!(registry.providers.borrow().is_empty());
        assert!(registry.groups.borrow().is_empty());
        assert!(
            registry
                .owners
                .borrow()
                .values()
                .all(|o| o.providers.is_empty() && o.groups.is_empty())
        );
    });
}

#[test]
fn removing_only_a_context_consumer_leaves_other_ancestry_resolution_for_preparation() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let provider = Provider::<u32>::new(ctx, tree.root.as_ref()).unwrap();
        provider.value().set(17);
        let removed = Reading::<u32>::new(ctx, tree.child.as_ref()).unwrap();
        let survivor = Reading::<u32>::new(ctx, tree.right.as_ref()).unwrap();
        let registry = Registry::<u32>::get(ctx, tree.root.as_ref())
            .unwrap()
            .upgrade()
            .unwrap();
        survivor.prepare(ctx).unwrap();
        let prepared = registry.prepared.get();
        ctx.remove(tree.child.id()).unwrap();
        // A consumer's retirement cannot change any surviving consumer's nearest provider.
        // Native tree removal already invalidates the next pass. Resolving the entire registry
        // here repeats the same work for every row in a batch of retiring consumers.
        assert_eq!(
            registry.prepared.get(),
            prepared,
            "consumer cleanup eagerly walked unrelated ancestry"
        );
        assert!(removed.prepare(ctx).is_err());
        assert_eq!(survivor.value().get_val(), 17);
        survivor.prepare(ctx).unwrap();
        provider.value().set(23);
        assert_eq!(survivor.value().get_val(), 23);
    });
}

#[test]
fn physical_scopes_invalidate_on_portal_lease_changes_without_rebuilding_the_tree() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let outer = Provider::<u32>::new(ctx, tree.root.as_ref()).unwrap();
        let left = Provider::<u32>::new(ctx, tree.left.as_ref()).unwrap();
        outer.value().set(9);
        left.value().set(7);
        let logical = Reading::<u32>::new(ctx, tree.child.as_ref()).unwrap();
        let physical = Reading::<u32>::new_source(ctx, tree.child.as_ref()).unwrap();
        let ancestor = Reading::<u32>::new_source_ancestor(ctx, tree.child.as_ref()).unwrap();
        assert_eq!(physical.value().get_val(), 7);
        let topology = ctx.tree.structure_generation();
        let portal =
            crate::data::source::Portal::new(ctx, tree.left.as_ref(), tree.child.as_ref()).unwrap();
        physical.prepare(ctx).unwrap();
        assert_eq!(ctx.tree.structure_generation(), topology);
        assert_eq!(logical.value().get_val(), 7);
        assert_eq!(physical.value().get_val(), 0);
        assert_eq!(ancestor.value().get_val(), 0);
        let local = Provider::<u32>::new(ctx, tree.child.as_ref()).unwrap();
        local.value().set(13);
        physical.prepare(ctx).unwrap();
        assert_eq!(physical.value().get_val(), 13);
        assert_eq!(logical.value().get_val(), 13);
        assert_eq!(ancestor.value().get_val(), 0);
        drop(local);
        physical.prepare(ctx).unwrap();
        assert_eq!(physical.value().get_val(), 0);
        assert_eq!(logical.value().get_val(), 7);
        drop(portal);
        physical.prepare(ctx).unwrap();
        assert_eq!(physical.value().get_val(), 7);
        assert_eq!(ancestor.value().get_val(), 7);
        ctx.tree
            .set_children(tree.right.id(), &[tree.child.id()])
            .unwrap();
        physical.prepare(ctx).unwrap();
        assert_eq!(physical.value().get_val(), 9);
        assert_eq!(logical.value().get_val(), 9);
        left.value().set(99);
        assert_eq!(physical.value().get_val(), 9);
    });
}

#[test]
fn source_matching_observes_shadowed_values_and_retires_departed_ancestors() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let outer = Provider::<Option<u64>>::new(ctx, tree.root.as_ref()).unwrap();
        let inner = Provider::<Option<u64>>::new(ctx, tree.left.as_ref()).unwrap();
        let right = Provider::<Option<u64>>::new(ctx, tree.right.as_ref()).unwrap();
        outer.value().set(Some(2));
        inner.value().set(Some(1));
        let reading =
            Reading::<Option<u64>>::new_source_matching(ctx, tree.child.as_ref(), |value| {
                value == Some(2)
            })
            .unwrap();
        let value = reading.value();
        assert_eq!(value.get_val(), Some(2));

        outer.value().set(Some(1));
        assert_eq!(value.get_val(), None);
        inner.value().set(Some(2));
        assert_eq!(value.get_val(), Some(2));

        ctx.tree
            .set_children(tree.right.id(), &[tree.child.id()])
            .unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(value.get_val(), None);
        inner.value().set(Some(1));
        inner.value().set(Some(2));
        assert_eq!(value.get_val(), None);

        right.value().set(Some(2));
        assert_eq!(value.get_val(), Some(2));
        drop(right);
        reading.prepare(ctx).unwrap();
        assert_eq!(value.get_val(), None);
        outer.value().set(Some(2));
        assert_eq!(value.get_val(), Some(2));

        let portal =
            crate::data::source::Portal::new(ctx, tree.right.as_ref(), tree.child.as_ref())
                .unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(value.get_val(), None);
        outer.value().set(None);
        outer.value().set(Some(2));
        assert_eq!(value.get_val(), None);
        drop(portal);
        reading.prepare(ctx).unwrap();
        assert_eq!(value.get_val(), Some(2));
    });
}

#[test]
fn authored_scopes_override_live_inheritance_on_the_same_portal_root() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let inherited = Provider::<u64>::inherited(ctx, tree.left.as_ref()).unwrap();
        let alias = Provider::<u64>::new(ctx, tree.left.as_ref()).unwrap();
        let forest = ProviderRoots::<u64>::new(ctx, tree.root.as_ref()).unwrap();
        forest.add_root(ctx, tree.left.as_ref()).unwrap();
        let forest_value = StateCell::new(17);
        forest.configure(ctx, Some(&forest_value)).unwrap();
        inherited.value().set(25);
        alias.value().set(31);
        let reading = Reading::<u64>::new(ctx, tree.child.as_ref()).unwrap();

        assert_eq!(reading.value().get_val(), 31);
        inherited.value().set(58);
        drop(alias);
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.value().get_val(), 17);
        forest.remove_root(ctx, tree.left.as_ref()).unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.value().get_val(), 58);
        inherited.value().set(64);
        assert_eq!(reading.value().get_val(), 64);

        let ancestor = Provider::<u64>::new(ctx, tree.root.as_ref()).unwrap();
        ancestor.value().set(49);
        drop(inherited);
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.value().get_val(), 49);
    });
}
