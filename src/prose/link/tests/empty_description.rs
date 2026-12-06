use super::*;
use crate::empty::EmptyDescription;
use gfx_ui::{Brush, Color, layout::StyleExt, prelude::*};

#[component(hierarchy:root {description {direct wrapper {nested}}})]
struct DescriptionScene {
    #[child]
    root: Rect,
    #[child]
    description: EmptyDescription,
    #[child]
    direct: TextLink,
    #[child]
    wrapper: Rect,
    #[child]
    nested: TextLink,
}
fn scene(ctx: &mut BuildContext, theme: &Theme) -> Box<DescriptionScene> {
    let mut scene = DescriptionScene::build(ctx).unwrap();
    theme.provide_text_style(ctx, scene.id()).unwrap();
    scene.root.width(px(400.)).height(px(200.));
    scene.description.configure(ctx, theme).unwrap();
    for link in [&mut scene.direct, &mut scene.nested] {
        link.configure(ctx, theme, None, props(Some("#docs")), events())
            .unwrap();
    }
    scene
}
fn settle(scene: &mut DescriptionScene, ctx: &mut BuildContext) {
    settled_semantic_snapshot(scene, ctx, (400., 200.)).unwrap();
}
fn color(link: &TextLink, ctx: &mut BuildContext) -> Brush {
    let reader = ctx
        .text_color_reader(link.id(), gfx_ui::text::TextColorScope::SelfAndAncestors)
        .unwrap();
    reader.prepare(ctx).unwrap();
    reader
        .source()
        .get_ref()
        .clone()
        .expect("text has no inherited foreground")
}
fn hover(link: &TextLink, value: bool) {
    let state = link.interaction_state();
    let mut interaction = state.get_val();
    interaction.hovered = value;
    state.set(interaction);
}

#[test]
fn empty_description_styles_direct_links_without_manual_context_and_keeps_nested_links_plain() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut tokens = theme.tokens.get_val();
        tokens.primary = Color::rgb(37, 99, 235);
        theme.tokens.set(tokens);
        let mut scene = scene(ctx, &theme);
        settle(&mut scene, ctx);
        let recipe = scene
            .direct
            .recipe
            .get_val()
            .expect("direct link has no source decoration");
        assert_eq!(recipe.offset(), 4.);
        assert!(recipe.primary_hover());
        assert!(scene.nested.recipe.get_val().is_none());
        assert_eq!(
            color(&scene.direct, ctx),
            Brush::Solid(tokens.muted_foreground)
        );
        hover(&scene.direct, true);
        hover(&scene.nested, true);
        settle(&mut scene, ctx);
        assert_eq!(color(&scene.direct, ctx), Brush::Solid(tokens.primary));
        assert_eq!(
            color(&scene.nested, ctx),
            Brush::Solid(tokens.muted_foreground)
        );
        tokens.primary = Color::rgb(0, 142, 88);
        theme.tokens.set(tokens);
        settle(&mut scene, ctx);
        assert_eq!(color(&scene.direct, ctx), Brush::Solid(tokens.primary));
        hover(&scene.direct, false);
        settle(&mut scene, ctx);
        assert_eq!(
            color(&scene.direct, ctx),
            Brush::Solid(tokens.muted_foreground)
        );

        // Native caller declarations retain precedence over the containing source recipe.
        ctx.provide_text_style(
            scene.direct.id(),
            TextStyle {
                color: Some(Brush::Solid(Color::rgb(180, 80, 0))),
                ..Default::default()
            },
        )
        .unwrap();
        hover(&scene.direct, true);
        settle(&mut scene, ctx);
        assert_eq!(
            color(&scene.direct, ctx),
            Brush::Solid(Color::rgb(180, 80, 0))
        );
    });
}

