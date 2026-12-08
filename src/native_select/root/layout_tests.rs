//! Intrinsic sizing survives the zero-height measurement host and retained option changes.
use super::*;
use crate::{native_select::NativeSelectOptionProps, test_frames as frames};
use gfx_ui::{
    input::{Key, ModifiersState, NamedKey},
    testing::with_build_context,
};

#[test]
fn an_open_popup_follows_its_anchor_to_the_side_with_room() {
    with_build_context(|ctx| {
        let mut scene = test_scene::setup(ctx, &NativeSelectState::default());
        scene
            .select
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let size = (520., 320.);
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        scene.select.model.toggle_open().unwrap();
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let bounds = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((bounds.y0, bounds.y1), (56., 133.));

        let item = scene.select.body_mut().b.id();
        scene.select.inset_top(px(260.));
        frames::idle(scene.as_mut(), ctx, size).unwrap();
        let bounds = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((bounds.y0, bounds.y1), (183., 260.));
        assert_eq!(scene.select.body_mut().b.id(), item);

        scene.select.inset_top(px(38.));
        frames::idle(scene.as_mut(), ctx, (520., 120.)).unwrap();
        let bounds = scene.select.inner.list.root.get_base().world_bounds();
        assert_eq!((bounds.y0, bounds.y1), (70., 120.));
        let context = scene.select.context();
        let scroll = context.scroll_snapshot().unwrap();
        assert_eq!((scroll.content_extent, scroll.viewport_extent), (75., 48.));
        context.set_scroll_top(100.).unwrap();
        frames::idle(scene.as_mut(), ctx, (520., 120.)).unwrap();
        assert_eq!(context.scroll_snapshot().unwrap().offset, 27.);
        assert_eq!(scene.select.body_mut().b.id(), item);
        for key in [NamedKey::End, NamedKey::Enter] {
            scene
                .select
                .model
                .key(&Key::Named(key), ModifiersState::empty())
                .unwrap();
            frames::idle(scene.as_mut(), ctx, (520., 120.)).unwrap();
        }
        assert_eq!(context.snapshot().unwrap().value, "c");
        assert!(!context.is_open().unwrap());
    });
}

#[test]
fn zero_height_measurement_keeps_intrinsic_width_live_when_an_option_label_changes() {
    with_build_context(|ctx| {
        let mut scene = test_scene::setup(ctx, &NativeSelectState::default());
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(scene.select.inner.measure_host.get_size().1, 0.);
        let id = scene.select.id();
        let before = scene.select.get_base().get_size().0;
        let owner = scene.select.context();
        scene
            .select
            .body_mut()
            .a
            .configure(
                ctx,
                &owner,
                NativeSelectOptionProps::new("a", "An extraordinarily long option label"),
            )
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let expanded = scene.select.get_base().get_size().0;
        assert!(
            expanded > before + 40.,
            "retained label growth must resize the native owner despite its zero-height measurement host: {before} -> {expanded}"
        );
        scene
            .select
            .body_mut()
            .a
            .configure(ctx, &owner, NativeSelectOptionProps::new("a", "Apple"))
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert!((scene.select.get_base().get_size().0 - before).abs() < 0.03);
        assert_eq!(scene.select.id(), id);
        assert_eq!(scene.select.inner.measure_host.get_size().1, 0.);
    });
}
