use super::*;
use crate::field::{DescriptionPosition, FieldDescription, FieldTextProps};
use std::cell::RefCell;

#[component(hierarchy:root {description {wrapper {nested}}})]
struct FieldLinks {
    #[child]
    root: Rect,
    #[child]
    description: FieldDescription,
    #[child]
    wrapper: Rect,
    #[child]
    nested: TextLink,
}

#[test]
fn field_description_decorates_authored_direct_links_and_keeps_nested_fallback() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut scene = FieldLinks::build(ctx).unwrap();
        let custom = FieldTextProps {
            text: "",
            custom: true,
        };
        scene
            .description
            .configure(&theme, custom, DescriptionPosition::default());
        scene
            .nested
            .configure(ctx, &theme, None, props(Some("#nested")), events())
            .unwrap();

        let committed = Rc::new(RefCell::new(None));
        let link_state = committed.clone();
        let link_theme = theme.clone();
        scene
            .description
            .content
            .handle()
            .push_with::<TextLink, _>(move |link, ctx| {
                link.configure(ctx, &link_theme, None, props(Some("#direct")), events())?;
                link.automation_id("direct");
                *link_state.borrow_mut() = Some(link.recipe.clone());
                Ok(())
            })
            .unwrap();
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400.0, 200.0)).unwrap();
        let direct_id = snapshot.unique_node_by_automation_id("direct").unwrap().id;
        let recipe = committed.borrow().as_ref().unwrap().clone();
        let direct = recipe
            .get_val()
            .expect("authored direct link has no source decoration");
        assert_eq!(direct.offset(), 4.0);
        assert!(direct.primary_hover());
        assert!(scene.nested.recipe.get_val().is_none());

        let _outer = ProseScope::descendants(ctx, scene.root.as_ref(), None).unwrap();
        scene
            .description
            .configure_base(&theme, custom, DescriptionPosition::default());
        let snapshot = settled_semantic_snapshot(scene.as_mut(), ctx, (400.0, 200.0)).unwrap();
        assert_eq!(
            snapshot.unique_node_by_automation_id("direct").unwrap().id,
            direct_id
        );
        assert_eq!(recipe.get_val(), Some(direct));
        let nested = scene.nested.recipe.get_val().unwrap();
        assert_eq!(nested.offset(), 3.0);
        assert!(!nested.primary_hover());
    });
}