#[test]
fn a_direct_scope_that_does_not_match_keeps_applicable_outer_descendant_rules() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = scene(ctx, &theme);
        let _outer = ProseScope::descendants(ctx, scene.root.as_ref(), None).unwrap();
        settle(&mut scene, ctx);
        let direct = scene.direct.recipe.get_val().unwrap();
        let nested = scene.nested.recipe.get_val().unwrap();
        assert_eq!(direct.offset(), 4.);
        assert!(direct.primary_hover());
        assert_eq!(nested.offset(), 3.);
        assert!(!nested.primary_hover());

        ctx.tree
            .add_child(scene.wrapper.id(), scene.direct.id())
            .unwrap();
        scene.direct.before_compute_layout(ctx, true).unwrap();
        let moved = scene.direct.recipe.get_val().unwrap();
        assert_eq!(moved.offset(), 3.);
        assert!(!moved.primary_hover());
        ctx.tree
            .add_child(scene.description.id(), scene.nested.id())
            .unwrap();
        scene.nested.before_compute_layout(ctx, true).unwrap();
        assert_eq!(scene.nested.recipe.get_val().unwrap().offset(), 4.);
    });
}

#[test]
fn description_reconfiguration_keeps_its_scope_and_leaving_the_owner_releases_decoration() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = scene(ctx, &theme);
        settle(&mut scene, ctx);
        let id = scene.direct.id();
        for _ in 0..3 {
            scene.description.configure(ctx, &theme).unwrap();
            settle(&mut scene, ctx);
            assert_eq!(scene.direct.id(), id);
            assert_eq!(scene.direct.recipe.get_val().unwrap().offset(), 4.);
        }
        let outside = Rect::build(ctx).unwrap();
        ctx.tree.add_child(outside.id(), id).unwrap();
        scene.direct.before_compute_layout(ctx, true).unwrap();
        assert!(scene.direct.recipe.get_val().is_none());
        scene.description.root.drop_widget(ctx).unwrap();
        scene.direct.before_compute_layout(ctx, true).unwrap();
        assert!(scene.direct.recipe.get_val().is_none());
    });
}

#[test]
fn dynamically_inserted_links_discover_the_description_rule_after_commit() {
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut description = EmptyDescription::build(ctx).unwrap();
        description.configure(ctx, &theme).unwrap();
        let recipe = Rc::new(RefCell::new(None));
        let published = recipe.clone();
        description
            .root
            .handle()
            .push_with::<TextLink, _>(move |link, ctx| {
                link.configure(ctx, &theme, None, props(Some("#docs")), events())?;
                *published.borrow_mut() = Some(link.recipe.clone());
                Ok(())
            })
            .unwrap();
        settled_semantic_snapshot(description.as_mut(), ctx, (400., 200.)).unwrap();
        let reading = recipe
            .borrow()
            .as_ref()
            .cloned()
            .expect("child was not committed");
        let rule = reading
            .get_val()
            .expect("committed direct link has no decoration");
        assert_eq!(rule.offset(), 4.);
        assert!(rule.primary_hover());
    });
}

#[test]
fn description_direct_links_follow_source_children_across_native_hosts_and_portals() {
    with_build_context(|ctx| {
        let mut scene = scene(ctx, &Theme::default());
        settle(&mut scene, ctx);
        let link_id = scene.nested.id();
        assert!(scene.nested.recipe.get_val().is_none());

        let assembly = crate::data::Provider::children_host(ctx, scene.wrapper.as_ref()).unwrap();
        settle(&mut scene, ctx);
        assert_eq!(scene.nested.recipe.get_val().unwrap().offset(), 4.);

        let portal = crate::data::source::Portal::new(
            ctx,
            scene.wrapper.as_ref(),
            scene.nested.root.as_ref(),
        )
        .unwrap();
        settle(&mut scene, ctx);
        assert!(scene.nested.recipe.get_val().is_none());

        drop(portal);
        settle(&mut scene, ctx);
        assert_eq!(scene.nested.recipe.get_val().unwrap().offset(), 4.);
        let tag = crate::data::Provider::new(ctx, scene.nested.root.as_ref()).unwrap();
        tag.set_source_element(Some(crate::data::SourceElement::Other));
        settle(&mut scene, ctx);
        assert!(scene.nested.recipe.get_val().is_none());
        drop(tag);
        settle(&mut scene, ctx);
        assert_eq!(scene.nested.recipe.get_val().unwrap().offset(), 4.);
        drop(assembly);
        settle(&mut scene, ctx);
        assert!(scene.nested.recipe.get_val().is_none());
        assert_eq!(scene.nested.id(), link_id);
    });
}
