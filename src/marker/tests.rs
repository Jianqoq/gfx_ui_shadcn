use super::*;
use crate::{
    data::{Attributes, DataAttributes, Reading},
    theme::Theme,
};
use gfx_ui::build::Widget;
use gfx_ui::{
    elements::Rect,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};
#[component(hierarchy:root {marker {icon content}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    marker: Marker,
    #[child]
    icon: MarkerIcon,
    #[child]
    content: MarkerContent,
}
const SVG: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor"><path d="M12 3v18M3 12h18"/></svg>"#;
fn configure(
    scene: &mut Scene,
    ctx: &mut BuildContext,
    theme: &Theme,
    variant: &StateCell<MarkerVariant>,
) {
    scene
        .root
        .width(px(120.))
        .height(px(100.))
        .flex_direction(flex_column());
    scene
        .marker
        .configure(
            ctx,
            theme,
            MarkerProps {
                variant_source: Some(variant),
                ..Default::default()
            },
        )
        .unwrap();
    scene.icon.configure(ctx, Some(SVG)).unwrap();
    scene
        .icon
        .glyph
        .semantic_role(SemanticRole::Image)
        .accessible_name("Hidden icon");
    scene.content.configure(ctx).unwrap();
    scene
        .content
        .root
        .handle()
        .push_with::<Rect, _>(|r, _| {
            r.width(px(20.)).height(px(20.));
            Ok(())
        })
        .unwrap();
}
#[test]
fn marker_variants_use_real_generated_flex_lines_and_preserve_part_identity() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let variant = StateCell::new(MarkerVariant::Default);
        configure(&mut scene, ctx, &theme, &variant);
        let ids = (scene.marker.id(), scene.icon.id(), scene.content.id());
        let reading = Reading::new(
            ctx,
            std::rc::Rc::downgrade(&scene.root.get_base().get_redraw_signal()),
        );
        for (value, height, content_x) in [
            (MarkerVariant::Default, 20., 24.),
            (MarkerVariant::Separator, 20., 62.),
            (MarkerVariant::Border, 29., 24.),
            (MarkerVariant::Default, 20., 24.),
        ] {
            variant.set(value);
            let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (120., 100.)).unwrap();
            assert_eq!(scene.marker.get_base().get_size(), (120., height));
            assert_eq!(scene.content.get_base().get_global_pos().0, content_x);
            assert_eq!(
                ids,
                (scene.marker.id(), scene.icon.id(), scene.content.id())
            );
            assert!(reading.matches(ctx, scene.marker.id(), "slot", "marker"));
            assert!(reading.matches(ctx, scene.marker.id(), "variant", value.as_str()));
            assert!(reading.matches(ctx, scene.content.id(), "slot", "marker-content"));
            assert!(
                snapshot
                    .nodes
                    .iter()
                    .all(|n| n.name.as_deref() != Some("Hidden icon"))
            );
            if value == MarkerVariant::Separator {
                assert_eq!(scene.marker.before.get_base().get_size(), (26., 1.));
                assert_eq!(scene.marker.after.get_base().get_size(), (26., 1.));
                assert_eq!(scene.marker.before.get_base().get_global_pos(), (0., 9.5));
            }
        }
    });
}
#[test]
fn marker_content_group_selectors_match_outer_groups_and_native_data_overrides() {
    #[component(hierarchy:root {outer {inner {content}}})]
    struct Nested {
        #[child]
        root: Rect,
        #[child]
        outer: DataAttributes<Marker>,
        #[child]
        inner: Marker,
        #[child]
        content: MarkerContent,
    }
    with_build_context(|ctx| {
        let mut scene = Nested::build(ctx).unwrap();
        let theme = Theme::default();
        scene.root.width(px(120.)).height(px(100.));
        scene
            .outer
            .root
            .configure(
                ctx,
                &theme,
                MarkerProps {
                    variant: MarkerVariant::Separator,
                    ..Default::default()
                },
            )
            .unwrap();
        scene
            .inner
            .configure(ctx, &theme, MarkerProps::default())
            .unwrap();
        scene.content.configure(ctx).unwrap();
        scene.content.width(px(300.)).height(px(20.));
        settled_semantic_snapshot(scene.as_mut(), ctx, (120., 100.)).unwrap();
        assert_eq!(
            scene.content.get_base().get_size().0,
            300.,
            "an inner default group must not reset the outer separator selector"
        );
        let override_data = State::new(Attributes::default().with("variant", "default"));
        scene.outer.configure(ctx, &override_data).unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (120., 100.)).unwrap();
        assert_eq!(
            scene.content.get_base().get_size().0,
            120.,
            "the source selector reads the actual data attribute, not only the root's class variant"
        );
    });
}
#[test]
fn marker_bindings_reconfigure_retire_and_reject_foreign_owners_without_mutating_callers() {
    with_build_context(|ctx| {
        let mut marker = Marker::build(ctx).unwrap();
        let theme = Theme::default();
        marker
            .root
            .handle()
            .push_with::<Rect, _>(|r, _| {
                r.width(px(20.)).height(px(20.));
                Ok(())
            })
            .unwrap();
        let old = StateCell::new(MarkerVariant::Default);
        let current = StateCell::new(MarkerVariant::Border);
        marker
            .configure(
                ctx,
                &theme,
                MarkerProps {
                    variant_source: Some(&old),
                    ..Default::default()
                },
            )
            .unwrap();
        marker
            .configure(
                ctx,
                &theme,
                MarkerProps {
                    variant_source: Some(&current),
                    ..Default::default()
                },
            )
            .unwrap();
        old.set(MarkerVariant::Separator);
        settled_semantic_snapshot(marker.as_mut(), ctx, (120., 100.)).unwrap();
        assert_eq!(marker.get_base().get_size().1, 29.);
        with_build_context(|foreign| {
            assert!(
                marker
                    .configure(foreign, &theme, MarkerProps::default())
                    .is_err()
            );
        });
        current.set(MarkerVariant::Default);
        settled_semantic_snapshot(marker.as_mut(), ctx, (120., 100.)).unwrap();
        assert_eq!(marker.get_base().get_size().1, 20.);
        let redraw = marker.get_base().get_redraw_signal();
        ctx.remove(marker.id()).unwrap();
        redraw.set(false);
        current.set(MarkerVariant::Separator);
        assert!(!redraw.get());
    });
}
#[test]
fn marker_icon_hides_custom_semantic_content_and_rejects_invalid_svg_atomically() {
    with_build_context(|ctx| {
        let mut icon = MarkerIcon::build(ctx).unwrap();
        icon.configure(ctx, Some(SVG)).unwrap();
        icon.root
            .handle()
            .push_with::<Rect, _>(|r, _| {
                r.width(px(8.))
                    .height(px(8.))
                    .semantic_role(SemanticRole::Image)
                    .accessible_name("Custom hidden image");
                Ok(())
            })
            .unwrap();
        assert!(icon.configure(ctx, Some("<svg")).is_err());
        assert!(icon.glyph.is_visible());
        let snapshot = settled_semantic_snapshot(icon.as_mut(), ctx, (120., 100.)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .all(|n| n.name.as_deref() != Some("Custom hidden image"))
        );
        assert_eq!(icon.get_base().get_size(), (16., 16.));
    });
}

