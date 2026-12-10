//! Real source text updates must distinguish signed zero, as Intl.NumberFormat does.
#[path = "support/context.rs"]
mod fonts;
#[path = "support/progress.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::semantic_snapshot, var::StateCell},
    progress::ProgressProps,
    theme::Theme,
};
#[test]
fn progress_value_updates_from_positive_to_negative_zero() {
    fonts::with_fonts(|ctx| {
        let value = StateCell::new(Some(0.));
        let mut case = scene::Case::build(ctx).unwrap();
        case.configure(
            ctx,
            &Theme::default(),
            &value,
            ProgressProps::default(),
            "Transfer",
            true,
        )
        .unwrap();
        semantic_snapshot(&mut *case, ctx, (300., 80.)).unwrap();
        assert_eq!(case.value.text.get_buffer().lines[0].text(), "0%");
        value.set(Some(-0.));
        semantic_snapshot(&mut *case, ctx, (300., 80.)).unwrap();
        assert_eq!(case.value.text.get_buffer().lines[0].text(), "-0%");
    });
}

use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
    },
    progress::{Progress, ProgressIndicator, ProgressTrack, ProgressValue, ProgressValueProps},
};

#[test]
fn progress_label_exposes_live_authored_text_to_its_registered_relationship() {
    fonts::with_fonts(|ctx| {
        let mut case = scene::Case::build(ctx).unwrap();
        case.configure(
            ctx,
            &Theme::default(),
            &StateCell::new(Some(40.)),
            ProgressProps::default(),
            "Transfer",
            true,
        )
        .unwrap();
        for content in ["Transfer", "Waiting for disk"] {
            case.label_text.text(content.to_owned());
            let snapshot = frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
            let root = snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::ProgressBar)
                .unwrap();
            let [label_id] = root.labelled_by.as_slice() else {
                panic!("expected one generated label relationship: {root:?}");
            };
            assert!(
                snapshot.nodes.iter().any(|node| {
                    node.parent == Some(*label_id) && node.name.as_deref() == Some(content)
                }),
                "the platform label must see {content:?}"
            );
            assert_eq!(root.value_text.as_deref(), Some("40%"));
        }
    });
}

