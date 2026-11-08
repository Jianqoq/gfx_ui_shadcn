//! Context, custom content and retained-owner lifetime are independent of the default recipe.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::Widget,
        elements::Text,
        layout::StyleExt,
        macros::component,
        semantics::{AutomationSnapshot, SemanticRole},
        var::{Derived, StateCell},
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    style::Style,
    theme::Theme,
};
use std::{cell::Cell, rc::Rc};

fn labels(snapshot: &AutomationSnapshot) -> Vec<String> {
    let root = snapshot
        .nodes
        .iter()
        .find(|n| n.role == SemanticRole::ProgressBar)
        .unwrap();
    root.labelled_by
        .iter()
        .map(|id| {
            snapshot
                .nodes
                .iter()
                .find(|n| n.id == *id)
                .unwrap()
                .name
                .clone()
                .unwrap()
        })
        .collect()
}

#[test]
fn labels_register_in_child_mount_order_and_retire_the_source_effect() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let source = StateCell::new(Some(40.));
        let mut root = Progress::build(ctx).unwrap();
        root.configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        let children = root.root.handle();
        let mut ids = Vec::new();
        for name in ["first", "second"] {
            let theme = theme.clone();
            let (id, _) = children
                .push_with::<ProgressLabel, _>(move |label, ctx| {
                    label.configure(ctx, &theme)?;
                    label.semantics_handle().set_name(name.to_owned());
                    Ok(())
                })
                .unwrap();
            ids.push(id);
        }
        let snapshot = frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(labels(&snapshot), ["second"]);
        source.set(Some(80.));
        let snapshot = frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(
            labels(&snapshot),
            ["second"],
            "value updates are not label mounts"
        );
        // Pinned Base clears the registered id when any mounted Label effect is cleaned up.
        children.remove(ids[0]).unwrap();
        let snapshot = frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        assert!(labels(&snapshot).is_empty());
        let theme = theme.clone();
        children
            .push_with::<ProgressLabel, _>(move |label, ctx| {
                label.configure(ctx, &theme)?;
                label.semantics_handle().set_name("third".to_owned());
                Ok(())
            })
            .unwrap();
        let snapshot = frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(labels(&snapshot), ["third"]);
    });
}

#[component(hierarchy:progress {value {authored}})]
struct Custom {
    #[child]
    progress: Progress,
    #[child]
    value: ProgressValue,
    #[child]
    authored: Text,
}
#[test]
fn custom_value_content_uses_the_source_indeterminate_argument_without_replacing_its_owner() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let input = StateCell::new(Some(40.));
        let mut case = Custom::build(ctx).unwrap();
        theme.provide_text_style(ctx, case.id()).unwrap();
        case.progress
            .configure(ctx, &theme, &input, ProgressProps::default())
            .unwrap();
        case.value
            .configure(
                ctx,
                &theme,
                ProgressValueProps {
                    custom: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let display = case.value.display();
        case.authored
            .text(Derived::computed_eq([display.dependency()], move || {
                format!("{} loaded", display.as_state().get_ref().value_argument())
            }));
        let owners = (case.value.id(), case.authored.id());
        for (next, expected) in [
            (Some(40.), "40% loaded"),
            (None, "indeterminate loaded"),
            (Some(-0.), "-0% loaded"),
        ] {
            input.set(next);
            frames::idle(case.as_mut(), ctx, (300., 100.)).unwrap();
            assert!(!case.value.text.is_visible());
            assert_eq!(case.authored.get_buffer().lines[0].text(), expected);
            assert_eq!((case.value.id(), case.authored.id()), owners);
        }
        case.value
            .configure(
                ctx,
                &theme,
                ProgressValueProps {
                    formatter: Some(Rc::new(|display| {
                        format!("value: {}", display.value_argument())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        input.set(Some(60.));
        frames::idle(case.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(case.value.text.get_buffer().lines[0].text(), "value: 60%");
        assert_eq!(case.authored.get_buffer().lines[0].text(), "60% loaded");
        assert_eq!((case.value.id(), case.authored.id()), owners);
    });
}

#[test]
fn rejected_foreign_controller_configuration_does_not_retire_the_accepted_bindings() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let source = StateCell::new(Some(40.));
        let mut root = Progress::build(ctx).unwrap();
        root.configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        fonts::with_fonts(|other| {
            assert!(
                root.configure(
                    other,
                    &Theme::default(),
                    &StateCell::new(Some(5.)),
                    ProgressProps::default()
                )
                .is_err()
            );
            assert!(root.track.configure(other, &Theme::default()).is_err());
        });
        source.set(Some(80.));
        theme.style.set(Style::Vega);
        frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(root.reading().get_val().value, Some(80.));
        assert_eq!(root.track.get_base().get_size().1, 6.);
    });
}

#[test]
fn removing_a_retained_root_cancels_inputs_and_theme_observers() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let source = StateCell::new(Some(40.));
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        let mut root = Progress::build(ctx).unwrap();
        root.configure(
            ctx,
            &theme,
            &source,
            ProgressProps {
                formatter: Some(Rc::new(move |value| {
                    count.set(count.get() + 1);
                    value.formatted(&"en-US".into()).unwrap()
                })),
                ..Default::default()
            },
        )
        .unwrap();
        frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        let count = calls.get();
        let redraw = root.get_base().get_redraw_signal();
        ctx.remove(root.id()).unwrap();
        redraw.set(false);
        source.set(Some(80.));
        theme.style.set(Style::Vega);
        assert_eq!(calls.get(), count);
        assert!(
            !redraw.get(),
            "a removed retained widget invalidated its old native window"
        );
        assert_eq!(root.reading().get_val().value, Some(40.));
        assert!(
            root.configure(ctx, &theme, &source, ProgressProps::default())
                .is_err()
        );
    });
}

#[test]
fn whole_window_teardown_cancels_sources_even_when_the_rust_widget_survives() {
    let source = StateCell::new(Some(40.));
    let theme = Theme::default();
    let (root, redraw) = fonts::with_fonts(|ctx| {
        let mut root = Progress::build(ctx).unwrap();
        root.configure(ctx, &theme, &source, ProgressProps::default())
            .unwrap();
        frames::idle(root.as_mut(), ctx, (300., 100.)).unwrap();
        let redraw = root.get_base().get_redraw_signal();
        (root, redraw)
    });
    redraw.set(false);
    source.set(Some(80.));
    theme.style.set(Style::Vega);
    assert!(
        !redraw.get(),
        "retained Progress subscriptions outlived their window"
    );
    assert_eq!(root.reading().get_val().value, Some(40.));
}
