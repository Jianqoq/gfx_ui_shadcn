//! Panel's source descendant selectors must not require manual prose-context plumbing.
use super::*;
use crate::{
    accordion::{
        Accordion, AccordionContent, AccordionContentProps, AccordionEvents, AccordionItem,
        AccordionItemEvents, AccordionItemProps, AccordionState,
    },
    prose::Paragraph,
};
use gfx_ui::{layout::StyleExt, prelude::*};
use gfx_ui::{lib::taffy::Display, motion::MotionPolicy};
use std::cell::RefCell;
#[component(hierarchy:root {panel})]
struct Disclosure {
    #[child]
    root: Rect,
    #[child]
    panel: AccordionContent,
}
#[component(hierarchy:root {item})]
struct PanelTree {
    #[child]
    root: Accordion,
    #[child]
    item: AccordionItem<Disclosure>,
}
#[component(hierarchy:root {paragraph wrapper {link}})]
struct RichBody {
    #[child]
    root: Rect,
    #[child]
    paragraph: Paragraph,
    #[child]
    wrapper: Rect,
    #[child]
    link: TextLink,
}
fn descendants() -> (Option<crate::prose::context::LinkRecipe>, f32) {
    with_build_context(|ctx| {
        let mut tree = PanelTree::build(ctx).unwrap();
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        tree.root
            .configure(
                ctx,
                &AccordionState::new(vec!["entry".into()]),
                AccordionEvents::default(),
            )
            .unwrap();
        tree.item
            .configure(
                ctx,
                &theme,
                &tree.root.context(),
                AccordionItemProps {
                    value: Some("entry"),
                    ..Default::default()
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
        tree.item.content.root.display(Display::Block);
        let observed = Rc::new(RefCell::new(None));
        let output = observed.clone();
        let body_theme = theme.clone();
        tree.item
            .content
            .panel
            .configure::<RichBody, _>(
                ctx,
                &theme,
                &tree.item.context(),
                AccordionContentProps::default(),
                move |body, ctx| {
                    body.root.display(Display::Block).width(pct(100.));
                    body.wrapper.display(Display::Block);
                    body.paragraph.configure(ctx, None)?;
                    body.paragraph
                        .content
                        .text("A paragraph before the link".to_owned());
                    body.link
                        .configure(ctx, &body_theme, None, props(Some("#notes")), events())?;
                    *output.borrow_mut() = Some((body.link.recipe.clone(), body.paragraph.id()));
                    Ok(())
                },
            )
            .unwrap();
        for _ in 0..4 {
            settled_semantic_snapshot(tree.as_mut(), ctx, (400., 300.)).unwrap();
        }
        let observed = observed.borrow();
        let (recipe, paragraph) = observed.as_ref().unwrap();
        (
            recipe.get_val(),
            ctx.tree.layout(*paragraph).unwrap().margin.bottom,
        )
    })
}
#[test]
fn panel_descendants_automatically_style_nested_links_without_an_explicit_context() {
    let (recipe, _) = descendants();
    let recipe =
        recipe.expect("Panel's descendant anchor selector was lost without an explicit context");
    assert_eq!(recipe.offset(), 3.);
    assert!(!recipe.primary_hover());
}
#[test]
fn panel_descendants_automatically_apply_non_last_paragraph_spacing() {
    let (_, spacing) = descendants();
    assert_eq!(
        spacing, 16.,
        "Panel's non-last paragraph selector required manual context plumbing"
    );
}