#[path = "support/frames.rs"]
mod frames;
#[gfx_ui::macros::component(hierarchy:progress {extra})]
struct TwoTracks {
    #[child]
    progress: Progress,
    #[child]
    extra: ProgressTrack,
}
#[test]
fn root_only_appends_the_source_track_and_authored_tracks_never_invent_indicators() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut case = TwoTracks::build(ctx).unwrap();
        case.progress
            .configure(
                ctx,
                &theme,
                &StateCell::new(Some(40.)),
                ProgressProps::default(),
            )
            .unwrap();
        case.extra.configure(ctx, &theme).unwrap();
        frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(
            ctx.tree.children(case.id()).unwrap(),
            vec![case.extra.id(), case.progress.track.id()]
        );
        assert!(ctx.tree.children(case.extra.id()).unwrap().is_empty());
        assert_eq!(
            ctx.tree.children(case.progress.track.id()).unwrap(),
            vec![case.progress.indicator.id()]
        );
        let children = case.progress.root.handle();
        let (child, _) = children
            .push_with::<Rect, _>(|rect, _| {
                rect.height(px(8.));
                Ok(())
            })
            .unwrap();
        frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
        assert!(case.progress.root.contains(child));
        assert_eq!(
            ctx.tree.children(case.id()).unwrap().last(),
            Some(&case.progress.track.id())
        );
        let count = ctx.tree.children(case.id()).unwrap().len();
        frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(ctx.tree.children(case.id()).unwrap().len(), count);
    });
}
#[component(hierarchy:outer {outer_value inner {inner_value}})]
struct Nested {
    #[child]
    outer: Progress,
    #[child]
    outer_value: ProgressValue,
    #[child]
    inner: Progress,
    #[child]
    inner_value: ProgressValue,
}
#[test]
fn independent_native_parts_read_the_nearest_root_and_keep_their_owners_on_updates() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let first = StateCell::new(Some(40.));
        let second = StateCell::new(Some(25.));
        let mut case = Nested::build(ctx).unwrap();
        theme.provide_text_style(ctx, case.id()).unwrap();
        case.outer
            .configure(ctx, &theme, &first, ProgressProps::default())
            .unwrap();
        case.inner
            .configure(ctx, &theme, &second, ProgressProps::default())
            .unwrap();
        case.inner.width(pct(100.));
        case.outer_value
            .configure(ctx, &theme, ProgressValueProps::default())
            .unwrap();
        case.inner_value
            .configure(ctx, &theme, ProgressValueProps::default())
            .unwrap();
        let ids = (
            case.outer_value.id(),
            case.inner_value.id(),
            case.outer.track.id(),
            case.inner.track.id(),
        );
        frames::idle(case.as_mut(), ctx, (300., 240.)).unwrap();
        assert_eq!(case.outer_value.text.get_buffer().lines[0].text(), "40%");
        assert_eq!(case.inner_value.text.get_buffer().lines[0].text(), "25%");
        first.set(Some(100.));
        frames::idle(case.as_mut(), ctx, (300., 240.)).unwrap();
        assert_eq!(
            case.outer_value
                .display()
                .as_state()
                .get_ref()
                .reading
                .status,
            gfx_ui_shadcn::progress::ProgressStatus::Complete
        );
        assert_eq!(case.inner_value.text.get_buffer().lines[0].text(), "25%");
        assert_eq!(
            ids,
            (
                case.outer_value.id(),
                case.inner_value.id(),
                case.outer.track.id(),
                case.inner.track.id()
            )
        );
        second.set(None);
        frames::idle(case.as_mut(), ctx, (300., 240.)).unwrap();
        assert!(!case.inner_value.text.is_visible());
        assert_eq!(case.outer_value.text.get_buffer().lines[0].text(), "100%");
    });
}
#[component(hierarchy:progress {parent {indicator}})]
struct Padded {
    #[child]
    progress: Progress,
    #[child]
    parent: Rect,
    #[child]
    indicator: ProgressIndicator,
}
#[test]
fn determinate_height_inherits_the_actual_parent_declaration_and_authored_width_survives_updates() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let input = StateCell::new(Some(40.));
        let mut case = Padded::build(ctx).unwrap();
        case.progress
            .configure(ctx, &theme, &input, ProgressProps::default())
            .unwrap();
        case.parent.width(px(300.)).height(px(20.)).pad(px(3.));
        case.indicator.configure(ctx, &theme).unwrap();
        frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(case.indicator.get_base().get_size().1, 20.);
        case.indicator.width(px(73.));
        input.set(Some(80.));
        frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(case.indicator.get_base().get_size(), (73., 20.));
        input.set(None);
        frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(case.indicator.get_base().get_size(), (73., 14.));
    });
}
#[test]
fn reentrant_formatting_cannot_restore_an_older_value_and_aria_text_can_be_authored() {
    fonts::with_fonts(|ctx| {
        let source = StateCell::new(Some(1.));
        let newer = source.clone();
        let mut root = Progress::build(ctx).unwrap();
        root.configure(
            ctx,
            &Theme::default(),
            &source,
            ProgressProps {
                formatter: Some(std::rc::Rc::new(move |reading| {
                    if reading.value == Some(1.) {
                        newer.set(Some(2.));
                    }
                    format!("file {}", reading.value.unwrap())
                })),
                aria_formatter: Some(std::rc::Rc::new(|text, _| format!("{text} loaded"))),
                ..Default::default()
            },
        )
        .unwrap();
        let snapshot = frames::idle(root.as_mut(), ctx, (300., 80.)).unwrap();
        let node = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::ProgressBar)
            .unwrap();
        assert_eq!(node.value, Some(AutomationValue::Number(2.)));
        assert_eq!(node.value_text.as_deref(), Some("file 2 loaded"));
        root.configure(
            ctx,
            &Theme::default(),
            &source,
            ProgressProps {
                value_text: Some("Ready"),
                ..Default::default()
            },
        )
        .unwrap();
        source.set(Some(3.));
        let snapshot = frames::idle(root.as_mut(), ctx, (300., 80.)).unwrap();
        assert_eq!(
            snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ProgressBar)
                .unwrap()
                .value_text
                .as_deref(),
            Some("Ready")
        );
    });
}
#[test]
fn native_parts_outside_a_root_report_the_missing_context() {
    fonts::with_fonts(|ctx| {
        let mut track = ProgressTrack::build(ctx).unwrap();
        track.configure(ctx, &Theme::default()).unwrap();
        let error = frames::idle(track.as_mut(), ctx, (300., 80.)).unwrap_err();
        assert!(error.to_string().contains("nested in a Progress root"));
    });
}