#[test]
fn retained_marker_content_link_context_survives_reconfiguration_until_owner_retirement() {
    #[component(hierarchy:root {link})]
    struct Retained {
        #[child]
        root: MarkerContent,
        #[child]
        link: crate::prose::TextLink,
    }
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let mut scene = Retained::build(ctx).unwrap();
        let theme = Theme::default();
        scene.root.configure(ctx).unwrap();
        let context = scene.root.prose().unwrap();
        scene
            .link
            .configure(
                ctx,
                &theme,
                Some(&context),
                crate::prose::TextLinkProps {
                    label: "Retained details",
                    href: Some("#details"),
                    ..Default::default()
                },
                crate::prose::TextLinkEvents::new(|_, _| Ok(())),
            )
            .unwrap();
        scene.link.automation_id("retained-link");
        settled_semantic_snapshot(scene.as_mut(), ctx, (300., 100.)).unwrap();
        let identity = scene.link.id();
        scene.root.configure(ctx).unwrap();
        assert!(
            context.is_alive(),
            "reconfiguring the same Content must not retire its children's shared link recipe"
        );
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (300., 100.)).unwrap();
        assert_eq!(scene.link.id(), identity);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("retained-link")
                .unwrap()
                .url
                .as_deref(),
            Some("#details")
        );
        ctx.remove(scene.id()).unwrap();
        assert!(
            !context.is_alive(),
            "retained links must not keep a removed Content provider alive"
        );
    });
}

