use super::*;
use gfx_ui::{elements::Rect, layout::StyleExt, prelude::*, testing::with_build_context};
thread_local! { static COMPUTES: Cell<u32> = const { Cell::new(0) }; }
struct TestFamily;
impl Family for TestFamily {
    const NAME: &'static str = "Test";
    type Kind = ();
    type Scope = u32;
    type Facts = u32;
    fn compute(
        _: &BuildContext,
        live: &Entries<Self>,
        _data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, u32>> {
        COMPUTES.set(COMPUTES.get() + 1);
        Ok(live
            .iter()
            .map(|(&id, e)| (id, e.scope.get().unwrap_or_default()))
            .collect())
    }
}
#[test]
fn stable_frames_and_geometry_changes_reuse_facts_and_only_structure_or_changed_scope_invalidates()
{
    COMPUTES.set(0);
    with_build_context(|ctx| {
        let mut root = Rect::build(ctx).unwrap();
        let part = Part::<TestFamily>::new(ctx, root.as_ref(), ()).unwrap();
        let a = StateCell::new(7);
        let b = StateCell::new(9);
        part.bind_scope_source(&a);
        part.prepare(ctx).unwrap();
        assert_eq!(part.facts().get_val(), 7);
        assert_eq!(COMPUTES.get(), 1);
        for width in 400..500 {
            root.width(px(width as f32));
            part.prepare(ctx).unwrap();
        }
        assert_eq!(
            COMPUTES.get(),
            1,
            "pixel resizing cannot rebuild structural selectors"
        );
        a.set(7);
        part.prepare(ctx).unwrap();
        assert_eq!(
            COMPUTES.get(),
            1,
            "equal scope publication has no structural effect"
        );
        a.set(8);
        part.prepare(ctx).unwrap();
        assert_eq!(part.facts().get_val(), 8);
        assert_eq!(COMPUTES.get(), 2);
        part.bindings.clear();
        part.bind_scope_source(&b);
        part.prepare(ctx).unwrap();
        assert_eq!(part.facts().get_val(), 9);
        assert_eq!(COMPUTES.get(), 3);
        a.set(80);
        part.prepare(ctx).unwrap();
        assert_eq!(part.facts().get_val(), 9);
        assert_eq!(COMPUTES.get(), 3, "the replaced source has retired");
        let child = Rect::build(ctx).unwrap();
        ctx.tree.set_children(root.id(), &[child.id()]).unwrap();
        part.prepare(ctx).unwrap();
        assert_eq!(COMPUTES.get(), 4);
    });
}
#[test]
fn retiring_an_old_registration_cannot_erase_the_new_alias_of_the_same_element() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let old = Part::<TestFamily>::new(ctx, root.as_ref(), ()).unwrap();
        let current = Part::<TestFamily>::new(ctx, root.as_ref(), ()).unwrap();
        let index = current.index.upgrade().unwrap();
        drop(old);
        assert_eq!(index.entries.borrow().len(), 1);
        current.bind_scope_source(&StateCell::new(42));
        current.prepare(ctx).unwrap();
        assert_eq!(current.facts().get_val(), 42);
        ctx.remove(root.id()).unwrap();
        assert!(current.validate(ctx).is_err());
        assert!(index.entries.borrow().is_empty());
    });
}
#[test]
fn membership_is_window_local_and_retired_parts_stop_publishing_even_when_retained() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let part = Part::<TestFamily>::new(ctx, root.as_ref(), ()).unwrap();
        let scope = StateCell::new(10);
        part.bind_scope_source(&scope);
        with_build_context(|other| {
            let other_root = Rect::build(other).unwrap();
            let other_part = Part::<TestFamily>::new(other, other_root.as_ref(), ()).unwrap();
            assert!(!part.index.ptr_eq(&other_part.index));
            assert!(part.validate(other).is_err());
        });
        part.prepare(ctx).unwrap();
        ctx.remove(root.id()).unwrap();
        let index = part.index.upgrade().unwrap();
        let revision = index.revision.get();
        scope.set(11);
        assert_eq!(index.revision.get(), revision);
        assert!(part.prepare(ctx).is_err());
    });
}

