#[path = "../examples/support/empty_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    empty::{
        Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaProps,
        EmptyMediaVariant, EmptyTitle,
    },
    gfx_ui::{
        self,
        build::Widget,
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::with_build_context,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[test]
fn independent_empty_parts_match_official_layout_with_matched_optical_sizing() {
    let browser: serde_json::Value = serde_json::from_str(include_str!(
        "../docs/screenshots/browser-empty-layout.json"
    ))
    .unwrap();
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut root = DynChildren::build(ctx).unwrap();
            fixture::populate(&mut root, style).unwrap();
            let snapshot = frames::idle(&mut *root, ctx, (1040.0, 1000.0)).unwrap();
            let name = if style == Style::Nova { "nova" } else { "vega" };
            let reference = browser
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["style"] == name)
                .unwrap();
            assert_eq!(reference["fontOpticalSizing"], "none");
            for row in reference["rows"].as_array().unwrap() {
                let id = row["id"].as_str().unwrap();
                let actual = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                for (key, value) in [
                    ("x", actual.x),
                    ("y", actual.y),
                    ("width", actual.width),
                    ("height", actual.height),
                ] {
                    let target = row["box"][key].as_f64().unwrap();
                    assert!(
                        (f64::from(value) - target).abs() < 0.03,
                        "{name}/{id}/{key}: native {value}, browser {target}"
                    );
                }
            }
            assert_eq!(
                snapshot
                    .unique_node_by_automation_id("light-icon-title")
                    .unwrap()
                    .heading_level,
                None
            );
            assert!(
                snapshot
                    .unique_node_by_automation_id("light-icon-create")
                    .unwrap()
                    .invokable
            );
        });
    }
}

#[test]
fn empty_parts_never_invent_media_headings_or_children() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        macro_rules! independent {($($ty:ty),* $(,)?)=>{$({
            let mut part=<$ty>::build(ctx).unwrap();part.configure(ctx,&theme).unwrap();
            assert_eq!(ctx.tree.node(part.id()).unwrap().child_ids().count(),0);
        })*};}
        independent!(
            Empty,
            EmptyHeader,
            EmptyTitle,
            EmptyDescription,
            EmptyContent
        );
        let mut media = EmptyMedia::build(ctx).unwrap();
        media
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant: EmptyMediaVariant::Icon,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(ctx.tree.node(media.id()).unwrap().child_ids().count(), 0);
    });
}

#[component(hierarchy:media {image})]
struct MediaWithContent {
    #[child]
    media: EmptyMedia,
    #[child]
    image: Rect,
}
#[test]
fn media_variant_updates_release_fixed_sizing_and_keep_caller_content() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let variant = StateCell::new(EmptyMediaVariant::Icon);
        let mut tree = MediaWithContent::build(ctx).unwrap();
        tree.image.width(px(64.0)).height(px(12.0));
        tree.media.root.clip_children(true);
        tree.media
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        let id = tree.image.id();
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.get_base().get_size(), (32.0, 32.0));
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        tree.hit_test(&mut hits, (1.0, 1.0), None).unwrap();
        assert!(hits.entries().iter().all(|e| e.target != id));
        theme.style.set(Style::Vega);
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.get_base().get_size(), (40.0, 40.0));
        variant.set(EmptyMediaVariant::Default);
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.get_base().get_size(), (64.0, 12.0));
        let mut hits = gfx_ui::hit_test::result::BoxHitTestResult::default();
        tree.hit_test(&mut hits, (1.0, 1.0), None).unwrap();
        assert!(
            hits.entries().iter().any(|e| e.target == id),
            "default media retained icon rounding"
        );
        assert_eq!(tree.image.id(), id);
        // Rebinding retires the old source; it cannot restore a stale fixed icon size.
        tree.media
            .configure(ctx, &theme, EmptyMediaProps::default())
            .unwrap();
        variant.set(EmptyMediaVariant::Icon);
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.get_base().get_size(), (64.0, 12.0));
    });
}

#[component(hierarchy:title {text})]
struct TitleWithContent {
    #[child]
    title: EmptyTitle,
    #[child]
    text: Text,
}
#[test]
fn title_typography_tracks_style_without_overwriting_explicit_child_metrics() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut tree = TitleWithContent::build(ctx).unwrap();
        tree.text.text("Caller title".to_owned());
        tree.title.configure(ctx, &theme).unwrap();
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.text.get_base().get_size().1, 20.0);
        theme.style.set(Style::Vega);
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.text.get_base().get_size().1, 28.0);
        tree.text.font_size(11.0).line_height(15.0);
        theme.style.set(Style::Nova);
        frames::idle(&mut *tree, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(tree.text.get_base().get_size().1, 15.0);
    });
}

#[test]
fn foreign_or_retired_reconfiguration_does_not_replace_live_bindings() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let foreign = Theme::new(Mode::Dark, Style::Vega);
        let mut media = EmptyMedia::build(ctx).unwrap();
        media
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant: EmptyMediaVariant::Icon,
                    ..Default::default()
                },
            )
            .unwrap();
        with_build_context(|other| {
            assert!(
                media
                    .configure(other, &foreign, EmptyMediaProps::default())
                    .is_err()
            )
        });
        theme.style.set(Style::Vega);
        frames::idle(&mut *media, ctx, (300.0, 200.0)).unwrap();
        assert_eq!(media.get_base().get_size(), (40.0, 40.0));
        let redraw = media.get_base().get_redraw_signal();
        ctx.remove(media.id()).unwrap();
        redraw.set(false);
        theme.style.set(Style::Nova);
        assert!(
            !redraw.get(),
            "retired defaults still invalidated their old window"
        );
        assert!(
            media
                .configure(ctx, &theme, EmptyMediaProps::default())
                .is_err()
        );
    });
}

#[test]
fn whole_window_teardown_retires_media_defaults_even_when_the_widget_is_retained() {
    let theme = Theme::default();
    let variant = StateCell::new(EmptyMediaVariant::Icon);
    let (media, redraw) = with_build_context(|ctx| {
        let mut media = EmptyMedia::build(ctx).unwrap();
        media
            .configure(
                ctx,
                &theme,
                EmptyMediaProps {
                    variant_source: Some(&variant),
                    ..Default::default()
                },
            )
            .unwrap();
        frames::idle(&mut *media, ctx, (300.0, 200.0)).unwrap();
        let redraw = media.get_base().get_redraw_signal();
        (media, redraw)
    });
    redraw.set(false);
    variant.set(EmptyMediaVariant::Default);
    theme.style.set(Style::Vega);
    assert!(
        !redraw.get(),
        "retained part published after window destruction"
    );
    assert_eq!(media.get_base().get_size(), (32.0, 32.0));
}
