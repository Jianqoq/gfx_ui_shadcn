//! Multiple native roots share a nonvisual source scope, including same-root nesting.
use gfx_ui_shadcn::{
    direction::{Direction, DirectionProvider, DirectionScope, use_direction},
    gfx_ui::{
        build::Widget, elements::Rect, macros::component, testing::with_build_context,
        var::StateCell,
    },
};

#[component(hierarchy:root {left {left_child} right {right_child} alias {alias_child} outside})]
struct Tree {
    #[child]
    root: Rect,
    #[child]
    left: Rect,
    #[child]
    left_child: Rect,
    #[child]
    right: Rect,
    #[child]
    right_child: Rect,
    #[child]
    alias: DirectionProvider,
    #[child]
    alias_child: Rect,
    #[child]
    outside: Rect,
}

#[test]
fn parallel_roots_share_updates_without_a_layout_node_or_outside_context() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let left = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let right = use_direction(ctx, tree.right_child.as_ref()).unwrap();
        let outside = use_direction(ctx, tree.outside.as_ref()).unwrap();
        let owner = use_direction(ctx, tree.root.as_ref()).unwrap();
        let generation = ctx.tree.structure_generation();
        let children: Vec<_> = ctx.tree.node(tree.id()).unwrap().child_ids().collect();
        let scope = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        let direction = StateCell::new(Direction::Rtl);
        scope.configure(ctx, Some(&direction)).unwrap();
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.add_root(ctx, tree.right.as_ref()).unwrap();
        assert_eq!(left.source().get_val(), Direction::Rtl);
        assert_eq!(right.source().get_val(), Direction::Rtl);
        assert_eq!(outside.source().get_val(), Direction::Ltr);
        assert_eq!(owner.source().get_val(), Direction::Ltr);
        direction.set(Direction::Ltr);
        assert_eq!(left.source().get_val(), Direction::Ltr);
        assert_eq!(right.source().get_val(), Direction::Ltr);
        assert_eq!(ctx.tree.structure_generation(), generation);
        assert_eq!(
            ctx.tree
                .node(tree.id())
                .unwrap()
                .child_ids()
                .collect::<Vec<_>>(),
            children
        );
        let redraw = tree.get_base().get_redraw_signal();
        redraw.set(false);
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.prepare(ctx).unwrap();
        direction.set(Direction::Ltr);
        assert!(
            !redraw.get(),
            "equal sources and duplicate roots must stay idle"
        );
    });
}

#[test]
fn nested_forest_defaults_reset_same_root_context_and_aliases_remain_inside() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let left = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let right = use_direction(ctx, tree.right_child.as_ref()).unwrap();
        let alias = use_direction(ctx, tree.alias_child.as_ref()).unwrap();
        let outer = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        outer
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        outer.add_root(ctx, tree.left.as_ref()).unwrap();
        outer.add_root(ctx, tree.right.as_ref()).unwrap();
        outer.add_root(ctx, tree.alias.as_ref()).unwrap();
        assert_eq!(alias.source().get_val(), Direction::Ltr);
        let inner = outer.nested(ctx, tree.root.as_ref()).unwrap();
        inner.add_root(ctx, tree.left.as_ref()).unwrap();
        inner.add_root(ctx, tree.right.as_ref()).unwrap();
        assert_eq!(left.source().get_val(), Direction::Ltr);
        assert_eq!(right.source().get_val(), Direction::Ltr);
        let rtl = StateCell::new(Direction::Rtl);
        inner.configure(ctx, Some(&rtl)).unwrap();
        assert_eq!(left.source().get_val(), Direction::Rtl);
        inner.configure(ctx, None).unwrap();
        rtl.set(Direction::Rtl);
        assert_eq!(right.source().get_val(), Direction::Ltr);
        inner.remove_root(ctx, tree.left.as_ref()).unwrap();
        assert_eq!(left.source().get_val(), Direction::Rtl);
        assert_eq!(right.source().get_val(), Direction::Ltr);
        drop(inner);
        right.prepare(ctx).unwrap();
        assert_eq!(right.source().get_val(), Direction::Rtl);
    });
}

#[test]
fn removing_or_retiring_one_root_keeps_the_other_members_and_releases_old_inputs() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let left = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let right = use_direction(ctx, tree.right_child.as_ref()).unwrap();
        let scope = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        let old = StateCell::new(Direction::Rtl);
        scope.configure(ctx, Some(&old)).unwrap();
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.add_root(ctx, tree.right.as_ref()).unwrap();
        scope.remove_root(ctx, tree.left.as_ref()).unwrap();
        assert_eq!(left.source().get_val(), Direction::Ltr);
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        let current = StateCell::new(Direction::Ltr);
        scope.configure(ctx, Some(&current)).unwrap();
        old.set(Direction::Rtl);
        assert_eq!(left.source().get_val(), Direction::Ltr);
        ctx.remove(tree.left.id()).unwrap();
        scope.prepare(ctx).unwrap();
        current.set(Direction::Rtl);
        assert_eq!(right.source().get_val(), Direction::Rtl);
        assert_eq!(left.source().get_val(), Direction::Ltr);
        // Removing a native root detaches its children; generated subtree teardown removes them
        // individually. The surviving detached child reads default until it too is retired.
        left.prepare(ctx).unwrap();
        ctx.remove(tree.left_child.id()).unwrap();
        assert!(left.prepare(ctx).is_err());
    });
}

