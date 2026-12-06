#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    data::{DataAttributes, SourceElement},
    gfx_ui::{build::Widget, elements::Rect, macros::component, testing::with_build_context},
    label::{Label, LabelProps},
    theme::{FONT_INTER, Theme},
};

#[component(hierarchy:root {explicit implicit {control}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    explicit: Label,
    #[child]
    implicit: Label,
    #[child]
    control: DataAttributes<Button>,
}

#[test]
fn an_authored_source_tag_retargets_existing_explicit_and_implicit_labels() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene
            .control
            .root
            .configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Inner",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        let id = scene.control.id();
        scene
            .explicit
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "External",
                    target: Some(id),
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .implicit
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Wrapper",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.control.root.automation_id("control");
        scene.explicit.automation_id("explicit");
        scene.implicit.automation_id("implicit");
        for (tag, count) in [
            (None, 2),
            (Some(SourceElement::Link), 0),
            (Some(SourceElement::Button), 2),
            (Some(SourceElement::Other), 0),
            (Some(SourceElement::Image), 0),
            (None, 2),
        ] {
            scene.control.set_source_element(ctx, tag).unwrap();
            let snapshot = frames::idle(scene.as_mut(), ctx, (520., 160.)).unwrap();
            let owner = snapshot.unique_node_by_automation_id("control").unwrap();
            let labels = ["explicit", "implicit"]
                .map(|key| snapshot.unique_node_by_automation_id(key).unwrap().id);
            assert_eq!(owner.labelled_by, labels[..count]);
            assert_eq!(scene.control.id(), id);
        }
    });
}
