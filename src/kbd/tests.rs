use super::*;
use crate::{
    data::{Attributes, DataAttributes, Reading},
    theme::Mode,
};
use gfx_ui::{
    Brush,
    elements::Rect,
    hit_test::result::BoxHitTestResult,
    interaction::PointerEvents,
    testing::{settled_semantic_snapshot, with_build_context},
    text::{TextColorScope, TextWeight},
    var::State,
};
use std::rc::Rc;

#[component(hierarchy:root {host {key {custom button nested {icon}}} group})]
struct Composition {
    #[child]
    root: Rect,
    #[child]
    host: DataAttributes<Rect>,
    #[child]
    key: Kbd,
    #[child]
    custom: Text,
    #[child]
    button: Rect,
    #[child]
    nested: Rect,
    #[child]
    icon: Svg,
    #[child]
    group: KbdGroup,
}
impl Composition {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        self.root
            .width(px(320.))
            .height(px(160.))
            .align_items(align_start());
        self.host
            .root
            .flex_direction(flex_row())
            .align_items(align_start());
        self.host
            .configure(ctx, &State::new(Attributes::default()))
            .unwrap();
        self.key.configure(theme, KbdProps::default()).unwrap();
        self.custom.text("Shift".to_owned());
        self.button
            .width(px(16.))
            .height(px(12.))
            .automation_id("authored-control");
        self.button.on_activated(ctx, |_| Ok(()));
        self.nested.align_items(align_start());
        self.icon.data(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="M4 4h16v16H4z" fill="currentColor"/></svg>"#).unwrap();
        self.group.configure();
    }
}
#[test]
fn source_slots_are_published_on_the_actual_roots_and_caller_overrides_win() {
    with_build_context(|ctx| {
        let mut key = DataAttributes::<Kbd>::build(ctx).unwrap();
        let mut group = KbdGroup::build(ctx).unwrap();
        let root = key.root.root.id();
        let data = Reading::new(ctx, Rc::downgrade(&key.get_base().get_redraw_signal()));
        assert_eq!(key.id(), root);
        assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("kbd"));
        assert_eq!(
            data.value(ctx, group.id(), "slot").as_deref(),
            Some("kbd-group")
        );
        let override_ = State::new(Attributes::default().with("slot", "custom-key"));
        key.configure(ctx, &override_).unwrap();
        key.root
            .configure(
                &Theme::default(),
                KbdProps {
                    label: "K",
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("custom-key"));
        override_.set(Attributes::default().without("slot"));
        assert_eq!(data.value(ctx, root, "slot"), None);
        override_.set(Attributes::default());
        assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("kbd"));
        key.drop_widget(ctx).unwrap();
        group.drop_widget(ctx).unwrap();
        assert_eq!(data.value(ctx, root, "slot"), None);
    });
}

#[test]
fn arbitrary_text_inherits_the_recipe_and_explicit_authored_metrics_win() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut scene = Composition::build(ctx).unwrap();
        scene.configure(ctx, &theme);
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        assert_eq!(scene.custom.get_font_size(), 12.);
        assert_eq!(scene.custom.get_line_height(), 16.);
        assert_eq!(
            scene.custom.get_buffer().lines[0]
                .attrs_list()
                .defaults()
                .weight
                .0,
            TextWeight::MEDIUM.0
        );
        let color = ctx
            .text_color_reader(scene.custom.id(), TextColorScope::SelfAndAncestors)
            .unwrap();
        color.prepare(ctx).unwrap();
        assert_eq!(
            color.source().get_ref().as_ref(),
            Some(&Brush::Solid(theme.tokens.get_val().muted_foreground))
        );
        scene
            .custom
            .font_size(18.)
            .line_height(20.)
            .weight(TextWeight::BOLD);
        theme.set_mode(Mode::Dark);
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        assert_eq!(
            (scene.custom.get_font_size(), scene.custom.get_line_height()),
            (18., 20.)
        );
        assert_eq!(
            scene.custom.get_buffer().lines[0]
                .attrs_list()
                .defaults()
                .weight
                .0,
            TextWeight::BOLD.0
        );
    });
}

#[test]
fn tooltip_context_follows_live_ancestor_attributes_without_a_separate_prop() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = Composition::build(ctx).unwrap();
        scene.configure(ctx, &theme);
        let attrs = State::new(Attributes::default().with("slot", "tooltip-content"));
        scene.host.configure(ctx, &attrs).unwrap();
        let color = ctx
            .text_color_reader(scene.key.label.id(), TextColorScope::SelfAndAncestors)
            .unwrap();
        for mode in [Mode::Light, Mode::Dark] {
            theme.set_mode(mode);
            settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
            color.prepare(ctx).unwrap();
            assert_eq!(
                color.source().get_ref().as_ref(),
                Some(&Brush::Solid(theme.tokens.get_val().background))
            );
        }
        attrs.set(Attributes::default());
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        color.prepare(ctx).unwrap();
        assert_eq!(
            color.source().get_ref().as_ref(),
            Some(&Brush::Solid(theme.tokens.get_val().muted_foreground))
        );
        attrs.set(Attributes::default().with("slot", "tooltip-content"));
        let _portal =
            crate::data::source::Portal::new(ctx, scene.root.as_ref(), scene.key.as_ref()).unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        color.prepare(ctx).unwrap();
        assert_eq!(
            color.source().get_ref().as_ref(),
            Some(&Brush::Solid(theme.tokens.get_val().muted_foreground)),
            "a shortcut portaled outside the Tooltip must keep its ordinary colors"
        );
    });
}

