use gfx_ui_shadcn::{
    aspect_ratio::AspectRatio,
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text},
        layout::StyleExt,
        prelude::*,
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
    },
    kbd::{Kbd, KbdContext, KbdGroup, KbdProps},
    theme::{Mode, Theme},
};
#[test]
fn aspect_ratio_preserves_responsive_geometry_and_rejects_invalid_replacement() {
    with_build_context(|ctx| {
        let mut aspect = AspectRatio::build(ctx).unwrap();
        let id = aspect.id();
        for (width, ratio, height) in [
            (320.0, 16.0 / 9.0, 180.0),
            (100.0, 1.0, 100.0),
            (150.0, 0.5, 300.0),
        ] {
            aspect.configure(ratio).unwrap();
            aspect.root.width(px(width));
            semantic_snapshot(&mut *aspect, ctx, (600.0, 600.0)).unwrap();
            let bounds = aspect.root.get_base().world_bounds();
            assert!((bounds.width() - f64::from(width)).abs() < 0.01);
            assert!((bounds.height() - height).abs() < 0.01);
            assert_eq!(aspect.id(), id);
        }
        for invalid in [0.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(aspect.configure(invalid).is_err());
            semantic_snapshot(&mut *aspect, ctx, (600.0, 600.0)).unwrap();
            assert_eq!(aspect.root.get_base().world_bounds().height(), 300.0);
        }
    });
}
#[test]
fn aspect_ratio_keeps_arbitrary_dynamic_children_without_clipping_or_remounting() {
    with_build_context(|ctx| {
        let mut aspect = AspectRatio::build(ctx).unwrap();
        aspect.configure(2.0).unwrap();
        aspect.root.width(px(240.0));
        let (child, _) = aspect
            .root
            .handle()
            .push_with::<Rect, _>(|child, _| {
                child
                    .width(pct(100.0))
                    .height(px(24.0))
                    .semantic_role(SemanticRole::Label)
                    .accessible_name("Child");
                Ok(())
            })
            .unwrap();
        for ratio in [2.0, 3.0] {
            aspect.configure(ratio).unwrap();
            let s = semantic_snapshot(&mut *aspect, ctx, (400.0, 300.0)).unwrap();
            assert!(s.nodes.iter().any(|n| n.name.as_deref() == Some("Child")));
            assert!(aspect.root.contains(child));
        }
    });
}
#[test]
fn keyboard_hints_have_static_text_and_correct_sizes_in_both_contexts() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut key = Kbd::build(ctx).unwrap();
        key.configure(
            &theme,
            KbdProps {
                label: "K",
                ..Default::default()
            },
        )
        .unwrap();
        let s = semantic_snapshot(&mut *key, ctx, (200.0, 60.0)).unwrap();
        assert!(s.nodes.iter().all(|n| !n.focusable && !n.clickable));
        assert_eq!(key.root.get_size(), (20.0, 20.0));
        assert_eq!(key.label.get_buffer().lines[0].text(), "K");
        for mode in [Mode::Light, Mode::Dark] {
            theme.set_mode(mode);
            key.configure(
                &theme,
                KbdProps {
                    label: "Shift",
                    context: KbdContext::Tooltip,
                    ..Default::default()
                },
            )
            .unwrap();
            semantic_snapshot(&mut *key, ctx, (200.0, 60.0)).unwrap();
            assert_eq!(key.root.get_size().1, 20.0);
            assert!(key.root.get_size().0 > 20.0);
        }
    });
}
#[test]
fn keyboard_hint_group_preserves_each_child_and_icon_errors_are_atomic() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut group = KbdGroup::build(ctx).unwrap();
        group.configure();
        for label in ["Ctrl", "K"] {
            let theme = theme.clone();
            group
                .root
                .handle()
                .push_with::<Kbd, _>(move |key, _| {
                    key.configure(
                        &theme,
                        KbdProps {
                            label,
                            ..Default::default()
                        },
                    )
                })
                .unwrap();
        }
        semantic_snapshot(&mut *group, ctx, (300.0, 60.0)).unwrap();
        assert_eq!(group.root.len(), 2);
        assert_eq!(group.root.get_base().world_bounds().height(), 20.0);
        let mut key = Kbd::build(ctx).unwrap();
        key.configure(
            &theme,
            KbdProps {
                label: "Keep",
                ..Default::default()
            },
        )
        .unwrap();
        semantic_snapshot(&mut *key, ctx, (300.0, 60.0)).unwrap();
        assert!(
            key.configure(
                &theme,
                KbdProps {
                    label: "Lost",
                    icon: Some("<broken"),
                    ..Default::default()
                }
            )
            .is_err()
        );
        assert_eq!(key.label.get_buffer().lines[0].text(), "Keep");
        // Custom composed content is an explicit slot, not a hidden replacement of the default label.
        key.configure(
            &theme,
            KbdProps {
                content: true,
                ..Default::default()
            },
        )
        .unwrap();
        key.content
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("F12".to_owned());
                Ok(())
            })
            .unwrap();
        semantic_snapshot(&mut *key, ctx, (300.0, 60.0)).unwrap();
        assert_eq!(key.content.len(), 1);
    });
}

#[test]
fn ratio_can_derive_width_from_height_without_a_forced_full_width() {
    with_build_context(|ctx| {
        let mut aspect = AspectRatio::build(ctx).unwrap();
        aspect.configure(2.0).unwrap();
        aspect.root.height(px(120.0));
        semantic_snapshot(&mut *aspect, ctx, (600.0, 600.0)).unwrap();
        let bounds = aspect.root.get_base().world_bounds();
        assert_eq!((bounds.width(), bounds.height()), (240.0, 120.0));
    });
}
#[gfx_ui_shadcn::gfx_ui::macros::component(hierarchy:root {key})]
struct CenteredKey {
    #[child]
    root: Rect,
    #[child]
    key: Kbd,
}
#[test]
fn keyboard_hints_fit_content_without_overriding_the_parents_vertical_alignment() {
    with_build_context(|ctx| {
        let mut row = CenteredKey::build(ctx).unwrap();
        row.root
            .width(px(200.0))
            .height(px(60.0))
            .flex_direction(flex_row())
            .align_items(align_center());
        row.key
            .configure(
                &Theme::default(),
                KbdProps {
                    label: "K",
                    ..Default::default()
                },
            )
            .unwrap();
        semantic_snapshot(&mut *row, ctx, (300.0, 100.0)).unwrap();
        assert_eq!(row.key.root.get_size(), (20.0, 20.0));
        assert_eq!(row.key.root.get_base().world_bounds().y0, 20.0);
    });
}
