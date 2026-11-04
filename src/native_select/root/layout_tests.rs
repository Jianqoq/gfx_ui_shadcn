//! Intrinsic sizing survives the zero-height measurement host and retained option changes.
use super::*;
use crate::{native_select::NativeSelectOptionProps, test_frames as frames};
use gfx_ui::testing::with_build_context;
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