#[test]
fn marker_uses_svg_fallback_through_wrappers_without_replacing_authored_sizes() {
    #[component(hierarchy:root { marker { wrapper { automatic authored } } icon { standalone } })]
    struct Icons {
        #[child]
        root: Rect,
        #[child]
        marker: Marker,
        #[child]
        wrapper: Rect,
        #[child]
        automatic: Svg,
        #[child]
        authored: Svg,
        #[child]
        icon: MarkerIcon,
        #[child]
        standalone: Svg,
    }

    with_build_context(|ctx| {
        let mut scene = Icons::build(ctx).unwrap();
        scene
            .marker
            .configure(ctx, &Theme::default(), MarkerProps::default())
            .unwrap();
        scene.icon.configure(ctx, None).unwrap();
        let document = SvgDocument::parse(SVG, Color::BLACK).unwrap();
        scene.automatic.document(document.clone());
        scene
            .authored
            .document(document.clone())
            .width(px(22.))
            .height(px(10.));
        scene.standalone.document(document);
        settled_semantic_snapshot(scene.as_mut(), ctx, (400., 96.)).unwrap();

        assert_eq!(scene.automatic.get_base().get_size(), (16., 16.));
        assert_eq!(scene.authored.get_base().get_size(), (22., 10.));
        assert_eq!(scene.standalone.get_base().get_size(), (16., 16.));
    });
}

