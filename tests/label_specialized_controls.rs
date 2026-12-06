//! The caption targets the source input; the visible control keeps its ordinary editor.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{SemanticRole, SemanticTargets},
        testing::with_build_context,
        var::State,
    },
    input_otp::{InputOTP, InputOTPEvents, InputOTPProps, InputOTPState},
    label::{Label, LabelProps},
    radio_group::{
        RadioGroup, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps, RadioGroupItemState,
        RadioGroupProps, RadioGroupState,
    },
    slider::{Slider, SliderEvents, SliderProps, SliderState, SliderValue},
    theme::{FONT_INTER, Theme},
};

#[component(hierarchy:root {explicit wrapper {radio} range_label {slider} code_label {otp {spacer}} named})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    explicit: Label,
    #[child]
    wrapper: Label,
    #[child]
    radio: RadioGroupItem<String>,
    #[child]
    range_label: Label,
    #[child]
    slider: Slider,
    #[child]
    code_label: Label,
    #[child]
    otp: InputOTP,
    #[child]
    spacer: Rect,
    #[child]
    named: Label,
}

#[test]
fn label_relations_use_the_radio_input_first_range_and_single_otp_editor() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(px(550.)).height(px(360.));
        scene.spacer.width(px(32.)).height(px(32.));
        let radio_id = scene.radio.id();
        let slider_id = scene.slider.id();
        let otp_id = scene.otp.id();
        for (label, key, target) in [
            (&mut scene.explicit, "external", Some(radio_id)),
            (&mut scene.wrapper, "wrapper", None),
            (&mut scene.range_label, "range", None),
            (&mut scene.code_label, "code", None),
            (&mut scene.named, "authored", Some(slider_id)),
        ] {
            label.automation_id(key);
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: key,
                        target,
                        has_custom_content: target.is_none(),
                        ..Default::default()
                    },
                )
                .unwrap();
        }
        scene.radio.automation_id("radio");
        scene.otp.automation_id("otp");
        scene.slider.automation_id("slider");
        let radio_state = RadioGroupItemState::default();
        let mut radio_props = RadioGroupItemProps::new("first".to_owned());
        radio_props.accessible_name = Some("authored radio");
        scene
            .radio
            .configure(ctx, &theme, &radio_state, radio_props.clone())
            .unwrap();

        let values = State::new(SliderValue::Array(vec![25., 80.]));
        let slider_state = SliderState::controlled(values.clone());
        scene
            .slider
            .configure(
                ctx,
                &theme,
                &slider_state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        let otp_state = InputOTPState::default();
        let mut otp_props = InputOTPProps {
            max_length: 4,
            ..Default::default()
        };
        scene
            .otp
            .configure(
                ctx,
                &theme,
                &otp_state,
                otp_props.clone(),
                InputOTPEvents::default(),
            )
            .unwrap();

        scene.slider.width(px(240.));
        let snapshot = frames::idle(scene.as_mut(), ctx, (550., 360.)).unwrap();
        let id = |key| snapshot.unique_node_by_automation_id(key).unwrap().id;
        let ranges: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|node| node.role == SemanticRole::Slider)
            .collect();
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].labelled_by, [id("range")]);
        assert!(ranges[1].labelled_by.is_empty());
        assert!(
            snapshot
                .unique_node_by_automation_id("slider")
                .unwrap()
                .labelled_by
                .is_empty()
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("radio")
                .unwrap()
                .labelled_by,
            [id("wrapper")]
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("otp")
                .unwrap()
                .labelled_by,
            [id("code")]
        );

        // Ordinary native buttons and the editor give priority to their explicit names.
        radio_props.native_button = true;
        scene
            .radio
            .configure(ctx, &theme, &radio_state, radio_props.clone())
            .unwrap();
        otp_props.accessible_name = "authored code";
        scene
            .otp
            .configure(
                ctx,
                &theme,
                &otp_state,
                otp_props,
                InputOTPEvents::default(),
            )
            .unwrap();
        let named = scene.named.id();
        scene
            .slider
            .configure(
                ctx,
                &theme,
                &slider_state,
                SliderProps {
                    labelled_by: Some(SemanticTargets::computed(move || vec![named])),
                    ..Default::default()
                },
                SliderEvents::default(),
            )
            .unwrap();
        scene.slider.width(px(240.));
        let authored = frames::idle(scene.as_mut(), ctx, (550., 360.)).unwrap();
        for key in ["radio", "otp"] {
            assert!(
                authored
                    .unique_node_by_automation_id(key)
                    .unwrap()
                    .labelled_by
                    .is_empty()
            );
        }
        let id = authored
            .unique_node_by_automation_id("authored")
            .unwrap()
            .id;
        assert!(
            authored
                .nodes
                .iter()
                .filter(|n| n.role == SemanticRole::Slider)
                .all(|n| n.labelled_by == [id])
        );
        assert_eq!(scene.radio.id(), radio_id);
        assert_eq!(scene.slider.id(), slider_id);
        assert_eq!(scene.otp.id(), otp_id);

        // A range can remove and lazily rebuild its inputs independently of the retained label.
        values.set(SliderValue::Array(vec![]));
        let empty = frames::idle(scene.as_mut(), ctx, (550., 360.)).unwrap();
        assert!(empty.nodes.iter().all(|n| n.role != SemanticRole::Slider));
        values.set(SliderValue::Array(vec![38.]));
        scene
            .slider
            .configure(
                ctx,
                &theme,
                &slider_state,
                SliderProps::default(),
                SliderEvents::default(),
            )
            .unwrap();
        scene.slider.width(px(240.));
        let restored = frames::idle(scene.as_mut(), ctx, (550., 360.)).unwrap();
        let range = restored
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Slider)
            .unwrap();
        assert_eq!(
            range.labelled_by,
            [restored.unique_node_by_automation_id("range").unwrap().id]
        );
        assert_ne!(range.id, ranges[0].id);
    });
}

#[test]
fn a_radio_group_releases_its_authored_name_when_the_property_is_removed() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let state = RadioGroupState::<String>::default();
        let mut group = RadioGroup::build(ctx).unwrap();
        group.automation_id("group");

        for name in [None, Some("Choice group"), Some(""), None] {
            group
                .configure(
                    ctx,
                    &theme,
                    &state,
                    RadioGroupProps {
                        accessible_name: name,
                        ..Default::default()
                    },
                    RadioGroupEvents::default(),
                )
                .unwrap();
            let tree = frames::idle(group.as_mut(), ctx, (250., 90.)).unwrap();
            let group = tree.unique_node_by_automation_id("group").unwrap();
            assert_eq!(
                group.name.as_deref(),
                name.filter(|value| !value.is_empty())
            );
        }
    });
}
