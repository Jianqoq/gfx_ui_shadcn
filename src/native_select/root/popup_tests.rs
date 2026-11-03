//! Actual retained popup parts: density, selection semantics, candidate paint and glyph lifetime.
use super::*;
use crate::test_frames as frames;
use gfx_ui::{
    input::{Key, ModifiersState, NamedKey},
    testing::with_build_context,
};
#[test]
fn popup_rows_use_browser_target_sizes_without_remounting_listbox_options() {
    with_build_context(|ctx| {
        let state = NativeSelectState::default();
        let mut scene = super::test_scene::setup(ctx, &state);
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        scene.select.model.toggle_open().unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let rows = scene.select.body_mut();
        assert_eq!(
            [
                rows.a.get_base().get_size().1,
                rows.b.get_base().get_size().1,
                rows.c.get_base().get_size().1
            ],
            [25.; 3],
            "Chromium popup padding is 4px above/below normal 17px text, with a 24px minimum target"
        );
        assert_eq!(
            scene.select.inner.list.root.get_base().get_size().1,
            77.,
            "Three native popup options and two 1px borders"
        );
        let topology = ctx.tree.structure_generation();
        let glyphs: Vec<_> = scene
            .select
            .body_mut()
            .a
            .text
            .get_buffer()
            .layout_runs()
            .map(|r| r.glyphs.as_ptr())
            .collect();
        scene
            .select
            .body_mut()
            .a
            .text
            .get_buffer_mut()
            .set_redraw(false);
        scene
            .select
            .model
            .key(&Key::Named(NamedKey::ArrowDown), ModifiersState::empty())
            .unwrap();
        let context = scene.select.context();
        assert_eq!(context.snapshot().unwrap().value, "a");
        assert_eq!(&*scene.select.model.view().text.get_ref(), "Banana");
        assert!(
            !ctx.tree
                .is_dirty(scene.select.inner.list.content.id())
                .unwrap(),
            "candidate paint must not dirty option layout"
        );
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(ctx.tree.structure_generation(), topology);
        assert_eq!(
            glyphs,
            scene
                .select
                .body_mut()
                .a
                .text
                .get_buffer()
                .layout_runs()
                .map(|r| r.glyphs.as_ptr())
                .collect::<Vec<_>>()
        );
        assert!(!scene.select.body_mut().a.text.get_buffer().redraw());
        let c = scene.select.body_mut().c.id();
        scene.select.model.hover_option(c);
        assert_eq!(
            &*scene.select.model.view().text.get_ref(),
            "Banana",
            "pointer highlight does not replace keyboard caption preview"
        );
        scene
            .select
            .model
            .key(&Key::Named(NamedKey::Enter), ModifiersState::empty())
            .unwrap();
        assert_eq!(context.snapshot().unwrap().value, "c");
        assert!(!context.is_open().unwrap());
        scene.select.model.toggle_open().unwrap();
        let b = scene.select.body_mut().b.id();
        scene.select.model.hover_option(b);
        context.close().unwrap();
        assert_eq!(
            context.snapshot().unwrap().value,
            "c",
            "hover-only dismissal does not commit"
        );
        state.multiple.set(true);
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let rows = scene.select.body_mut();
        assert_eq!(
            [
                rows.a.get_base().get_size().1,
                rows.b.get_base().get_size().1,
                rows.c.get_base().get_size().1
            ],
            [17.; 3]
        );
    });
}
