//! Label children share one flex row and keep their native identity through live layout changes.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    field::{FieldContext, FieldLabel, FieldLabelProps},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::AutomationBounds,
        testing::with_build_context,
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps},
    input_otp::{
        InputOTP, InputOTPEvents, InputOTPGroup, InputOTPProps, InputOTPSlot, InputOTPSlotProps,
        InputOTPState,
    },
    label::{Label, LabelProps},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    text_field::TextFieldState,
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

fn caption(label: &mut Label, ctx: &mut BuildContext, theme: &Theme, has_custom_content: bool) {
    label
        .configure(
            ctx,
            theme,
            LabelProps {
                text: "Billing",
                has_custom_content,
                ..Default::default()
            },
        )
        .unwrap();
    label.text.automation_id("prefix");
}

fn near(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.05, "{actual} != {expected}");
}

fn end(bounds: AutomationBounds) -> f32 {
    bounds.x + bounds.width
}

#[test]
fn authored_percentage_children_use_the_labels_single_flex_row() {
    for percentage in [100.0, 50.0] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::default();
            let mut label = Label::build(ctx).unwrap();
            label.width(px(432.0));
            caption(&mut label, ctx, &theme, true);
            let children = label.root.handle();
            children
                .push_with::<Text, _>(|text, _| {
                    text.text("name".to_owned()).automation_id("suffix");
                    Ok(())
                })
                .unwrap();
            children
                .push_with::<Input, _>(move |input, ctx| {
                    input.configure(
                        ctx,
                        &theme,
                        &TextFieldState::new("Member"),
                        InputProps::default(),
                        InputEvents::default(),
                    )?;
                    input.width(pct(percentage)).automation_id("wrapped");
                    Ok(())
                })
                .unwrap();
            let scene = frames::idle(label.as_mut(), ctx, (600.0, 100.0)).unwrap();
            let bounds = |id| scene.unique_node_by_automation_id(id).unwrap().bounds;
            let (prefix, suffix, editor) = (bounds("prefix"), bounds("suffix"), bounds("wrapped"));
            near(suffix.x - end(prefix), 8.0);
            near(editor.x - end(suffix), 8.0);
            let expected = (432.0 * percentage / 100.0).min(432.0 - editor.x);
            near(editor.width, expected);
        });
    }
}

#[test]
fn mixed_caption_keeps_source_order_and_visible_overflow_when_direction_changes() {
    with_build_context(|ctx| {
        let mut label = LayoutDirectionProvider::<Label>::build(ctx).unwrap();
        let flow = StateCell::new(LayoutDirection::Ltr);
        label.configure(ctx, &flow).unwrap();
        label.root.width(px(58.0)).automation_id("label");
        let theme = Theme::default();
        caption(&mut label.root, ctx, &theme, true);
        label
            .root
            .root
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("name".to_owned())
                    .width(px(45.0))
                    .flex_shrink(0.0)
                    .automation_id("suffix");
                Ok(())
            })
            .unwrap();
        label.root.text.width(px(45.0)).flex_shrink(0.0);

        let ltr = frames::idle(label.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let prefix = ltr.unique_node_by_automation_id("prefix").unwrap();
        let suffix = ltr.unique_node_by_automation_id("suffix").unwrap();
        near(prefix.bounds.x, 0.0);
        near(suffix.bounds.x, 53.0);

        flow.set(LayoutDirection::Rtl);
        let rtl = frames::idle(label.as_mut(), ctx, (200.0, 100.0)).unwrap();
        let mirrored_prefix = rtl.unique_node_by_automation_id("prefix").unwrap();
        let mirrored_suffix = rtl.unique_node_by_automation_id("suffix").unwrap();
        assert_eq!(
            (prefix.id, suffix.id),
            (mirrored_prefix.id, mirrored_suffix.id)
        );
        let row = rtl.unique_node_by_automation_id("label").unwrap().bounds;
        near(end(mirrored_prefix.bounds), end(row));
        near(end(mirrored_suffix.bounds), mirrored_prefix.bounds.x - 8.0);
        assert!(mirrored_suffix.bounds.x < row.x);
    });
}

