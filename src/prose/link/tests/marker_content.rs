use super::*;
use crate::{
    data::{DataAttributes, SourceElement},
    marker::MarkerContent,
};
use gfx_ui::{Brush, Color, layout::StyleExt, prelude::*};

#[component(hierarchy:root {content {direct wrapper {nested}}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    content: MarkerContent,
    #[child]
    direct: DataAttributes<TextLink>,
    #[child]
    wrapper: Rect,
    #[child]
    nested: TextLink,
}

#[test]
fn marker_content_styles_real_direct_anchors_without_an_explicit_context() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut tokens = theme.tokens.get_val();
        tokens.foreground = Color::rgb(16, 48, 72);
        tokens.primary = Color::rgb(202, 62, 32);
        theme.tokens.set(tokens);
        let mut scene = Scene::build(ctx).unwrap();
        scene.root.width(px(300.)).height(px(120.));
        theme.provide_text_style(ctx, scene.id()).unwrap();
        scene.content.configure(ctx).unwrap();
        for link in [scene.direct.root.as_mut(), scene.nested.as_mut()] {
            link.configure(ctx, &theme, None, props(Some("#docs")), events())
                .unwrap();
        }
        let id = scene.direct.id();
        scene.direct.automation_id("direct");
        let first = settled_semantic_snapshot(scene.as_mut(), ctx, (300., 120.)).unwrap();
        let identity = first.unique_node_by_automation_id("direct").unwrap().id;
        let recipe = scene
            .direct
            .root
            .recipe
            .get_val()
            .expect("MarkerContent should decorate direct anchors");
        assert_eq!(recipe.offset(), 3.);
        assert!(!recipe.primary_hover());
        assert!(scene.nested.recipe.get_val().is_none());

        let state = scene.direct.root.interaction_state();
        let mut interaction = state.get_val();
        interaction.hovered = true;
        state.set(interaction);
        settled_semantic_snapshot(scene.as_mut(), ctx, (300., 120.)).unwrap();
        let foreground = ctx
            .text_color_reader(id, gfx_ui::text::TextColorScope::SelfAndAncestors)
            .unwrap();
        foreground.prepare(ctx).unwrap();
        assert_eq!(
            foreground.source().get_ref().as_ref(),
            Some(&Brush::Solid(tokens.foreground))
        );

        // A caller-authored role survives while the source tag changes between an anchor and span.
        scene
            .direct
            .set_source_element(ctx, Some(SourceElement::Other))
            .unwrap();
        let generic = settled_semantic_snapshot(scene.as_mut(), ctx, (300., 120.)).unwrap();
        assert!(scene.direct.root.recipe.get_val().is_none());
        assert_eq!(
            generic.unique_node_by_automation_id("direct").unwrap().id,
            identity
        );

        scene.direct.set_source_element(ctx, None).unwrap();
        ctx.tree.remove_child(scene.content.id(), id).unwrap();
        ctx.tree.add_child(scene.wrapper.id(), id).unwrap();
        settled_semantic_snapshot(scene.as_mut(), ctx, (300., 120.)).unwrap();
        assert!(scene.direct.root.recipe.get_val().is_none());
        ctx.tree.remove_child(scene.wrapper.id(), id).unwrap();
        ctx.tree.add_child(scene.content.id(), id).unwrap();
        let restored = settled_semantic_snapshot(scene.as_mut(), ctx, (300., 120.)).unwrap();
        assert_eq!(scene.direct.root.recipe.get_val(), Some(recipe));
        assert_eq!(
            restored.unique_node_by_automation_id("direct").unwrap().id,
            identity
        );
    });
}
