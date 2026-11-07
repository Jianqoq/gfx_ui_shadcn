use super::*;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {paragraph tail})]
struct Surface {
    #[child]
    root: Rect,
    #[child]
    paragraph: Paragraph,
    #[child]
    tail: Rect,
}
fn setup(ctx: &mut BuildContext) -> (Box<Surface>, ProseScope) {
    let mut surface = Surface::build(ctx).unwrap();
    surface.root.display(Display::Block).width(pct(100.0));
    surface
        .paragraph
        .content
        .text("A paragraph".to_owned())
        .font_size(14.0)
        .line_height(20.0);
    surface.tail.height(px(8.0));
    surface.paragraph.root.automation_id("source-paragraph");
    let scope = ProseScope::new(ctx, surface.id(), 16.0).unwrap();
    surface
        .paragraph
        .configure(ctx, Some(&scope.context()))
        .unwrap();
    (surface, scope)
}
fn frame(surface: &mut Surface, ctx: &mut BuildContext) {
    settled_semantic_snapshot(surface, ctx, (300.0, 200.0)).unwrap();
}
fn margin(paragraph: &Paragraph, ctx: &BuildContext) -> LengthPercentageAuto {
    ctx.tree.node(paragraph.id()).unwrap().style().margin.bottom
}
#[test]
fn source_nonlast_spacing_follows_real_siblings_including_hidden_and_ordinary_nodes() {
    with_build_context(|ctx| {
        let (mut surface, _scope) = setup(ctx);
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(16.0)
        );
        assert_eq!(surface.tail.get_base().world_bounds().y0, 36.0);
        let snapshot = settled_semantic_snapshot(&mut *surface, ctx, (300.0, 200.0)).unwrap();
        let paragraph = snapshot
            .unique_node_by_automation_id("source-paragraph")
            .unwrap();
        assert_eq!(paragraph.role, SemanticRole::Paragraph);
        assert!(!paragraph.focusable && !paragraph.invokable);
        surface.tail.display(Display::None);
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(16.0)
        );
        ctx.tree
            .set_children(surface.id(), &[surface.tail.id(), surface.paragraph.id()])
            .unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(0.0)
        );
        ctx.tree
            .set_children(surface.id(), &[surface.paragraph.id(), surface.tail.id()])
            .unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(16.0)
        );
    });
}
#[test]
fn paragraph_styles_apply_only_inside_the_given_ancestor_and_inline_margin_wins() {
    with_build_context(|ctx| {
        let (mut surface, scope) = setup(ctx);
        frame(&mut surface, ctx);
        surface.paragraph.margin_bottom(px(7.0));
        ctx.tree
            .set_children(surface.id(), &[surface.tail.id(), surface.paragraph.id()])
            .unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(7.0)
        );
        let foreign_owner = Rect::build(ctx).unwrap();
        let unrelated = ProseScope::new(ctx, foreign_owner.id(), 40.0).unwrap();
        surface
            .paragraph
            .configure(ctx, Some(&unrelated.context()))
            .unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(0.0)
        );
        ctx.tree
            .set_children(surface.id(), &[surface.paragraph.id(), surface.tail.id()])
            .unwrap();
        surface
            .paragraph
            .configure(ctx, Some(&scope.context()))
            .unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(16.0)
        );
        surface.paragraph.configure(ctx, None).unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(0.0)
        );
    });
}
#[test]
fn late_dynamic_siblings_change_spacing_without_replacing_the_paragraph() {
    with_build_context(|ctx| {
        let mut parent = DynChildren::build(ctx).unwrap();
        parent.display(Display::Block);
        let scope = ProseScope::new(ctx, parent.id(), 16.0).unwrap();
        let paragraph = Rc::new(RefCell::new(None));
        let output = paragraph.clone();
        let context = scope.context();
        parent
            .handle()
            .push_with::<Paragraph, _>(move |p, ctx| {
                p.content
                    .text("Retained paragraph".to_owned())
                    .font_size(14.0)
                    .line_height(20.0);
                p.configure(ctx, Some(&context))?;
                *output.borrow_mut() = Some(p.id());
                Ok(())
            })
            .unwrap();
        for _ in 0..3 {
            settled_semantic_snapshot(&mut *parent, ctx, (300.0, 200.0)).unwrap();
        }
        let id = paragraph.borrow().unwrap();
        assert_eq!(
            ctx.tree.node(id).unwrap().style().margin.bottom,
            LengthPercentageAuto::length(0.0)
        );
        let (tail, _) = parent
            .handle()
            .push_with::<Rect, _>(|tail, _| {
                tail.height(px(8.0));
                Ok(())
            })
            .unwrap();
        for _ in 0..3 {
            settled_semantic_snapshot(&mut *parent, ctx, (300.0, 200.0)).unwrap();
        }
        assert_eq!(
            ctx.tree.node(id).unwrap().style().margin.bottom,
            LengthPercentageAuto::length(16.0)
        );
        assert!(ctx.tree.has_node(id));
        parent.handle().remove(tail).unwrap();
        for _ in 0..3 {
            settled_semantic_snapshot(&mut *parent, ctx, (300.0, 200.0)).unwrap();
        }
        assert_eq!(
            ctx.tree.node(id).unwrap().style().margin.bottom,
            LengthPercentageAuto::length(0.0)
        );
        assert!(ctx.tree.has_node(id));
    });
}
#[test]
fn foreign_windows_and_retired_sources_are_rejected_before_reconfiguration() {
    with_build_context(|a| {
        let (mut surface, scope) = setup(a);
        frame(&mut surface, a);
        with_build_context(|b| {
            let (mut other, _other_scope) = setup(b);
            assert_eq!(other.paragraph.id(), surface.paragraph.id());
            assert!(
                other
                    .paragraph
                    .configure(b, Some(&scope.context()))
                    .is_err()
            );
            assert!(surface.paragraph.configure(b, None).is_err());
        });
        frame(&mut surface, a);
        assert_eq!(
            margin(&surface.paragraph, a),
            LengthPercentageAuto::length(16.0)
        );
        let context = scope.context();
        let owner = surface.id();
        a.tree.remove_child(owner, surface.paragraph.id()).unwrap();
        a.remove(owner).unwrap();
        assert!(!context.is_alive());
        assert!(surface.paragraph.configure(a, Some(&context)).is_err());
    });
}
#[test]
fn replacing_an_automatic_rule_without_reparenting_releases_only_its_own_scope() {
    with_build_context(|ctx| {
        let (mut surface, _explicit) = setup(ctx);
        surface.paragraph.configure(ctx, None).unwrap();
        let old = ProseScope::descendants(ctx, surface.root.as_ref(), Some(9.0)).unwrap();
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(9.0)
        );

        let current = ProseScope::descendants(ctx, surface.root.as_ref(), Some(13.0)).unwrap();
        drop(old);
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(13.0)
        );

        drop(current);
        frame(&mut surface, ctx);
        assert_eq!(
            margin(&surface.paragraph, ctx),
            LengthPercentageAuto::length(0.0)
        );
    });
}

#[test]
fn retained_source_objects_do_not_keep_a_closed_window_context_alive() {
    let owner = Rc::new(RefCell::new(None));
    let output = owner.clone();
    let context = Rc::new(RefCell::new(None));
    let result = context.clone();
    with_build_context(|ctx| {
        let root = Rect::build(ctx).unwrap();
        let scope = ProseScope::new(ctx, root.id(), 16.0).unwrap();
        *result.borrow_mut() = Some(scope.context());
        *output.borrow_mut() = Some(scope);
    });
    assert!(!context.borrow().as_ref().unwrap().is_alive());
    assert!(owner.borrow().is_some());
}
