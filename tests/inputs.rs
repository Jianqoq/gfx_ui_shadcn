#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::px,
        semantics::{AutomationValue, SemanticRole},
        testing::semantic_snapshot,
    },
    input::{Input, InputEvents, InputProps, InputState},
    textarea::{Textarea, TextareaEvents, TextareaProps, TextareaState},
    theme::Theme,
};
#[test]
fn input_publishes_named_live_value_invalid_and_dynamic_readonly_availability() {
    with_build_context(|ctx| {
        let state = InputState::new("Initial");
        let mut input = Input::build(ctx).unwrap();
        input
            .configure(
                ctx,
                &Theme::default(),
                &state,
                InputProps {
                    accessible_name: "Email",
                    placeholder: "Type email",
                },
                InputEvents::default(),
            )
            .unwrap();
        for readonly in [false, true, false] {
            state.read_only.set(readonly);
            state.invalid.set(readonly);
            let s = semantic_snapshot(&mut *input, ctx, (240.0, 80.0)).unwrap();
            let node = s
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::TextField)
                .unwrap();
            assert_eq!(node.name.as_deref(), Some("Email"));
            assert_eq!(
                node.value,
                Some(AutomationValue::Text("Initial".to_owned()))
            );
            assert_eq!(node.value_settable, !readonly);
            assert_eq!(node.read_only, Some(readonly));
            assert_eq!(node.multiline, Some(false));
            assert_eq!(node.invalid, Some(readonly));
            assert!(node.focusable);
        }
        state.disabled.set(true);
        let s = semantic_snapshot(&mut *input, ctx, (240.0, 80.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        assert!(node.disabled);
        assert!(!node.focusable);
    });
}
#[test]
fn external_source_changes_are_visible_and_retired_sources_do_not_replace_new_values() {
    with_build_context(|ctx| {
        let first = InputState::new("First");
        let second = InputState::new("Second");
        let mut input = Input::build(ctx).unwrap();
        for state in [&first, &second] {
            input
                .configure(
                    ctx,
                    &Theme::default(),
                    state,
                    InputProps {
                        accessible_name: "Value",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
                .unwrap();
        }
        first.value.set("Retired".to_owned());
        second.value.set("Current".to_owned());
        let s = semantic_snapshot(&mut *input, ctx, (240.0, 80.0)).unwrap();
        assert!(s.nodes.iter().any(|n| n.role == SemanticRole::TextField
            && n.value == Some(AutomationValue::Text("Current".to_owned()))));
        assert_eq!(input.root.text.get_buffer().lines[0].text(), "Current");
    });
}
#[test]
fn empty_textarea_uses_top_padding_instead_of_centering_its_first_line() {
    with_build_context(|ctx| {
        let mut textarea = Textarea::build(ctx).unwrap();
        textarea
            .configure(
                ctx,
                &Theme::default(),
                &TextareaState::new(""),
                TextareaProps {
                    accessible_name: "Message",
                    placeholder: "Your message",
                },
                TextareaEvents::default(),
            )
            .unwrap();
        let snapshot = semantic_snapshot(&mut *textarea, ctx, (240.0, 150.0)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        assert_eq!(node.multiline, Some(true));
        assert_eq!(node.read_only, Some(false));
        assert_eq!(textarea.root.root.get_size().1, 64.0);
        let body = textarea.root.surface.get_base().world_bounds();
        let placeholder = textarea.root.placeholder.get_base().world_bounds();
        assert_eq!(placeholder.y0, body.y0 + 9.0);
    });
}

#[test]
fn textarea_field_sizing_uses_the_placeholder_only_while_empty() {
    for (width, empty_height) in [(640.0, 114.0), (920.0, 98.0)] {
        with_build_context(|ctx| {
            let state = TextareaState::new("");
            let mut textarea = Textarea::build(ctx).unwrap();
            textarea
                .configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    TextareaProps {
                        placeholder: "One\nTwo\nThree\nFour",
                        ..Default::default()
                    },
                    TextareaEvents::default(),
                )
                .unwrap();
            for (value, height) in [("", empty_height), ("Short", 64.0), ("", empty_height)] {
                state.value.set(value.to_owned());
                semantic_snapshot(textarea.as_mut(), ctx, (width, 240.0)).unwrap();
                assert_eq!(
                    textarea.root.root.get_size().1,
                    height,
                    "{width}px: {value:?}"
                );
            }
        });
    }
}

#[test]
fn textarea_viewport_constrains_overflow_without_shrinking_the_measured_text() {
    with_build_context(|ctx| {
        let mut textarea = Textarea::build(ctx).unwrap();
        textarea
            .configure(
                ctx,
                &Theme::default(),
                &TextareaState::new("One\nTwo\nThree\nFour\nFive\nSix"),
                TextareaProps::default(),
                TextareaEvents::default(),
            )
            .unwrap();
        textarea.root.root.height(px(70.0));
        semantic_snapshot(textarea.as_mut(), ctx, (920.0, 240.0)).unwrap();
        assert_eq!(textarea.root.viewport.get_size().1, 52.0);
        assert_eq!(textarea.root.text.get_size().1, 120.0);
    });
}

#[test]
fn textarea_resize_hit_surface_stays_at_its_visible_bottom_right_corner() {
    with_build_context(|ctx| {
        let mut textarea = Textarea::build(ctx).unwrap();
        textarea
            .configure(
                ctx,
                &Theme::default(),
                &TextareaState::new(""),
                TextareaProps {
                    accessible_name: "Message",
                    ..Default::default()
                },
                TextareaEvents::default(),
            )
            .unwrap();
        semantic_snapshot(&mut *textarea, ctx, (240.0, 150.0)).unwrap();
        let root = textarea.root.root.get_base().world_bounds();
        let grip = textarea.root.resize.get_base().world_bounds();
        assert_eq!(grip.width(), 8.0);
        assert_eq!(grip.height(), 8.0);
        assert_eq!(grip.x1, root.x1 - 2.0);
        assert_eq!(grip.y1, root.y1 - 2.0);
    });
}

#[test]
fn foreign_input_replacement_preserves_the_previous_control_and_source() {
    with_build_context(|ctx| {
        let state = InputState::new("Original");
        let mut input = Input::build(ctx).unwrap();
        input
            .configure(
                ctx,
                &Theme::default(),
                &state,
                InputProps {
                    accessible_name: "Original field",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        let id = input.id();
        // Missing aria-label is valid in the source. A foreign window is a genuine ownership
        // failure and must preserve the existing editor, instead of testing an invented constraint.
        with_build_context(|other| {
            assert!(
                input
                    .configure(
                        other,
                        &Theme::default(),
                        &InputState::new("Lost"),
                        InputProps::default(),
                        InputEvents::default(),
                    )
                    .is_err()
            );
        });
        state.value.set("Still live".to_owned());
        let s = semantic_snapshot(&mut *input, ctx, (240.0, 80.0)).unwrap();
        assert_eq!(input.id(), id);
        assert!(
            s.nodes
                .iter()
                .any(|n| n.name.as_deref() == Some("Original field")
                    && n.value == Some(AutomationValue::Text("Still live".to_owned())))
        );
    });
}

#[test]
fn both_source_styles_use_the_medium_breakpoint_instead_of_a_fixed_vega_font() {
    use gfx_ui_shadcn::{style::Style, theme::Mode};
    with_build_context(|ctx| {
        let theme = Theme::new(Mode::Light, Style::Vega);
        let mut input = Input::build(ctx).unwrap();
        input
            .configure(
                ctx,
                &theme,
                &InputState::new("Desktop input"),
                InputProps {
                    accessible_name: "Desktop",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        let mut textarea = Textarea::build(ctx).unwrap();
        textarea
            .configure(
                ctx,
                &theme,
                &TextareaState::new("Desktop textarea"),
                TextareaProps {
                    accessible_name: "Desktop textarea",
                    ..Default::default()
                },
                TextareaEvents::default(),
            )
            .unwrap();
        // Both pinned styles have text-base md:text-sm; style alone cannot force 16px.
        assert_eq!(input.root.text.get_font_size(), 14.0);
        assert_eq!(textarea.root.text.get_font_size(), 14.0);
        theme.style.set(Style::Nova);
        assert_eq!(input.root.text.get_font_size(), 14.0);
        assert_eq!(textarea.root.text.get_font_size(), 14.0);
    });
}

#[test]
fn late_inputs_seed_the_actual_window_breakpoint_with_fractional_boundary_coverage() {
    use gfx_ui_shadcn::gfx_ui::elements::Rect;
    use gfx_ui_shadcn::{style::Style, theme::Mode};
    with_build_context(|ctx| {
        let mut frame = Rect::build(ctx).unwrap();
        for width in [640.0, 767.5, 768.0, 960.0] {
            semantic_snapshot(&mut *frame, ctx, (width, 640.0)).unwrap();
            for style in [Style::Nova, Style::Vega] {
                let theme = Theme::new(Mode::Light, style);
                let mut input = Input::build(ctx).unwrap();
                input
                    .configure(
                        ctx,
                        &theme,
                        &InputState::new("Mounted later"),
                        InputProps {
                            accessible_name: "Late",
                            ..Default::default()
                        },
                        InputEvents::default(),
                    )
                    .unwrap();
                let mut textarea = Textarea::build(ctx).unwrap();
                textarea
                    .configure(
                        ctx,
                        &theme,
                        &TextareaState::new("Mounted later"),
                        TextareaProps {
                            accessible_name: "Late textarea",
                            ..Default::default()
                        },
                        TextareaEvents::default(),
                    )
                    .unwrap();
                let expected = if width < 768.0 { 16.0 } else { 14.0 };
                assert_eq!(
                    input.root.text.get_font_size(),
                    expected,
                    "Input {style:?} at {width}"
                );
                assert_eq!(
                    textarea.root.text.get_font_size(),
                    expected,
                    "Textarea {style:?} at {width}"
                );
            }
        }
    });
}

#[test]
fn inputs_built_before_the_first_viewport_use_its_real_breakpoint_before_layout() {
    use gfx_ui_shadcn::{style::Style, theme::Mode};
    for width in [640.0, 767.5, 768.0, 960.0] {
        for style in [Style::Nova, Style::Vega] {
            with_build_context(|ctx| {
                assert_eq!(ctx.viewport_size(), None);
                let theme = Theme::new(Mode::Light, style);
                let mut input = Input::build(ctx).unwrap();
                let mut textarea = Textarea::build(ctx).unwrap();
                input
                    .configure(
                        ctx,
                        &theme,
                        &InputState::default(),
                        InputProps::default(),
                        InputEvents::default(),
                    )
                    .unwrap();
                textarea
                    .configure(
                        ctx,
                        &theme,
                        &TextareaState::default(),
                        TextareaProps::default(),
                        TextareaEvents::default(),
                    )
                    .unwrap();
                semantic_snapshot(input.as_mut(), ctx, (width, 220.)).unwrap();
                semantic_snapshot(textarea.as_mut(), ctx, (width, 220.)).unwrap();
                let expected = if width < 768.0 { 16.0 } else { 14.0 };
                assert_eq!(
                    input.root.text.get_font_size(),
                    expected,
                    "Input {style:?} at {width}"
                );
                assert_eq!(
                    textarea.root.text.get_font_size(),
                    expected,
                    "Textarea {style:?} at {width}"
                );
            });
        }
    }
}
