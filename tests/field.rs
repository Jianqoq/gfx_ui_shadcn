#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    data::{Attributes, DataAttributes},
    field::{Field, FieldError, FieldErrorState, FieldProps, FieldState},
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationSnapshot, SemanticRole},
        testing::{semantic_snapshot, settled_semantic_snapshot},
        var::State,
    },
    input::{Input, InputEvents, InputProps, InputState},
    theme::{Mode, Theme},
};

#[component(hierarchy:field {before error after})]
struct ConditionalFeedback {
    #[child]
    field: Field,
    #[child]
    before: Rect,
    #[child]
    error: DataAttributes<FieldError>,
    #[child]
    after: Rect,
}

#[test]
fn field_error_only_participates_in_source_selectors_while_rendered() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = ConditionalFeedback::build(ctx).unwrap();
        scene
            .field
            .configure(&theme, &FieldState::default(), FieldProps::default());
        scene.before.height(px(12.0));
        scene.after.height(px(12.0));
        let validation = FieldErrorState::default();
        scene
            .error
            .root
            .configure(ctx, &theme, &validation)
            .unwrap();
        // The source allows a caller to override the slot on the alert when it exists.
        scene
            .error
            .configure(
                ctx,
                &State::new(Attributes::default().with("slot", "field-content")),
            )
            .unwrap();
        let context = scene.field.context().clone();
        scene.error.automation_id("feedback");
        let id = scene.error.id();
        for message in [None, Some("Required"), None] {
            validation
                .errors
                .set(message.into_iter().map(|s| Some(s.to_owned())).collect());
            let found = settled_semantic_snapshot(&mut *scene, ctx, (320.0, 180.0))
                .unwrap()
                .unique_node_by_automation_id("feedback")
                .is_some_and(|node| node.role == SemanticRole::Alert);
            assert_eq!(found, message.is_some());
            assert_eq!(scene.error.id(), id);
            assert_eq!(context.has_content.get_val(), message.is_some());
            if message.is_none() {
                let before = scene.before.get_base().world_bounds();
                let after = scene.after.get_base().world_bounds();
                assert_eq!(after.y0 - before.y1, 8.0);
            }
        }
    });
}

