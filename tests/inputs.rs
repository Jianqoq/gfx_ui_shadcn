use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationValue, SemanticRole},
        testing::{semantic_snapshot, with_build_context},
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
fn invalid_input_replacement_preserves_the_previous_control_and_source() {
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
        assert!(
            input
                .configure(
                    ctx,
                    &Theme::default(),
                    &InputState::new("Lost"),
                    InputProps::default(),
                    InputEvents::default()
                )
                .is_err()
        );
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
