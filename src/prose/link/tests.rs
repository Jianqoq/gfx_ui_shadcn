mod accordion;
mod empty_description;
mod field_description;
mod marker_content;
use super::*;
use crate::prose::ProseScope;
use gfx_ui::text::TextStyle;
use gfx_ui::{
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::cell::Cell;
#[component(hierarchy:root {link})]
struct Surface {
    #[child]
    root: Rect,
    #[child]
    link: TextLink,
}
fn props(href: Option<&str>) -> TextLinkProps<'_> {
    TextLinkProps {
        label: "Read documentation",
        href,
        ..Default::default()
    }
}
fn events() -> TextLinkEvents {
    TextLinkEvents::new(|_, _| Ok(()))
}
fn frame(surface: &mut Surface, ctx: &mut BuildContext) -> gfx_ui::semantics::AutomationSnapshot {
    settled_semantic_snapshot(surface, ctx, (400.0, 200.0)).unwrap()
}
#[test]
fn a_text_link_inherits_metrics_and_resolves_only_real_prose_ancestry() {
    with_build_context(|ctx| {
        let mut surface = Surface::build(ctx).unwrap();
        let theme = Theme::default();
        theme.provide_text_style(ctx, surface.id()).unwrap();
        ctx.provide_text_style(
            surface.id(),
            TextStyle {
                font_size: Some(22.0),
                line_height: Some(30.0.into()),
                ..Default::default()
            },
        )
        .unwrap();
        let unrelated = Rect::build(ctx).unwrap();
        let scope = ProseScope::new(ctx, unrelated.id(), 16.0).unwrap();
        surface
            .link
            .configure(
                ctx,
                &theme,
                Some(&scope.context()),
                props(Some("#docs")),
                events(),
            )
            .unwrap();
        surface.link.root.automation_id("link");
        let snapshot = frame(&mut surface, ctx);
        let link = snapshot.unique_node_by_automation_id("link").unwrap();
        assert_eq!(link.role, SemanticRole::Link);
        assert_eq!(link.url.as_deref(), Some("#docs"));
        assert!(link.focusable && link.invokable && !link.disabled);
        assert!(!surface.link.recipe.get_val().is_some());
        assert_eq!(surface.link.label.get_font_size(), 22.0);
        assert_eq!(surface.link.label.get_line_height(), 30.0);
        let scope = ProseScope::new(ctx, surface.id(), 16.0).unwrap();
        surface
            .link
            .configure(
                ctx,
                &theme,
                Some(&scope.context()),
                props(Some("#docs")),
                events(),
            )
            .unwrap();
        frame(&mut surface, ctx);
        assert!(surface.link.recipe.get_val().is_some());
    });
}
#[component(hierarchy:root {wrapper {link}})]
struct AlertHeading {
    #[child]
    root: crate::alert::AlertTitle,
    #[child]
    wrapper: Rect,
    #[child]
    link: TextLink,
}

#[test]
fn alert_title_styles_a_nested_text_link_without_an_explicit_prose_context() {
    with_build_context(|ctx| {
        let mut heading = AlertHeading::build(ctx).unwrap();
        heading
            .root
            .configure(ctx, &crate::alert::AlertContext::default(), "")
            .unwrap();
        heading
            .link
            .configure(ctx, &Theme::default(), None, props(Some("#docs")), events())
            .unwrap();
        settled_semantic_snapshot(heading.as_mut(), ctx, (400.0, 100.0)).unwrap();
        assert!(heading.link.recipe.get_val().is_some());

        let outside = Rect::build(ctx).unwrap();
        ctx.tree.add_child(outside.id(), heading.link.id()).unwrap();
        heading.link.before_compute_layout(ctx, true).unwrap();
        assert!(!heading.link.recipe.get_val().is_some());
    });
}

#[test]
fn destinations_and_placeholders_reconfigure_the_same_native_node_without_stale_capabilities() {
    with_build_context(|ctx| {
        let mut surface = Surface::build(ctx).unwrap();
        let theme = Theme::default();
        surface.link.root.automation_id("link");
        surface
            .link
            .configure(ctx, &theme, None, props(Some("")), events())
            .unwrap();
        let first = frame(&mut surface, ctx);
        let first = first.unique_node_by_automation_id("link").unwrap();
        let id = first.id;
        assert_eq!(first.url.as_deref(), Some(""));
        assert!(first.invokable && first.focusable);
        surface
            .link
            .configure(ctx, &theme, None, props(None), TextLinkEvents::default())
            .unwrap();
        let placeholder = frame(&mut surface, ctx);
        let placeholder = placeholder.unique_node_by_automation_id("link").unwrap();
        assert_eq!(placeholder.id, id);
        assert_eq!(placeholder.role, SemanticRole::Label);
        assert_eq!(placeholder.url, None);
        assert!(!placeholder.focusable && !placeholder.invokable && !placeholder.disabled);
        assert_eq!(surface.link.root.get_base().get_cursor(), None);
        surface
            .link
            .configure(ctx, &theme, None, props(Some("../next")), events())
            .unwrap();
        let restored = frame(&mut surface, ctx);
        let restored = restored.unique_node_by_automation_id("link").unwrap();
        assert_eq!(restored.id, id);
        assert_eq!(restored.url.as_deref(), Some("../next"));
        assert!(restored.focusable && restored.invokable);
    });
}
#[test]
fn retargeting_a_text_link_preserves_authored_handlers_on_the_same_root() {
    with_build_context(|ctx| {
        let mut link = TextLink::build(ctx).unwrap();
        let theme = Theme::default();
        let retained = Rc::new(());
        let owner = retained.clone();
        link.on_activated(ctx, move |_| {
            let _ = &owner;
            Ok(())
        });
        link.on_hovered(ctx, |_| Ok(()));
        let hover = ctx.hovered_scope(link.id());
        for href in [Some("#one"), None, Some(""), Some("#two")] {
            link.configure(
                ctx,
                &theme,
                None,
                props(href),
                href.map(|_| events()).unwrap_or_default(),
            )
            .unwrap();
            assert_eq!(
                Rc::strong_count(&retained),
                2,
                "lost authored activation at {href:?}"
            );
            assert!(hover.is_alive(), "lost authored hover at {href:?}");
        }
    });
}

