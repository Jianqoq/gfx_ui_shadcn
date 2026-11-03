//! Scroll-only frames preserve shaping and native identity.
use super::*;
#[test]
fn scrolling_preserves_prepared_glyphs_and_rejects_invalid_or_retired_updates() {
    let context = with_build_context(|ctx| {
        let mut scene =
            super::super::test_scene::setup(ctx, &NativeSelectState::multiple(vec!["a".into()]));
        let context = scene.select.context();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let topology = ctx.tree.structure_generation();
        let text_id = scene.select.body_mut().a.text.id();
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
        for offset in [20., 10000., -1., 3.75, 0.] {
            context.set_scroll_top(offset).unwrap();
            assert!(
                !ctx.tree
                    .is_dirty(scene.select.inner.list.content.id())
                    .unwrap(),
                "scroll transforms must not dirty Taffy"
            );
            frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
            assert_eq!(ctx.tree.structure_generation(), topology);
            assert_eq!(scene.select.body_mut().a.text.id(), text_id);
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
        }
        let before = context.scroll_snapshot().unwrap();
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(context.set_scroll_top(invalid).is_err());
            assert_eq!(context.scroll_snapshot().unwrap(), before);
        }
        // A pending reveal follows stable identity and the latest request, not an old input index.
        context.set_selected_index(Some(2)).unwrap();
        context.set_selected_index(Some(0)).unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(context.scroll_snapshot().unwrap().offset, 0.);
        context.set_scroll_top(10000.).unwrap();
        let old = context.scroll_snapshot().unwrap().offset;
        let rows = scene.select.body_mut();
        for part in [&mut rows.a, &mut rows.b, &mut rows.c] {
            part.text.font_size(11.);
        }
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let after = context.scroll_snapshot().unwrap();
        assert!(
            after.offset < old,
            "content shrink must clamp an existing offset"
        );
        assert_eq!(after.offset, after.content_extent - after.viewport_extent);
        context
    });
    assert!(context.scroll_snapshot().is_err());
    assert!(context.set_scroll_top(0.).is_err());
}