#[test]
fn owner_removal_retires_surviving_members_even_when_the_scope_is_retained() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let left = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let right = use_direction(ctx, tree.right_child.as_ref()).unwrap();
        let scope = DirectionScope::new(ctx, tree.outside.as_ref()).unwrap();
        let direction = StateCell::new(Direction::Rtl);
        scope.configure(ctx, Some(&direction)).unwrap();
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.add_root(ctx, tree.right.as_ref()).unwrap();
        ctx.remove(tree.outside.id()).unwrap();
        assert_eq!(left.source().get_val(), Direction::Ltr);
        assert_eq!(right.source().get_val(), Direction::Ltr);
        direction.set(Direction::Rtl);
        assert_eq!(left.source().get_val(), Direction::Ltr);
        assert!(scope.configure(ctx, None).is_err());
    });
}

#[test]
fn foreign_ambiguous_and_overlapping_roots_are_rejected_without_rebinding() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let reading = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let first = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        let rtl = StateCell::new(Direction::Rtl);
        first.configure(ctx, Some(&rtl)).unwrap();
        first.add_root(ctx, tree.left.as_ref()).unwrap();
        let unrelated = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        assert!(unrelated.add_root(ctx, tree.left.as_ref()).is_err());
        assert!(first.add_root(ctx, tree.left_child.as_ref()).is_err());
        assert_eq!(reading.source().get_val(), Direction::Rtl);
        with_build_context(|other| {
            let foreign = Tree::build(other).unwrap();
            assert_eq!(foreign.left.id(), tree.left.id());
            assert!(first.add_root(ctx, foreign.left.as_ref()).is_err());
            assert!(first.configure(other, None).is_err());
            assert!(first.nested(other, foreign.root.as_ref()).is_err());
        });
        rtl.set(Direction::Ltr);
        assert_eq!(reading.source().get_val(), Direction::Ltr);
    });
}

#[test]
fn retained_scope_and_readings_release_their_sources_when_the_native_window_closes() {
    let (scope, source, left_value, right_value) = with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let left = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let right = use_direction(ctx, tree.right_child.as_ref()).unwrap();
        let scope = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        let source = StateCell::new(Direction::Rtl);
        scope.configure(ctx, Some(&source)).unwrap();
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.add_root(ctx, tree.right.as_ref()).unwrap();
        // Keep the handles, not only their outputs, across native context teardown.
        (scope, source, left, right)
    });
    let values = (
        left_value.source().get_val(),
        right_value.source().get_val(),
    );
    source.set(Direction::Ltr);
    assert_eq!(
        (
            left_value.source().get_val(),
            right_value.source().get_val()
        ),
        values
    );
    with_build_context(|other| {
        assert!(scope.prepare(other).is_err());
        assert!(left_value.prepare(other).is_err());
        assert!(right_value.prepare(other).is_err());
    });
}

#[test]
fn nested_scopes_keep_independent_native_owners_and_do_not_retain_the_parent_source() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let reading = use_direction(ctx, tree.left_child.as_ref()).unwrap();
        let outer = DirectionScope::new(ctx, tree.outside.as_ref()).unwrap();
        let old = StateCell::new(Direction::Rtl);
        outer.configure(ctx, Some(&old)).unwrap();
        outer.add_root(ctx, tree.left.as_ref()).unwrap();
        let inner = outer.nested(ctx, tree.root.as_ref()).unwrap();
        let current = StateCell::new(Direction::Ltr);
        inner.configure(ctx, Some(&current)).unwrap();
        inner.add_root(ctx, tree.left.as_ref()).unwrap();
        ctx.remove(tree.outside.id()).unwrap();
        current.set(Direction::Rtl);
        assert_eq!(reading.source().get_val(), Direction::Rtl);
        old.set(Direction::Ltr);
        assert_eq!(reading.source().get_val(), Direction::Rtl);
        assert!(outer.configure(ctx, None).is_err());
        drop(outer);
        current.set(Direction::Ltr);
        assert_eq!(reading.source().get_val(), Direction::Ltr);
        inner.prepare(ctx).unwrap();
    });
}

#[test]
fn reparenting_cannot_silently_turn_disjoint_scope_roots_into_overlapping_scopes() {
    with_build_context(|ctx| {
        let tree = Tree::build(ctx).unwrap();
        let reading = use_direction(ctx, tree.right_child.as_ref()).unwrap();
        let scope = DirectionScope::new(ctx, tree.root.as_ref()).unwrap();
        scope
            .configure(ctx, Some(&StateCell::new(Direction::Rtl)))
            .unwrap();
        scope.add_root(ctx, tree.left.as_ref()).unwrap();
        scope.add_root(ctx, tree.right.as_ref()).unwrap();
        ctx.tree
            .set_children(tree.left.id(), &[tree.left_child.id(), tree.right.id()])
            .unwrap();
        assert!(
            reading.prepare(ctx).is_err(),
            "invalid forests must fail before rebinding"
        );
        ctx.tree
            .set_children(
                tree.root.id(),
                &[
                    tree.left.id(),
                    tree.right.id(),
                    tree.alias.id(),
                    tree.outside.id(),
                ],
            )
            .unwrap();
        reading.prepare(ctx).unwrap();
        assert_eq!(reading.source().get_val(), Direction::Rtl);
    });
}
