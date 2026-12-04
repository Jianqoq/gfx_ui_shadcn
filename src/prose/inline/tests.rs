use super::*;
use gfx_ui::{
    elements::{DynMutationOutcome, Rect},
    lib::taffy::Dimension,
    semantics::SemanticRole,
    testing::{semantic_snapshot, settled_semantic_snapshot, with_build_context},
    var::StateCell,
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

#[test]
fn inline_widget_replacements_validate_bindings_and_roll_back_failed_factories() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut inline = InlineText::build(ctx).unwrap();
        inline.width(px(140.));
        let layout = (300., 200.);
        let fixture = || InlineContent::new([InlineNode::Widget("control".into())]).unwrap();
        let binding = || {
            InlineWidget::new::<Rect, _>("control", |rect, _| {
                rect.width(px(32.)).height(px(14.)).automation_id("control");
                Ok(())
            })
        };
        let receipt = inline
            .configure_with_widgets(
                ctx,
                &theme,
                None,
                fixture(),
                TextLinkEvents::default(),
                [binding()],
            )
            .unwrap();
        let snapshot = settled_semantic_snapshot(inline.as_mut(), ctx, layout).unwrap();
        assert!(matches!(
            receipt.outcome(),
            DynMutationOutcome::Committed { .. }
        ));
        let before = snapshot.unique_node_by_automation_id("control").unwrap();
        assert_eq!(before.bounds.width, 32.);

        for bindings in [vec![], vec![binding(), binding()]] {
            assert!(
                inline
                    .configure_with_widgets(
                        ctx,
                        &theme,
                        None,
                        fixture(),
                        TextLinkEvents::default(),
                        bindings
                    )
                    .is_err()
            );
        }
        let invalid = InlineWidget::new::<Rect, _>("control", |_, _| {
            Err(anyhow::anyhow!("inline widget factory rejected").into())
        });
        let receipt = inline
            .configure_with_widgets(
                ctx,
                &theme,
                None,
                fixture(),
                TextLinkEvents::default(),
                [invalid],
            )
            .unwrap();
        assert!(settled_semantic_snapshot(inline.as_mut(), ctx, layout).is_err());
        assert!(matches!(
            receipt.outcome(),
            DynMutationOutcome::Rejected { .. }
        ));
        let snapshot = settled_semantic_snapshot(inline.as_mut(), ctx, layout).unwrap();
        let after = snapshot.unique_node_by_automation_id("control").unwrap();
        assert_eq!(before.id, after.id);
        assert_eq!(before.bounds, after.bounds);
    });
}

#[test]
fn live_widget_size_reflows_the_paragraph_then_reuses_stable_geometry() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut inline = InlineText::build(ctx).unwrap();
        inline.width(px(120.));
        let width = StateCell::new(Dimension::length(16.));
        let binding = width.clone();
        inline
            .configure_with_widgets(
                ctx,
                &theme,
                None,
                InlineContent::new([
                    InlineNode::text("Before "),
                    InlineNode::Widget("control".into()),
                    InlineNode::text(" after"),
                ])
                .unwrap(),
                TextLinkEvents::default(),
                [InlineWidget::new::<Rect, _>("control", move |rect, _| {
                    rect.width(&binding)
                        .height(px(16.))
                        .automation_id("resizable");
                    Ok(())
                })],
            )
            .unwrap();
        let size = (300., 200.);
        let before = settled_semantic_snapshot(inline.as_mut(), ctx, size).unwrap();
        let before = before.unique_node_by_automation_id("resizable").unwrap();
        let original_height = inline.get_base().get_size().1;

        width.set_if_changed(Dimension::length(105.));
        let resized = settled_semantic_snapshot(inline.as_mut(), ctx, size).unwrap();
        let resized = resized.unique_node_by_automation_id("resizable").unwrap();
        assert_eq!(resized.id, before.id);
        assert_eq!(resized.bounds.width, 105.);
        assert!(resized.bounds.y > before.bounds.y);
        assert!(inline.get_base().get_size().1 > original_height);

        // A stable frame must finish once without another object-metrics invalidation.
        let stable = semantic_snapshot(inline.as_mut(), ctx, size).unwrap();
        assert_eq!(
            stable
                .unique_node_by_automation_id("resizable")
                .unwrap()
                .bounds,
            resized.bounds
        );
    });
}
