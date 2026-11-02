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