#[test]
fn pointer_inert_hints_preserve_keyboard_semantics_and_allow_explicit_auto_children() {
    with_build_context(|ctx| {
        let mut scene = Composition::build(ctx).unwrap();
        scene.configure(ctx, &Theme::default());
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        let node = snapshot
            .unique_node_by_automation_id("authored-control")
            .unwrap();
        assert!(!node.disabled && node.focusable && node.invokable);
        let b = scene.button.get_base().world_bounds();
        let point = ((b.x0 + b.x1) as f32 / 2., (b.y0 + b.y1) as f32 / 2.);
        let mut hits = BoxHitTestResult::new();
        assert!(
            !scene.key.hit_test(&mut hits, point, None).unwrap(),
            "Kbd must inherit pointer-events:none through authored descendants"
        );
        assert!(hits.is_empty());
        scene.button.set_pointer_events(PointerEvents::Auto);
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        let mut hits = BoxHitTestResult::new();
        assert!(scene.hit_test(&mut hits, point, None).unwrap());
        assert_eq!(hits.entries()[0].target, scene.button.id());
        assert!(
            hits.entries()
                .iter()
                .any(|hit| hit.target == scene.key.id())
        );
    });
}

#[test]
fn nested_svg_defaults_and_authored_sizes_share_the_real_root_without_losing_content() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = Composition::build(ctx).unwrap();
        scene.configure(ctx, &theme);
        let id = scene.key.id();
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        assert_eq!(scene.icon.get_base().get_size(), (12., 12.));
        assert_eq!(ctx.tree.parent(scene.custom.id()).unwrap(), Some(id));
        scene.icon.width(px(24.)).height(px(10.));
        scene.key.root.height(px(28.)).gap(px(8.));
        let child = scene
            .key
            .root
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("F12".to_owned());
                Ok(())
            })
            .unwrap()
            .0;
        scene
            .key
            .configure(
                &theme,
                KbdProps {
                    label: "  Shift   K ",
                    ..Default::default()
                },
            )
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        assert_eq!(scene.key.id(), id);
        assert_eq!(scene.key.get_base().get_size().1, 28.);
        assert_eq!(scene.icon.get_base().get_size(), (24., 10.));
        assert_eq!(scene.key.label.get_buffer().lines[0].text(), "Shift K");
        assert!(scene.key.root.contains(child));
        assert!(
            scene
                .key
                .configure(
                    &theme,
                    KbdProps {
                        label: "Lost",
                        icon: Some("<broken")
                    }
                )
                .is_err()
        );
        theme.set_mode(Mode::Dark);
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        assert_eq!(scene.key.label.get_buffer().lines[0].text(), "Shift K");
        assert!(scene.key.root.contains(child));
        assert_eq!(scene.icon.get_base().get_size(), (24., 10.));
    });
}

#[test]
fn replacing_the_theme_retires_old_paint_sources_and_preserves_the_authored_root() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let replacement = Theme::new(Mode::Dark, crate::style::Style::Vega);
        let mut scene = Composition::build(ctx).unwrap();
        scene.configure(ctx, &theme);
        let color = ctx
            .text_color_reader(scene.custom.id(), TextColorScope::SelfAndAncestors)
            .unwrap();
        scene
            .key
            .configure(&replacement, KbdProps::default())
            .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        color.prepare(ctx).unwrap();
        let expected = replacement.tokens.get_val().muted_foreground;
        assert_eq!(
            color.source().get_ref().as_ref(),
            Some(&Brush::Solid(expected))
        );
        let mut t = theme.tokens.get_val();
        t.muted_foreground = Color::rgb(255, 0, 0);
        theme.tokens.set(t);
        settled_semantic_snapshot(scene.as_mut(), ctx, (320., 160.)).unwrap();
        color.prepare(ctx).unwrap();
        assert_eq!(
            color.source().get_ref().as_ref(),
            Some(&Brush::Solid(expected))
        );
        scene.key.drop_widget(ctx).unwrap();
        replacement.set_mode(Mode::Light);
        assert!(scene.key.configure(&theme, KbdProps::default()).is_err());
    });
}

#[component(hierarchy:root {group {first second}})]
struct DirectedGroup {
    #[child]
    root: crate::layout_direction::LayoutDirectionProvider<Rect>,
    #[child]
    group: KbdGroup,
    #[child]
    first: Text,
    #[child]
    second: Text,
}
#[test]
fn groups_inherit_layout_direction_and_preserve_authored_font_overrides() {
    with_build_context(|ctx| {
        let mut group = DirectedGroup::build(ctx).unwrap();
        group
            .root
            .configure(ctx, crate::layout_direction::LayoutDirection::Rtl)
            .unwrap();
        group.first.text("A".to_owned());
        group.second.text("B".to_owned());
        settled_semantic_snapshot(group.as_mut(), ctx, (160., 40.)).unwrap();
        assert!(
            group.first.get_base().world_bounds().x0 > group.second.get_base().world_bounds().x0
        );
        group.second.family(crate::theme::FONT_FAMILY);
        settled_semantic_snapshot(group.as_mut(), ctx, (160., 40.)).unwrap();
        assert_eq!(
            group.second.get_buffer().lines[0]
                .attrs_list()
                .defaults()
                .family,
            gfx_ui::lib::cosmic_text::Family::Name("Inter")
        );
    });
}
