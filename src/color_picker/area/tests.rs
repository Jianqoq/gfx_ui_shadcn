use super::*;
use crate::color_picker::{ColorPickerState, model::Model};
use gfx_ui::testing::{semantic_snapshot, with_build_context};

#[component(hierarchy:root {area})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    area: ColorArea,
}
#[test]
fn real_area_layout_exposes_two_axes_and_settles_after_preview_and_collapse() {
    with_build_context(|ctx| {
        let mut host = Host::build(ctx).unwrap();
        host.root
            .width(px(440.))
            .height(px(320.))
            .pad(px(16.))
            .flex_direction(flex_column())
            .align_items(align_start());
        let model = Model::new(ctx, host.as_ref()).unwrap();
        model
            .configure(
                ctx,
                &ColorPickerState::new(Color::WHITE),
                Default::default(),
            )
            .unwrap();
        host.area
            .configure(ctx, &Theme::default(), &model.context())
            .unwrap();
        host.area.width(px(300.)).height(px(180.));
        model.context().set_saturation_value(0.25, 0.75).unwrap();
        crate::test_frames::idle(host.as_mut(), ctx, (440., 320.)).unwrap();
        assert!(host.area.ready.get_val());
        let snapshot = semantic_snapshot(host.as_mut(), ctx, (440., 320.)).unwrap();
        for (name, value) in [("Saturation (%)", 25.), ("Brightness (%)", 75.)] {
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.name.as_deref() == Some(name))
                .unwrap();
            assert_eq!(node.role, SemanticRole::Slider);
            assert_eq!(node.value, Some(AutomationValue::Number(value)));
            assert!(node.value_settable);
            assert!(!node.disabled);
        }
        host.area.marker_mut().width(px(20.)).height(px(24.));
        crate::test_frames::idle(host.as_mut(), ctx, (440., 320.)).unwrap();
        let transform = host.area.marker.get_val().as_coeffs();
        assert_eq!(
            (transform[4], transform[5]),
            (65., 33.),
            "custom marker must stay centered on its color coordinate"
        );
        host.area.width(px(0.)).height(px(0.));
        crate::test_frames::idle(host.as_mut(), ctx, (440., 320.)).unwrap();
        assert!(!host.area.ready.get_val());
        assert!(host.area.pointer.geometry.get().is_none());
    });
}
