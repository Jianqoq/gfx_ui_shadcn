use super::*;
use crate::progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps};
use gfx_ui::{
    elements::Text,
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
};
#[component(hierarchy:root {label {text} value track {indicator}})]
struct Scene {
    #[child]
    root: Progress,
    #[child]
    label: ProgressLabel,
    #[child]
    text: Text,
    #[child]
    value: ProgressValue,
    #[child]
    track: super::super::ProgressTrack,
    #[child]
    indicator: super::super::ProgressIndicator,
}
#[test]
fn every_native_part_publishes_source_slots_and_only_status_changes_republish_attributes() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let theme = Theme::default();
        let source = StateCell::new(Some(40.));
        let mut scene = Scene::build(ctx).unwrap();
        theme.provide_text_style(ctx, scene.id()).unwrap();
        scene
            .root
            .configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        scene.label.configure(ctx, &theme).unwrap();
        scene.text.text("Transfer".to_owned());
        scene
            .value
            .configure(ctx, &theme, ProgressValueProps::default())
            .unwrap();
        scene.track.configure(ctx, &theme).unwrap();
        scene.indicator.configure(ctx, &theme).unwrap();
        let data = crate::data::Reading::new(
            ctx,
            std::rc::Rc::downgrade(&scene.get_base().get_redraw_signal()),
        );
        let browser: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/progress-parts-browser.json"
        ))
        .unwrap();
        let nodes = [
            (scene.id(), "basic", "progress"),
            (scene.label.id(), "basic-label", "progress-label"),
            (scene.value.id(), "basic-value", "progress-value"),
            (scene.root.track.id(), "basic-track", "progress-track"),
            (
                scene.root.indicator.id(),
                "basic-indicator",
                "progress-indicator",
            ),
            (scene.track.id(), "extra-empty", "progress-track"),
            (
                scene.indicator.id(),
                "basic-indicator",
                "progress-indicator",
            ),
        ];
        let mut initial_revision = 0;
        for (index, value) in [Some(40.), Some(80.), None, Some(-0.)]
            .into_iter()
            .enumerate()
        {
            source.set(value);
            settled_semantic_snapshot(scene.as_mut(), ctx, (300., 140.)).unwrap();
            for (id, reference, slot) in nodes {
                let state = browser["profiles"][0]["phases"][index]["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|node| node["id"] == reference)
                    .unwrap()["status"]
                    .as_str()
                    .unwrap();
                assert!(data.matches(ctx, id, "slot", slot));
                for status in ["indeterminate", "progressing", "complete"] {
                    assert_eq!(
                        data.contains(ctx, id, status),
                        status == state,
                        "{slot}: {status}"
                    );
                }
            }
            if index == 0 {
                initial_revision = data.revision();
            }
            if index == 1 {
                assert_eq!(
                    data.revision(),
                    initial_revision,
                    "ordinary value updates rebuilt data-* attributes"
                );
            }
        }
    });
}