#[test]
fn controller_rebinding_preserves_authored_default_part_layout() {
    fonts::with_fonts(|ctx| {
        let theme = Theme::default();
        let mut root = Progress::build(ctx).unwrap();
        root.configure(
            ctx,
            &theme,
            &StateCell::new(Some(40.)),
            ProgressProps::default(),
        )
        .unwrap();
        root.gap(px(20.));
        root.track.height(px(18.));
        root.indicator.width(px(73.));
        root.configure(
            ctx,
            &theme,
            &StateCell::new(Some(80.)),
            ProgressProps::default(),
        )
        .unwrap();
        frames::idle(root.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(root.track.get_base().get_size().1, 18.);
        assert_eq!(root.indicator.get_base().get_size().0, 73.);
        let style: gfx_ui::lib::taffy::Style<String> = root.style().clone().into();
        assert_eq!(
            style.gap.width,
            gfx_ui::lib::taffy::LengthPercentage::length(20.)
        );
    });
}

#[test]
fn generated_progress_value_collapses_source_whitespace_at_the_presentation_boundary() {
    const RAW: [&str; 5] = [
        "Packing 40%",
        " \tPacking \n  40% \t ",
        " \r\n\t ",
        "Packing\u{a0}\u{a0}40%",
        "",
    ];
    const VISIBLE: [&str; 5] = [
        "Packing 40%",
        "Packing 40%",
        "",
        "Packing\u{a0}\u{a0}40%",
        "",
    ];

    for value_formatter in [false, true] {
        fonts::with_fonts(|ctx| {
            let input = StateCell::new(Some(0.));
            let theme = Theme::default();
            let mut case = scene::Case::build(ctx).unwrap();
            case.configure(
                ctx,
                &theme,
                &input,
                ProgressProps {
                    formatter: Some(std::rc::Rc::new(move |reading| {
                        if value_formatter {
                            format!("item {}", reading.value.unwrap())
                        } else {
                            RAW[reading.value.unwrap() as usize].to_owned()
                        }
                    })),
                    value_text: Some("Transfer in progress"),
                    ..Default::default()
                },
                "Transfer",
                true,
            )
            .unwrap();
            if value_formatter {
                case.value
                    .configure(
                        ctx,
                        &theme,
                        ProgressValueProps {
                            formatter: Some(std::rc::Rc::new(|display| {
                                RAW[display.reading.value.unwrap() as usize].to_owned()
                            })),
                            ..Default::default()
                        },
                    )
                    .unwrap();
            }

            let value_id = case.value.id();
            let mut widths = Vec::new();
            for (index, expected) in VISIBLE.into_iter().enumerate() {
                input.set(Some(index as f64));
                let snapshot = frames::idle(case.as_mut(), ctx, (300., 120.)).unwrap();
                assert_eq!(case.value.id(), value_id);
                assert_eq!(case.value.text.is_visible(), !expected.is_empty());
                if !expected.is_empty() {
                    let buffer = case.value.text.get_buffer();
                    assert_eq!(buffer.lines.len(), 1);
                    assert_eq!(buffer.lines[0].text(), expected);
                }
                widths.push(case.value.get_base().get_size().0);
                let display = case.value.display();
                let formatted = if value_formatter {
                    format!("item {index}")
                } else {
                    RAW[index].to_owned()
                };
                assert_eq!(display.get().formatted_value, formatted);
                let root = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.role == SemanticRole::ProgressBar)
                    .unwrap();
                assert_eq!(root.value_text.as_deref(), Some("Transfer in progress"));
            }

            assert_eq!(widths[0], widths[1]);
            assert_eq!(widths[2], widths[4]);
            assert!(widths[3] > widths[0]);
        });
    }
}
