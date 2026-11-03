use super::*;
use gfx_ui::{
    elements::DynMutationOutcome,
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
};
fn content(href: Option<&str>) -> InlineContent {
    InlineContent::new([
        InlineNode::text("Read "),
        InlineNode::Link(InlineLink {
            id: "notes".to_owned(),
            href: href.map(str::to_owned),
            accessible_name: None,
            children: vec![InlineNode::text("the notes")],
        }),
    ])
    .unwrap()
}
#[test]
fn public_inline_configuration_commits_one_paragraph_and_preserves_it_on_validation_failure() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut inline = InlineText::build(ctx).unwrap();
        inline.width(px(160.));
        let ticket = inline
            .configure(
                ctx,
                &theme,
                None,
                content(Some("#notes")),
                TextLinkEvents::new(|_, _| Ok(())),
            )
            .unwrap();
        assert!(matches!(ticket.outcome(), DynMutationOutcome::Pending));
        let first = settled_semantic_snapshot(inline.as_mut(), ctx, (300., 200.)).unwrap();
        assert!(matches!(
            ticket.outcome(),
            DynMutationOutcome::Committed { .. }
        ));
        let link = first
            .nodes
            .iter()
            .find(|node| node.url.as_deref() == Some("#notes"))
            .unwrap();
        assert!(link.focusable && link.invokable);
        assert!(
            inline
                .configure(
                    ctx,
                    &theme,
                    None,
                    content(Some("#bad")),
                    TextLinkEvents::default()
                )
                .is_err()
        );
        let unchanged = settled_semantic_snapshot(inline.as_mut(), ctx, (300., 200.)).unwrap();
        assert!(
            unchanged
                .nodes
                .iter()
                .any(|node| node.id == link.id && node.url.as_deref() == Some("#notes"))
        );
        inline
            .configure(ctx, &theme, None, content(None), TextLinkEvents::default())
            .unwrap();
        let next = settled_semantic_snapshot(inline.as_mut(), ctx, (300., 200.)).unwrap();
        assert!(
            !next
                .nodes
                .iter()
                .any(|node| node.role == SemanticRole::Link)
        );
        let placeholder = next
            .nodes
            .iter()
            .find(|node| node.name.as_deref() == Some("the notes"))
            .unwrap();
        assert!(!placeholder.focusable && !placeholder.invokable);
    });
}
#[test]
fn empty_paragraphs_have_no_strut_but_a_break_keeps_one_native_line() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut inline = InlineText::build(ctx).unwrap();
        inline.width(px(160.));
        inline
            .configure(
                ctx,
                &theme,
                None,
                InlineContent::default(),
                TextLinkEvents::default(),
            )
            .unwrap();
        settled_semantic_snapshot(inline.as_mut(), ctx, (300., 200.)).unwrap();
        assert_eq!(inline.get_base().get_size().1, 0.);
        inline
            .configure(
                ctx,
                &theme,
                None,
                InlineContent::new([InlineNode::Break]).unwrap(),
                TextLinkEvents::default(),
            )
            .unwrap();
        settled_semantic_snapshot(inline.as_mut(), ctx, (300., 200.)).unwrap();
        assert!(inline.get_base().get_size().1 > 0.);
    });
}

#[test]
fn dropping_an_item_description_retires_its_context_even_while_the_native_node_remains() {
    with_build_context(|ctx| {
        let description = crate::item::ItemDescription::build(ctx).unwrap();
        let id = description.id();
        let context = description.prose_context();
        assert!(context.is_alive());
        drop(description);
        assert!(ctx.tree.has_node(id));
        assert!(
            !context.is_alive(),
            "a removed Rust provider cannot keep styling descendants through its node lease"
        );
    });
}
