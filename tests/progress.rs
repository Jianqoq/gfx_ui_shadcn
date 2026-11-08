#[path = "support/progress.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        semantics::{AutomationValue, SemanticRole},
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    progress::ProgressProps,
    theme::Theme,
};

#[test]
fn progress_rebinding_retires_old_values_and_style_updates_track_size_in_place() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let old = StateCell::new(Some(10.0));
        let new = StateCell::new(Some(40.0));
        let mut case = scene::Case::build(ctx).unwrap();
        for source in [&old, &new] {
            case.configure(
                ctx,
                &theme,
                source,
                ProgressProps {
                    accessible_name: Some("Importing"),
                    ..Default::default()
                },
                "Importing",
                false,
            )
            .unwrap();
        }
        let id = case.id();
        old.set(Some(90.0));
        for (style, height) in [
            (gfx_ui_shadcn::style::Style::Nova, 4.0),
            (gfx_ui_shadcn::style::Style::Vega, 6.0),
        ] {
            theme.style.set(style);
            let snapshot = semantic_snapshot(&mut *case, ctx, (300.0, 80.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ProgressBar)
                .unwrap();
            assert_eq!(node.value, Some(AutomationValue::Number(40.0)));
            assert_eq!(node.value_text.as_deref(), Some("40%"));
            assert_eq!(case.progress.track.root.get_base().get_size().1, height);
            assert_eq!(case.id(), id);
        }
    });
}