#[test]
fn deactivating_custom_content_preserves_the_caption_and_mounted_control() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut label = Label::build(ctx).unwrap();
        caption(&mut label, ctx, &theme, true);
        let input_theme = theme.clone();
        label
            .root
            .handle()
            .push_with::<Input, _>(move |input, ctx| {
                input.configure(
                    ctx,
                    &input_theme,
                    &TextFieldState::new("Member"),
                    InputProps::default(),
                    InputEvents::default(),
                )?;
                input.automation_id("wrapped");
                Ok(())
            })
            .unwrap();
        let initial = frames::idle(label.as_mut(), ctx, (600.0, 100.0)).unwrap();
        let id = initial.unique_node_by_automation_id("wrapped").unwrap().id;

        caption(&mut label, ctx, &theme, false);
        let hidden = frames::idle(label.as_mut(), ctx, (600.0, 100.0)).unwrap();
        assert!(
            hidden
                .unique_node_by_automation_id("prefix")
                .unwrap()
                .visible
        );
        assert!(
            !hidden
                .unique_node_by_automation_id("wrapped")
                .is_some_and(|n| n.visible)
        );

        caption(&mut label, ctx, &theme, true);
        let restored = frames::idle(label.as_mut(), ctx, (600.0, 100.0)).unwrap();
        let input = restored.unique_node_by_automation_id("wrapped").unwrap();
        assert!(input.visible);
        assert_eq!(input.id, id);
    });
}

#[component(hierarchy:otp {group {first second}})]
struct OtpSlots {
    #[child]
    otp: InputOTP,
    #[child]
    group: InputOTPGroup,
    #[child]
    first: InputOTPSlot,
    #[child]
    second: InputOTPSlot,
}

#[component(hierarchy:root {row {label {slots}}})]
struct OtpLabel {
    #[child]
    root: Rect,
    #[child]
    row: Rect,
    #[child]
    label: Label,
    #[child]
    slots: OtpSlots,
}

#[test]
fn intrinsic_label_keeps_otp_slots_next_to_the_caption() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = OtpLabel::build(ctx).unwrap();
        scene
            .root
            .flex_direction(flex_column())
            .align_items(align_start());
        scene
            .row
            .flex_direction(flex_row())
            .align_items(align_center());
        caption(scene.label.as_mut(), ctx, &theme, true);
        let slots = &mut scene.slots;
        slots
            .otp
            .configure(
                ctx,
                &theme,
                &InputOTPState::default(),
                InputOTPProps {
                    max_length: 2,
                    ..Default::default()
                },
                InputOTPEvents::default(),
            )
            .unwrap();
        slots.group.configure(ctx, &theme).unwrap();
        let control = slots.otp.context();
        slots.otp.automation_id("otp");
        for (index, slot) in [&mut slots.first, &mut slots.second]
            .into_iter()
            .enumerate()
        {
            slot.configure(
                ctx,
                &theme,
                &control,
                InputOTPSlotProps {
                    index,
                    ..Default::default()
                },
            )
            .unwrap();
        }
        let geometry = [
            scene.label.text.id(),
            slots.otp.id(),
            slots.group.id(),
            slots.first.id(),
        ];
        frames::idle(scene.as_mut(), ctx, (560., 120.)).unwrap();
        let [caption, otp, group, slot] = geometry.map(|id| {
            let node = ctx.tree.node(id).unwrap();
            let x: f32 = node
                .ancestors()
                .map(|ancestor| ancestor.location_in_parent().x)
                .sum();
            (x, node.layout().size.width)
        });
        near(slot.0 - caption.0 - caption.1, 8.0);
        near(slot.0, otp.0);
        near(group.1, otp.1);
        let tail_id = std::rc::Rc::new(std::cell::Cell::new(None));
        let tail = tail_id.clone();
        scene
            .label
            .root
            .handle()
            .push_with::<Text, _>(move |text, _| {
                text.text("required".to_owned());
                tail.set(Some(text.id()));
                Ok(())
            })
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (560., 120.)).unwrap();
        let suffix = ctx.tree.node(tail_id.get().unwrap()).unwrap();
        let editor = ctx.tree.node(geometry[1]).unwrap();
        assert_eq!(editor.parent().unwrap().id(), scene.label.id());
        assert_eq!(suffix.parent().unwrap().id(), scene.label.id());
        near(
            suffix.location_in_parent().x,
            editor.location_in_parent().x + editor.layout().size.width + 8.0,
        );
    });
}