fn items(snapshot: &AutomationSnapshot) -> Vec<&str> {
    snapshot
        .nodes
        .iter()
        .filter(|n| n.role == SemanticRole::ListItem)
        .filter_map(|n| n.name.as_deref())
        .collect()
}
#[test]
fn error_feedback_deduplicates_in_order_and_changes_shape_without_replacing_its_alert() {
    with_build_context(|ctx| {
        let mut error = FieldError::build(ctx).unwrap();
        let state = FieldErrorState::new(vec![Some("A".into()), Some("A".into())]);
        error.configure(ctx, &Theme::default(), &state).unwrap();
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        let id = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Alert)
            .unwrap()
            .id;
        assert!(
            s.nodes
                .iter()
                .any(|n| n.role == SemanticRole::Label && n.name.as_deref() == Some("A"))
        );
        assert!(items(&s).is_empty());
        state.errors.set(vec![
            Some("B".into()),
            Some("A".into()),
            Some("B".into()),
            None,
        ]);
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert_eq!(
            s.nodes
                .iter()
                .find(|n| n.role == SemanticRole::Alert)
                .unwrap()
                .id,
            id
        );
        assert_eq!(items(&s), ["B", "A"]);
        assert!(s.nodes.iter().any(|n| n.role == SemanticRole::List));
        assert!(s.nodes.iter().all(|n| !n.focusable && !n.invokable));
        state.errors.set(vec![]);
        assert!(
            semantic_snapshot(&mut *error, ctx, (320.0, 200.0))
                .unwrap()
                .nodes
                .is_empty()
        );
    });
}
#[test]
fn explicit_children_override_errors_and_rebinding_retires_old_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut error = FieldError::build(ctx).unwrap();
        let old = FieldErrorState::new(vec![Some("Old".into())]);
        error.configure(ctx, &theme, &old).unwrap();
        let state = FieldErrorState::new(vec![Some("New".into())]);
        state.children.set(Some("Explicit".into()));
        error.configure(ctx, &theme, &state).unwrap();
        old.children.set(Some("Stale".into()));
        old.errors.set(vec![Some("Lost".into()), None]);
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert!(
            s.nodes
                .iter()
                .any(|n| n.name.as_deref() == Some("Explicit"))
        );
        assert!(
            !s.nodes
                .iter()
                .any(|n| matches!(n.name.as_deref(), Some("Stale" | "Lost")))
        );
        state.children.set(Some(String::new()));
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert!(s.nodes.iter().any(|n| n.name.as_deref() == Some("New")));
    });
}
#[test]
fn missing_and_empty_messages_keep_the_official_list_distinction() {
    with_build_context(|ctx| {
        let mut error = FieldError::build(ctx).unwrap();
        let state = FieldErrorState::new(vec![None, Some(String::new())]);
        error.configure(ctx, &Theme::default(), &state).unwrap();
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert!(s.nodes.iter().any(|n| n.role == SemanticRole::Alert));
        assert!(s.nodes.iter().any(|n| n.role == SemanticRole::List));
        assert!(items(&s).is_empty());
        state.errors.set(vec![None, Some("One".into())]);
        assert_eq!(
            items(&semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap()),
            ["One"]
        );
        state.errors.set(vec![Some(String::new())]);
        assert!(
            semantic_snapshot(&mut *error, ctx, (320.0, 200.0))
                .unwrap()
                .nodes
                .is_empty()
        );
    });
}
#[test]
fn custom_content_and_theme_changes_keep_caller_nodes_and_existing_error_items() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut error = FieldError::build(ctx).unwrap();
        let state = FieldErrorState::new(vec![Some("A".into()), Some("B".into())]);
        let (custom, _) = error
            .custom
            .handle()
            .set_with::<Text, _>(|text, _| {
                text.text("Custom".to_owned())
                    .semantic_role(SemanticRole::Label)
                    .accessible_name("Custom");
                Ok(())
            })
            .unwrap();
        error.configure(ctx, &theme, &state).unwrap();
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        let ids: Vec<_> = s
            .nodes
            .iter()
            .filter(|n| n.role == SemanticRole::ListItem)
            .map(|n| n.id)
            .collect();
        theme.set_mode(Mode::Dark);
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert_eq!(
            s.nodes
                .iter()
                .filter(|n| n.role == SemanticRole::ListItem)
                .map(|n| n.id)
                .collect::<Vec<_>>(),
            ids
        );
        state.has_custom_content.set(true);
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert!(items(&s).is_empty());
        assert!(error.custom.child_id() == Some(custom));
        assert!(s.nodes.iter().any(|n| n.name.as_deref() == Some("Custom")));
        state.has_custom_content.set(false);
        let s = semantic_snapshot(&mut *error, ctx, (320.0, 200.0)).unwrap();
        assert!(error.custom.child_id() == Some(custom));
        assert_eq!(items(&s), ["A", "B"]);
    });
}
#[component(hierarchy:root {input error})]
struct Form {
    #[child]
    root: Rect,
    #[child]
    input: Input,
    #[child]
    error: FieldError,
}
#[test]
fn input_error_relationships_follow_feedback_visibility_without_overwriting_validation() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut form = Form::build(ctx).unwrap();
        form.root
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Group);
        let input = InputState::new("");
        input.invalid.set(true);
        form.input
            .configure(
                ctx,
                &theme,
                &input,
                InputProps {
                    accessible_name: "Email",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        let error = FieldErrorState::new(vec![Some("Invalid email".into())]);
        form.error.configure(ctx, &theme, &error).unwrap();
        form.input
            .semantic_error_message(form.error.id())
            .semantic_described_by([form.error.id()]);
        let s = semantic_snapshot(&mut *form, ctx, (320.0, 200.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        let alert = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Alert)
            .unwrap();
        assert_eq!(node.error_message, Some(alert.id));
        assert_eq!(node.described_by, [alert.id]);
        error.errors.set(vec![]);
        let s = semantic_snapshot(&mut *form, ctx, (320.0, 200.0)).unwrap();
        let node = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::TextField)
            .unwrap();
        assert_eq!(node.error_message, None);
        assert!(node.described_by.is_empty());
        assert_eq!(node.invalid, Some(true));
    });
}

#[test]
fn source_flex_one_field_content_replaces_all_previous_shorthand_bindings() {
    use gfx_ui_shadcn::{
        field::FieldContent,
        gfx_ui::{lib::taffy, var::StateCell},
        style::Style,
    };
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let mut content = FieldContent::build(ctx).unwrap();
            let old_shrink = StateCell::new(0.25_f32);
            let old_basis = StateCell::new(taffy::Dimension::length(50.0));
            content.flex_shrink(&old_shrink).flex_basis(&old_basis);
            content.configure(&Theme::new(Mode::Light, style));
            old_shrink.set(0.0);
            old_basis.set(taffy::Dimension::length(100.0));
            semantic_snapshot(content.as_mut(), ctx, (320.0, 200.0)).unwrap();
            let native = ctx.tree.taffy_style(content.id()).unwrap();
            assert_eq!(native.flex_grow, 1.0);
            assert_eq!(native.flex_shrink, 1.0);
            assert_eq!(native.flex_basis, taffy::Dimension::percent(0.0));
        });
    }
}