#[test]
fn marker_tracks_inherited_inline_direction_without_remounting_its_authored_root() {
    use crate::layout_direction::{LayoutDirection, LayoutDirectionProvider};

    #[component(hierarchy:root { marker { icon content } reset { fixed { fixed_icon fixed_content } } })]
    struct Directional {
        #[child]
        root: LayoutDirectionProvider<Rect>,
        #[child]
        marker: MarkerRender<Rect>,
        #[child]
        icon: MarkerIcon,
        #[child]
        content: MarkerContent,
        #[child]
        reset: LayoutDirectionProvider<Rect>,
        #[child]
        fixed: Marker,
        #[child]
        fixed_icon: MarkerIcon,
        #[child]
        fixed_content: MarkerContent,
    }

    with_build_context(|ctx| {
        let mut scene = Directional::build(ctx).unwrap();
        let direction = StateCell::new(LayoutDirection::Ltr);
        scene.root.configure(ctx, &direction).unwrap();
        scene
            .root
            .width(px(120.))
            .height(px(100.))
            .flex_direction(flex_column());
        scene
            .marker
            .configure(
                ctx,
                &Theme::default(),
                MarkerProps {
                    variant: MarkerVariant::Separator,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.icon.configure(ctx, None).unwrap();
        scene.content.configure(ctx).unwrap();
        scene.content.width(px(20.)).height(px(20.));

        scene.reset.configure(ctx, LayoutDirection::Ltr).unwrap();
        scene
            .fixed
            .configure(ctx, &Theme::default(), MarkerProps::default())
            .unwrap();
        scene.fixed_icon.configure(ctx, None).unwrap();
        scene.fixed_content.configure(ctx).unwrap();
        scene.fixed_content.width(px(20.)).height(px(20.));

        let marker_id = scene.marker.root.id();
        for rtl in [false, true, false] {
            direction.set(if rtl {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            });
            settled_semantic_snapshot(scene.as_mut(), ctx, (120., 100.)).unwrap();
            let content_x = scene.content.get_base().get_global_pos().0;
            let icon_x = scene.icon.get_base().get_global_pos().0;
            let before_x = scene.marker.before.get_base().get_global_pos().0;
            let after_x = scene.marker.after.get_base().get_global_pos().0;
            assert_eq!(
                icon_x > content_x,
                rtl,
                "RTL should move the icon to inline start"
            );
            assert_eq!(
                before_x > after_x,
                rtl,
                "generated lines follow inline order"
            );
            assert_eq!(scene.marker.root.id(), marker_id);
            assert!(
                scene.fixed_icon.get_base().get_global_pos().0
                    < scene.fixed_content.get_base().get_global_pos().0,
                "an explicit nested LTR scope should keep its inline flow",
            );
        }
    });
}

#[test]
fn marker_root_link_style_follows_source_tag_not_semantic_role() {
    use crate::data::SourceElement;

    with_build_context(|ctx| {
        let mut marker = DataAttributes::<MarkerRender<Rect>>::build(ctx).unwrap();
        marker
            .root
            .configure(ctx, &Theme::default(), MarkerProps::default())
            .unwrap();
        marker
            .root
            .root
            .semantic_role(SemanticRole::Link)
            .accessible_name("Authored role");
        let owner = marker.root.root.id();
        let ink = Color::rgb(171, 59, 81);
        ctx.provide_text_style(
            owner,
            gfx_ui::text::TextStyle {
                color: Some(gfx_ui::Brush::Solid(ink)),
                ..Default::default()
            },
        )
        .unwrap();

        for (tag, decorated) in [
            (Some(SourceElement::Other), false),
            (Some(SourceElement::Link), true),
            (None, false),
        ] {
            marker.set_source_element(ctx, tag).unwrap();
            settled_semantic_snapshot(marker.as_mut(), ctx, (128., 48.)).unwrap();
            assert_eq!(marker.root.anchor.paint().is_some(), decorated);
            if let Some(paint) = marker.root.anchor.paint() {
                assert_eq!(paint.underline.offset(), 3.0);
                assert_eq!(paint.color, ink);
            }
            assert_eq!(marker.root.root.id(), owner);
        }
    });
}

#[test]
fn marker_link_keeps_its_recipe_when_the_authored_host_rebinds() {
    use crate::prose::{TextLinkEvents, TextLinkProps};

    with_build_context(|ctx| {
        let mut marker = MarkerRender::<TextLink>::build(ctx).unwrap();
        let theme = Theme::default();
        marker
            .configure(ctx, &theme, MarkerProps::default())
            .unwrap();
        marker.root.root.automation_id("rebound-marker");

        for (label, href) in [("Link one", Some("#one")), ("Placeholder", None)] {
            marker
                .root
                .configure(
                    ctx,
                    &theme,
                    None,
                    TextLinkProps {
                        label,
                        href,
                        accessible_name: None,
                    },
                    if href.is_some() {
                        TextLinkEvents::new(|_, _| Ok(()))
                    } else {
                        TextLinkEvents::default()
                    },
                )
                .unwrap();
            let tree = settled_semantic_snapshot(marker.as_mut(), ctx, (128., 48.)).unwrap();
            let node = tree.unique_node_by_automation_id("rebound-marker").unwrap();
            assert_eq!(node.focusable, href.is_some());
            assert_eq!(node.invokable, href.is_some());
            assert_eq!(
                marker.anchor.paint().unwrap().color,
                theme.tokens.get_val().muted_foreground
            );
        }
    });
}

#[test]
fn marker_separator_selector_stops_at_a_physical_portal_boundary() {
    #[component(hierarchy:root { marker { content portal_owner { portal_surface { detached } } } })]
    struct PortalCase {
        #[child]
        root: Rect,
        #[child]
        marker: Marker,
        #[child]
        content: MarkerContent,
        #[child]
        portal_owner: Rect,
        #[child]
        portal_surface: Rect,
        #[child]
        detached: MarkerContent,
    }

    with_build_context(|ctx| {
        let mut scene = PortalCase::build(ctx).unwrap();
        scene
            .marker
            .configure(
                ctx,
                &Theme::default(),
                MarkerProps {
                    variant: MarkerVariant::Separator,
                    ..Default::default()
                },
            )
            .unwrap();
        scene.content.configure(ctx).unwrap();
        scene.detached.configure(ctx).unwrap();
        let _portal = crate::data::source::Portal::new(
            ctx,
            scene.portal_owner.as_ref(),
            scene.portal_surface.as_ref(),
        )
        .unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (160., 120.)).unwrap();
        assert!(
            scene
                .content
                .part
                .as_ref()
                .unwrap()
                .facts()
                .get_val()
                .separator
        );
        assert!(
            !scene
                .detached
                .part
                .as_ref()
                .unwrap()
                .facts()
                .get_val()
                .separator
        );
    });
}