fn label_with_marker(ctx: &mut BuildContext) -> (Box<Label>, Theme) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    ctx.default_font = FONT_FAMILY;
    let theme = Theme::default();
    let label = Label::build(ctx).unwrap();
    label
        .root
        .handle()
        .push_with::<Rect, _>(|mark, _| {
            mark.width(px(16.))
                .height(px(16.))
                .flex_shrink(0.)
                .automation_id("marker");
            Ok(())
        })
        .unwrap();
    (label, theme)
}

#[test]
fn convenience_label_respects_word_wrap_and_preserves_visible_overflow() {
    with_build_context(|ctx| {
        let (mut label, theme) = label_with_marker(ctx);
        label
            .configure(
                ctx,
                &theme,
                LabelProps {
                    text: "Access code",
                    has_custom_content: true,
                    ..Default::default()
                },
            )
            .unwrap();
        label.text.automation_id("caption");
        // A flex text item stops shrinking at its longest word and can overflow the row.
        let mut minimum = None;
        for (width, text_height) in [(124., 14.), (88., 28.), (60., 28.), (34., 28.)] {
            label.width(px(width));
            let snapshot = frames::idle(label.as_mut(), ctx, (180., 90.)).unwrap();
            let caption = snapshot
                .unique_node_by_automation_id("caption")
                .unwrap()
                .bounds;
            let marker = snapshot
                .unique_node_by_automation_id("marker")
                .unwrap()
                .bounds;
            near(caption.height, text_height);
            near(marker.x - end(caption), 8.);
            if width == 88. {
                near(caption.width, 64.);
            } else if width <= 60. {
                assert!(end(marker) > width);
                near(caption.width, *minimum.get_or_insert(caption.width));
            }
        }
    });
}

#[test]
fn css_document_whitespace_only_caption_does_not_create_a_flex_item() {
    with_build_context(|ctx| {
        let (mut label, theme) = label_with_marker(ctx);
        label.width(px(80.));
        for (text, empty) in [
            ("", true),
            (" ", true),
            (" \t\n ", true),
            ("\u{c}", true),
            ("A", false),
            ("\u{a0}", false),
            ("", true),
        ] {
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text,
                        has_custom_content: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            let snapshot = frames::idle(label.as_mut(), ctx, (180., 90.)).unwrap();
            let marker = snapshot
                .unique_node_by_automation_id("marker")
                .unwrap()
                .bounds;
            if empty {
                near(marker.x, 0.);
            } else {
                assert!(marker.x > 8.);
            }
        }
    });
}

#[test]
fn caption_whitespace_does_not_add_width_or_hard_line_breaks() {
    with_build_context(|ctx| {
        let (mut label, theme) = label_with_marker(ctx);
        label.text.automation_id("caption");
        for width in [124., 88.] {
            label.width(px(width));
            let mut baseline: Option<(AutomationBounds, AutomationBounds)> = None;
            for text in [
                "Access code",
                "  Access   code  ",
                "Access\ncode",
                "Access\tcode",
                "Access \r\n code",
            ] {
                label
                    .configure(
                        ctx,
                        &theme,
                        LabelProps {
                            text,
                            has_custom_content: true,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let snapshot = frames::idle(label.as_mut(), ctx, (180., 90.)).unwrap();
                let bounds = |id| snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                let actual = (bounds("caption"), bounds("marker"));
                assert_eq!(
                    &actual,
                    baseline.get_or_insert(actual),
                    "{text:?} at {width}px"
                );
            }
        }
    });
}

#[test]
fn field_label_uses_the_same_caption_whitespace_policy() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let theme = Theme::default();
        let field = FieldContext::default();
        let mut label = FieldLabel::build(ctx).unwrap();
        label.width(px(180.));
        label
            .content
            .handle()
            .push_with::<Rect, _>(|mark, _| {
                mark.width(px(16.))
                    .height(px(16.))
                    .flex_shrink(0.)
                    .automation_id("marker");
                Ok(())
            })
            .unwrap();

        for rows in [["", " \t\n "], ["Access code", " Access \r\n code "]] {
            let mut baseline = None;
            for text in rows {
                label
                    .configure(
                        ctx,
                        &theme,
                        &field,
                        FieldLabelProps {
                            text,
                            has_custom_content: true,
                            ..Default::default()
                        },
                    )
                    .unwrap();
                let snapshot = frames::idle(label.as_mut(), ctx, (220., 90.)).unwrap();
                let mark = snapshot.unique_node_by_automation_id("marker").unwrap();
                let actual = (mark.id, mark.bounds);
                assert_eq!(&actual, baseline.get_or_insert(actual));
            }
        }
    });
}