thread_local! { static ATTRIBUTE_COMPUTES: Cell<u32> = const { Cell::new(0) }; }
struct AttributeFamily;
impl Family for AttributeFamily {
    const NAME: &'static str = "Attributes";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = ();
    type Scope = ();
    type Facts = bool;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, bool>> {
        ATTRIBUTE_COMPUTES.set(ATTRIBUTE_COMPUTES.get() + 1);
        Ok(live
            .keys()
            .map(|&id| (id, data.matches(ctx, id, "size", "xs")))
            .collect())
    }
}
#[test]
fn attribute_changes_invalidate_only_families_that_read_attributes() {
    use crate::data::{Attributes, Provider};
    use gfx_ui::var::State;
    COMPUTES.set(0);
    ATTRIBUTE_COMPUTES.set(0);
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let data = Provider::new(ctx, root.as_ref()).unwrap();
        let values = State::new(Attributes::default());
        data.bind(ctx, &values).unwrap();
        let ordinary = Part::<TestFamily>::new(ctx, root.as_ref(), ()).unwrap();
        let attributes = Part::<AttributeFamily>::new(ctx, root.as_ref(), ()).unwrap();
        ordinary.prepare(ctx).unwrap();
        attributes.prepare(ctx).unwrap();
        assert!(!attributes.facts().get_val());
        values.set(Attributes::default().with("size", "xs"));
        ordinary.prepare(ctx).unwrap();
        attributes.prepare(ctx).unwrap();
        assert_eq!(COMPUTES.get(), 1);
        assert_eq!(ATTRIBUTE_COMPUTES.get(), 2);
        assert!(attributes.facts().get_val());
        values.set(Attributes::default().with("size", "xs"));
        ordinary.prepare(ctx).unwrap();
        attributes.prepare(ctx).unwrap();
        assert_eq!(COMPUTES.get(), 1);
        assert_eq!(
            ATTRIBUTE_COMPUTES.get(),
            2,
            "equal metadata retains prepared selectors"
        );
    });
}

#[test]
fn dropping_a_part_releases_owned_resources_even_while_its_primitive_is_alive() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let part = Part::<TestFamily>::new(ctx, root.as_ref(), ()).unwrap();
        let resource = Rc::new(());
        let weak = Rc::downgrade(&resource);
        part.bindings.on_retire(move || drop(resource));
        drop(part);
        assert!(ctx.tree.has_node(root.id()));
        assert!(
            weak.upgrade().is_none(),
            "dropping a part must not retain its resources until native-node removal"
        );
    });
}

#[test]
fn event_time_queries_preserve_depth_first_order_and_see_reparenting_before_prepare() {
    with_build_context(|ctx| {
        let owner = Rect::build(ctx).unwrap();
        let parent = Rect::build(ctx).unwrap();
        let wrapper = Rect::build(ctx).unwrap();
        let first = Rect::build(ctx).unwrap();
        let second = Rect::build(ctx).unwrap();
        let elsewhere = Rect::build(ctx).unwrap();
        let origin = Part::<TestFamily>::new(ctx, owner.as_ref(), ()).unwrap();
        let a = Part::<TestFamily>::new(ctx, first.as_ref(), ()).unwrap();
        let b = Part::<TestFamily>::new(ctx, second.as_ref(), ()).unwrap();
        a.bind_scope_source(&StateCell::new(1));
        b.bind_scope_source(&StateCell::new(1));
        ctx.tree
            .set_children(parent.id(), &[wrapper.id(), second.id(), owner.id()])
            .unwrap();
        ctx.tree.set_children(wrapper.id(), &[first.id()]).unwrap();
        let reading = origin.reading();
        let input = |entry: &Entry<TestFamily>| entry.scope.get() == Some(1);
        assert_eq!(
            reading.first_descendant(ctx, parent.id(), input).unwrap(),
            Some(first.id())
        );
        // A deferred-event selector cannot use the previous frame's prepared ancestry.
        ctx.tree.set_children(wrapper.id(), &[]).unwrap();
        ctx.tree
            .set_children(elsewhere.id(), &[first.id()])
            .unwrap();
        assert_eq!(
            reading.first_descendant(ctx, parent.id(), input).unwrap(),
            Some(second.id())
        );
        ctx.remove(second.id()).unwrap();
        assert_eq!(
            reading.first_descendant(ctx, parent.id(), input).unwrap(),
            None
        );
        with_build_context(|foreign| {
            let other = Rect::build(foreign).unwrap();
            assert!(
                reading
                    .first_descendant(foreign, other.id(), input)
                    .is_err()
            );
        });
        drop(origin);
        assert_eq!(
            reading
                .first_descendant(ctx, elsewhere.id(), input)
                .unwrap(),
            None
        );
    });
}

#[test]
fn render_null_ancestors_invalidate_membership_even_without_attribute_selectors() {
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let child = Rect::build(ctx).unwrap();
        ctx.tree.set_children(root.id(), &[child.id()]).unwrap();
        let mounted = StateCell::new(true);
        let _presence = crate::data::Presence::new(ctx, root.as_ref(), &mounted).unwrap();
        let part = Part::<TestFamily>::new(ctx, child.as_ref(), ()).unwrap();
        part.bind_scope_source(&StateCell::new(7));
        part.prepare(ctx).unwrap();
        assert_eq!(part.facts().get_val(), 7);
        mounted.set(false);
        part.prepare(ctx).unwrap();
        assert_eq!(
            part.facts().get_val(),
            0,
            "an absent subtree has no structural member"
        );
        mounted.set(true);
        part.prepare(ctx).unwrap();
        assert_eq!(part.facts().get_val(), 7);
    });
}