#[test]
fn a_failed_configuration_preserves_the_current_route_and_callback_resources() {
    struct Resource(Rc<Cell<bool>>);
    impl Drop for Resource {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    with_build_context(|ctx| {
        let mut surface = Surface::build(ctx).unwrap();
        let theme = Theme::default();
        let released = Rc::new(Cell::new(false));
        let resource = Resource(released.clone());
        surface
            .link
            .configure(
                ctx,
                &theme,
                None,
                props(Some("#old")),
                TextLinkEvents::new(move |_, _| {
                    let _ = &resource;
                    Ok(())
                }),
            )
            .unwrap();
        surface.link.root.automation_id("link");
        assert!(
            surface
                .link
                .configure(
                    ctx,
                    &theme,
                    None,
                    props(Some("#invalid")),
                    TextLinkEvents::default()
                )
                .is_err()
        );
        assert!(!released.get());
        let snapshot = frame(&mut surface, ctx);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("link")
                .unwrap()
                .url
                .as_deref(),
            Some("#old")
        );
        with_build_context(|other| {
            let foreign_owner = Rect::build(other).unwrap();
            let foreign_scope = ProseScope::new(other, foreign_owner.id(), 16.0).unwrap();
            assert!(
                surface
                    .link
                    .configure(
                        ctx,
                        &theme,
                        Some(&foreign_scope.context()),
                        props(None),
                        TextLinkEvents::default()
                    )
                    .is_err()
            );
            assert!(!released.get());
            assert!(
                surface
                    .link
                    .configure(other, &theme, None, props(None), TextLinkEvents::default())
                    .is_err()
            );
        });
        assert!(!released.get());
        surface
            .link
            .configure(ctx, &theme, None, props(None), TextLinkEvents::default())
            .unwrap();
        assert!(released.get());
    });
}
#[test]
fn retained_widgets_do_not_keep_application_navigation_callbacks_after_window_close() {
    struct Resource(Rc<Cell<bool>>);
    impl Drop for Resource {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let released = Rc::new(Cell::new(false));
    let output = Rc::new(std::cell::RefCell::new(None));
    let retained = output.clone();
    let flag = released.clone();
    with_build_context(|ctx| {
        let mut link = TextLink::build(ctx).unwrap();
        let resource = Resource(flag);
        link.configure(
            ctx,
            &Theme::default(),
            None,
            props(Some("#docs")),
            TextLinkEvents::new(move |_, _| {
                let _ = &resource;
                Ok(())
            }),
        )
        .unwrap();
        *output.borrow_mut() = Some(link);
    });
    assert!(released.get());
    assert!(retained.borrow().is_some());
}
#[test]
fn replacing_prose_context_clears_styles_and_removed_links_reject_reconfiguration() {
    with_build_context(|ctx| {
        let mut surface = Surface::build(ctx).unwrap();
        let scope = ProseScope::new(ctx, surface.id(), 16.0).unwrap();
        let theme = Theme::default();
        surface
            .link
            .configure(
                ctx,
                &theme,
                Some(&scope.context()),
                props(None),
                TextLinkEvents::default(),
            )
            .unwrap();
        frame(&mut surface, ctx);
        assert!(surface.link.recipe.get_val().is_some());
        surface
            .link
            .configure(ctx, &theme, None, props(None), TextLinkEvents::default())
            .unwrap();
        frame(&mut surface, ctx);
        assert!(!surface.link.recipe.get_val().is_some());
        ctx.remove(surface.link.id()).unwrap();
        assert!(
            surface
                .link
                .configure(ctx, &theme, None, props(None), TextLinkEvents::default())
                .is_err()
        );
    });
}

#[test]
fn links_and_placeholders_publish_their_visible_text_as_native_accessible_content() {
    with_build_context(|ctx| {
        let mut surface = Surface::build(ctx).unwrap();
        let theme = Theme::default();
        surface.link.root.automation_id("link");
        surface
            .link
            .configure(ctx, &theme, None, props(Some("#docs")), events())
            .unwrap();
        let snapshot = frame(&mut surface, ctx);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("link")
                .unwrap()
                .name
                .as_deref(),
            Some("Read documentation")
        );
        surface
            .link
            .configure(ctx, &theme, None, props(None), TextLinkEvents::default())
            .unwrap();
        let snapshot = frame(&mut surface, ctx);
        let text = snapshot.unique_node_by_automation_id("link").unwrap();
        assert_eq!(text.role, SemanticRole::Label);
        assert_eq!(text.name.as_deref(), Some("Read documentation"));
        assert!(!text.focusable && !text.invokable);
    });
}
