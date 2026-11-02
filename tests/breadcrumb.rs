//! Public semantics, placeholder policy, custom roots and retained responsive layout.
#[path = "../examples/support/breadcrumb_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    breadcrumb::*,
    gfx_ui::{build::Widget, semantics::SemanticRole, testing::with_build_context},
    style::Style,
    theme::{FONT_INTER, Theme},
};
#[test]
fn all_seven_parts_keep_real_landmark_list_link_current_page_and_hidden_decoration_semantics() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = fixture::Scene::build(ctx).unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (640.0, 360.0)).unwrap();
        let node = |id| snapshot.unique_node_by_automation_id(id).unwrap();
        assert_eq!(node("breadcrumb").role, SemanticRole::Navigation);
        assert_eq!(node("breadcrumb").name.as_deref(), Some("breadcrumb"));
        assert_eq!(node("custom").name.as_deref(), Some("Library location"));
        assert_eq!(node("list").role, SemanticRole::List);
        assert_eq!(node("first").role, SemanticRole::ListItem);
        for id in ["home", "docs"] {
            let n = node(id);
            assert_eq!(n.role, SemanticRole::Link);
            assert!(n.focusable && n.invokable && !n.disabled);
        }
        assert_eq!(node("home").url.as_deref(), Some("#home"));
        assert_eq!(node("page").role, SemanticRole::Link);
        assert_eq!(node("page").current_page, Some(true));
        assert!(node("page").disabled);
        assert!(!node("page").focusable && !node("page").invokable);
        assert_eq!(node("page").name.as_deref(), Some("Breadcrumb"));
        assert!(!node("placeholder").focusable && !node("placeholder").invokable);
        for id in ["sep1", "sep2", "sep3", "more"] {
            assert!(
                snapshot.unique_node_by_automation_id(id).is_none(),
                "{id} leaked into accessibility"
            );
        }
        assert_eq!(scene.trail.home.root.label.get_font_size(), 14.0);
    });
}
#[test]
fn theme_and_style_reconfiguration_preserve_caller_nodes_and_current_page_state() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = fixture::Scene::build(ctx).unwrap();
        let theme = Theme::default();
        scene.configure(ctx, &theme).unwrap();
        frames::idle(scene.as_mut(), ctx, (640.0, 360.0)).unwrap();
        let ids = [
            scene.trail.home.id(),
            scene.trail.more.id(),
            scene.trail.page.id(),
            scene.custom.separator.content.id(),
        ];
        theme.style.set(Style::Vega);
        let snapshot = frames::idle(scene.as_mut(), ctx, (320.0, 360.0)).unwrap();
        assert_eq!(
            ids,
            [
                scene.trail.home.id(),
                scene.trail.more.id(),
                scene.trail.page.id(),
                scene.custom.separator.content.id()
            ]
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("page")
                .unwrap()
                .current_page,
            Some(true)
        );
        scene
            .trail
            .home
            .configure(
                ctx,
                &theme,
                BreadcrumbLinkProps {
                    label: "Placeholder",
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (320.0, 360.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("home").unwrap();
        assert_eq!(node.url, None);
        assert!(!node.focusable && !node.invokable);
    });
}

#[test]
fn changing_the_page_label_keeps_its_native_name_and_visible_content_on_one_live_source() {
    use gfx_ui_shadcn::gfx_ui::var::State;
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut page = BreadcrumbPage::build(ctx).unwrap();
        let label = State::new("First page".to_owned());
        page.configure(
            ctx,
            &Theme::default(),
            BreadcrumbPageProps {
                label_source: Some(&label),
                ..Default::default()
            },
        )
        .unwrap();
        page.automation_id("page");
        let initial = frames::idle(page.as_mut(), ctx, (320.0, 100.0)).unwrap();
        let id = page.content.id();
        assert_eq!(
            initial
                .unique_node_by_automation_id("page")
                .unwrap()
                .name
                .as_deref(),
            Some("First page")
        );
        label.set("Updated page".to_owned());
        let updated = frames::idle(page.as_mut(), ctx, (320.0, 100.0)).unwrap();
        assert_eq!(
            updated
                .unique_node_by_automation_id("page")
                .unwrap()
                .name
                .as_deref(),
            Some("Updated page")
        );
        assert_eq!(page.content.id(), id);
    });
}

#[test]
fn a_retained_page_cannot_be_reconfigured_in_another_window_or_after_removal() {
    let mut retained = None;
    with_build_context(|ctx| {
        let mut page = BreadcrumbPage::build(ctx).unwrap();
        page.configure(
            ctx,
            &Theme::default(),
            BreadcrumbPageProps {
                label: "Original",
                ..Default::default()
            },
        )
        .unwrap();
        ctx.remove(page.id()).unwrap();
        assert!(
            page.configure(
                ctx,
                &Theme::default(),
                BreadcrumbPageProps {
                    label: "Removed",
                    ..Default::default()
                }
            )
            .is_err()
        );
        retained = Some(page);
    });
    with_build_context(|ctx| {
        assert!(
            retained
                .as_mut()
                .unwrap()
                .configure(ctx, &Theme::default(), Default::default())
                .is_err()
        );
    });
}

#[test]
fn an_inherited_parent_color_can_change_without_reconfiguring_links_or_decorations() {
    use gfx_ui_shadcn::gfx_ui::{
        Brush, Color,
        animation::VisualTransition,
        text::{TextColorScope, TextStyle},
        var::State,
    };
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut scene = fixture::Scene::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        scene.configure(ctx, &theme).unwrap();
        let color = State::new(TextStyle {
            color: Some(Brush::Solid(Color::rgb(180, 35, 24))),
            ..Default::default()
        });
        ctx.provide_text_style(scene.trail.list.id(), &color)
            .unwrap();
        let ids = [
            scene.trail.home.id(),
            scene.trail.sep1.content.id(),
            scene.trail.more.icon.id(),
        ];
        let link = ctx
            .text_color_reader(scene.trail.home.id(), TextColorScope::SelfAndAncestors)
            .unwrap();
        frames::idle(scene.as_mut(), ctx, (640.0, 360.0)).unwrap();
        link.prepare(ctx).unwrap();
        assert_eq!(
            *link.source().get_ref(),
            Some(Brush::Solid(Color::rgb(180, 35, 24)))
        );
        color.update(|style| style.color = Some(Brush::Solid(Color::rgb(20, 90, 180))));
        frames::idle(scene.as_mut(), ctx, (640.0, 360.0)).unwrap();
        link.prepare(ctx).unwrap();
        assert_eq!(
            *link.source().get_ref(),
            Some(Brush::Solid(Color::rgb(20, 90, 180)))
        );
        assert_eq!(
            ids,
            [
                scene.trail.home.id(),
                scene.trail.sep1.content.id(),
                scene.trail.more.icon.id()
            ]
        );
    });
}
