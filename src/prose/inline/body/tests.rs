use super::*;
use crate::prose::{InlineLink, InlineNode};
use gfx_ui::{
    semantics::SemanticRole,
    testing::{settled_semantic_snapshot, with_build_context},
    text::TextStyle,
};
fn content() -> InlineContent {
    InlineContent::new([
        InlineNode::text("Open "),
        InlineNode::Link(InlineLink {
            id: "guide".to_owned(),
            href: Some("#guide".to_owned()),
            accessible_name: None,
            children: vec![InlineNode::text(
                "the full documentation and important release notes",
            )],
        }),
        InlineNode::text(" before making changes."),
    ])
    .unwrap()
}
#[test]
fn wrapped_links_own_native_semantics_but_do_not_capture_the_gaps_between_fragments() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut body = InlineBody::build(ctx).unwrap();
        body.root.width(px(160.));
        ctx.provide_text_style(
            body.id(),
            TextStyle {
                font_size: Some(14.),
                line_height: Some(21.0.into()),
                ..Default::default()
            },
        )
        .unwrap();
        body.configure(
            ctx,
            &theme,
            None,
            content(),
            TextLinkEvents::new(|_, _| Ok(())),
            body.id(),
        )
        .unwrap();
        let snapshot = settled_semantic_snapshot(body.as_mut(), ctx, (300., 300.)).unwrap();
        let link = snapshot
            .nodes
            .iter()
            .find(|n| n.url.as_deref() == Some("#guide"))
            .unwrap();
        assert_eq!(link.role, SemanticRole::Link);
        assert!(link.focusable && link.invokable);
        let anchor = &body.anchors[0];
        let geometry = anchor.geometry.as_ref().unwrap();
        assert!(geometry.rects.len() > 1);
        assert!(geometry.rects[0].0 > 20.);
        let plain = body
            .text
            .range_rects(gfx_ui::elements::TextSelection::new(
                Some(gfx_ui::lib::cosmic_text::Cursor::new(0, 0)),
                Some(gfx_ui::lib::cosmic_text::Cursor::new(0, 4)),
            ))
            .unwrap()[0];
        assert!(
            !anchor
                .contains_point((plain.0 + 1., plain.1 + plain.3 * 0.5))
                .unwrap()
        );
        let (x, y, w, h) = geometry.clone().into_window_rects()[0];
        assert!(anchor.contains_point((x + w * 0.5, y + h * 0.5)).unwrap());
    });
}
#[test]
fn paint_state_and_presentation_motion_reuse_glyphs_and_project_native_link_bounds_once() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut body = InlineBody::build(ctx).unwrap();
        body.root.width(px(160.));
        body.root
            .translate(Affine::translate((40., 25.)) * Affine::rotate(0.2));
        body.bind_interaction_transform(&StateCell::new(Affine::translate((7., 3.))));
        let scope_owner = Rect::build(ctx).unwrap();
        let scope = crate::prose::ProseScope::new(ctx, scope_owner.id(), 16.).unwrap();
        ctx.add_child(scope_owner.id(), body.id()).unwrap();
        body.configure(
            ctx,
            &theme,
            Some(scope.context()),
            content(),
            TextLinkEvents::new(|_, _| Ok(())),
            body.id(),
        )
        .unwrap();
        settled_semantic_snapshot(body.as_mut(), ctx, (400., 400.)).unwrap();
        assert_eq!(
            body.recipe.get_val(),
            Some(crate::prose::context::LinkRecipe::default())
        );
        let before: Vec<_> = body
            .text
            .get_buffer()
            .layout_runs()
            .map(|r| r.glyphs.as_ptr())
            .collect();
        body.text.get_buffer_mut().set_redraw(false);
        let mut state = body.anchors[0].control.state.get_val();
        state.hovered = true;
        body.anchors[0].control.state.set(state);
        settled_semantic_snapshot(body.as_mut(), ctx, (400., 400.)).unwrap();
        assert!(!body.text.get_buffer().redraw());
        assert_eq!(
            before,
            body.text
                .get_buffer()
                .layout_runs()
                .map(|r| r.glyphs.as_ptr())
                .collect::<Vec<_>>()
        );
        let anchor = &body.anchors[0];
        let boxes = anchor.geometry.clone().unwrap().into_window_rects();
        let bounds = boxes
            .iter()
            .map(|&(x, y, w, h)| {
                gfx_ui::lib::peniko::kurbo::Rect::new(
                    x.into(),
                    y.into(),
                    (x + w).into(),
                    (y + h).into(),
                )
            })
            .reduce(|a, b| a.union(b))
            .unwrap();
        let actual = anchor.get_base().world_bounds();
        for (a, b) in [actual.x0, actual.y0, actual.x1, actual.y1]
            .into_iter()
            .zip([bounds.x0, bounds.y0, bounds.x1, bounds.y1])
        {
            assert!((a - b).abs() < 0.001);
        }
    });
}

#[test]
fn item_description_uses_its_direct_link_recipe_and_preserves_nested_anchor_structure() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut description = crate::item::ItemDescription::build(ctx).unwrap();
        description.configure(ctx, &theme).unwrap();
        description.width(px(210.));
        let mut body = InlineBody::build(ctx).unwrap();
        ctx.add_child(description.id(), body.id()).unwrap();
        let content = InlineContent::new([
            InlineNode::Link(InlineLink {
                id: "direct".to_owned(),
                href: Some("#direct".to_owned()),
                accessible_name: None,
                children: vec![InlineNode::text("direct")],
            }),
            InlineNode::text(" and "),
            InlineNode::Group(vec![InlineNode::Link(InlineLink {
                id: "nested".to_owned(),
                href: Some("#nested".to_owned()),
                accessible_name: None,
                children: vec![InlineNode::text("nested")],
            })]),
        ])
        .unwrap();
        body.configure(
            ctx,
            &theme,
            Some(description.prose_context()),
            content,
            TextLinkEvents::new(|_, _| Ok(())),
            body.id(),
        )
        .unwrap();
        // This manual typed view shares the same actual ancestry as a committed InlineText body.
        description.before_compute_layout(ctx, true).unwrap();
        settled_semantic_snapshot(body.as_mut(), ctx, (300., 200.)).unwrap();
        assert_eq!(
            body.recipe.get_val(),
            Some(crate::prose::context::LinkRecipe::direct(4, true))
        );
        assert!(body.anchors[0].spec.as_ref().unwrap().direct);
        assert!(!body.anchors[1].spec.as_ref().unwrap().direct);
        assert_eq!(body.text.get_line_height(), 21.);
    });
}

#[test]
fn placeholder_text_keeps_the_selection_cursor_without_becoming_a_tab_stop() {
    with_build_context(|ctx| {
        let mut body = InlineBody::build(ctx).unwrap();
        let content = InlineContent::new([InlineNode::Link(InlineLink {
            id: "placeholder".to_owned(),
            href: None,
            accessible_name: None,
            children: vec![InlineNode::text("selectable placeholder")],
        })])
        .unwrap();
        body.configure(
            ctx,
            &Theme::default(),
            None,
            content,
            TextLinkEvents::default(),
            body.id(),
        )
        .unwrap();
        assert_eq!(
            body.anchors[0].get_base().get_cursor(),
            Some(gfx_ui::input::CursorIcon::Text)
        );
    });
}

#[test]
fn marker_content_links_have_direct_ancestry_without_item_hover_color_or_offset() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut marker = crate::marker::MarkerContent::build(ctx).unwrap();
        marker.configure(ctx).unwrap();
        marker.width(px(210.));
        let mut body = InlineBody::build(ctx).unwrap();
        ctx.add_child(marker.id(), body.id()).unwrap();
        body.configure(
            ctx,
            &theme,
            marker.prose(),
            InlineContent::new([
                InlineNode::Link(InlineLink {
                    id: "direct".into(),
                    href: Some("#direct".into()),
                    accessible_name: None,
                    children: vec![InlineNode::text("direct")],
                }),
                InlineNode::Group(vec![InlineNode::Link(InlineLink {
                    id: "nested".into(),
                    href: Some("#nested".into()),
                    accessible_name: None,
                    children: vec![InlineNode::text("nested")],
                })]),
            ])
            .unwrap(),
            TextLinkEvents::default(),
            body.id(),
        )
        .unwrap();
        settled_semantic_snapshot(body.as_mut(), ctx, (300., 200.)).unwrap();
        let recipe = body.recipe.get_val().unwrap();
        assert!(recipe.accepts(body.anchors[0].spec.as_ref().unwrap().direct));
        assert!(!recipe.accepts(body.anchors[1].spec.as_ref().unwrap().direct));
        // Direct-child ancestry and visual recipe are independent: Marker uses the inherited
        // foreground/3px offset, while Item metadata uses primary/4px.
        assert_eq!(recipe.offset(), 3.);
        assert!(!recipe.primary_hover());
    });
}
#[test]
fn item_description_inherits_its_source_leading_at_a_larger_inline_font() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut description = crate::item::ItemDescription::build(ctx).unwrap();
        description.configure(ctx, &theme).unwrap();
        description.width(px(300.));
        let mut body = InlineBody::build(ctx).unwrap();
        ctx.add_child(description.id(), body.id()).unwrap();
        body.configure(
            ctx,
            &theme,
            None,
            InlineContent::new([InlineNode::styled(
                "Larger inline text",
                gfx_ui::text::TextSpanStyle {
                    font_size: Some(24.),
                    ..Default::default()
                },
            )])
            .unwrap(),
            TextLinkEvents::new(|_, _| Ok(())),
            description.id(),
        )
        .unwrap();
        settled_semantic_snapshot(body.as_mut(), ctx, (400., 200.)).unwrap();
        let buffer = body.text.get_buffer();
        let metrics: gfx_ui::lib::cosmic_text::Metrics = buffer.lines[0]
            .attrs_list()
            .get_span(0)
            .metrics_opt
            .unwrap()
            .into();
        assert_eq!(metrics.font_size, 24.);
        assert_eq!(
            metrics.line_height, 36.,
            "ItemDescription froze leading at its default 14px size"
        );
    });
}
#[test]
fn item_title_root_font_size_keeps_the_sources_unitless_snug_leading() {
    with_build_context(|ctx| {
        ctx.font_system
            .db_mut()
            .load_font_data(crate::theme::FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut title = crate::item::ItemTitle::build(ctx).unwrap();
        title.configure(ctx, &theme).unwrap();
        ctx.provide_text_style(
            title.id(),
            TextStyle {
                font_size: Some(18.),
                ..Default::default()
            },
        )
        .unwrap();
        let mut text = Text::build(ctx).unwrap();
        text.text("Caller title".to_owned());
        ctx.add_child(title.id(), text.id()).unwrap();
        settled_semantic_snapshot(text.as_mut(), ctx, (400., 200.)).unwrap();
        assert_eq!(text.get_font_size(), 18.);
        assert_eq!(
            text.get_line_height(),
            24.75,
            "ItemTitle froze leading at its original 14px size"
        );
    });
}

#[test]
fn native_button_policy_keeps_local_caption_text_out_of_the_pointer_focus_path() {
    use gfx_ui::{
        elements::{TextSelectionHost, TextSelectionStyle, TextUserSelect},
        hit_test::result::BoxHitTestResult,
    };
    with_build_context(|ctx| {
        let parent = Rect::build(ctx).unwrap();
        ctx.provide_text_selection_host(parent.id(), Some(TextSelectionHost::Button))
            .unwrap();
        let mut body = InlineBody::build(ctx).unwrap();
        body.root.width(px(240.));
        ctx.add_child(parent.id(), body.id()).unwrap();
        body.configure(
            ctx,
            &Theme::default(),
            None,
            InlineContent::new([InlineNode::text("Passive custom caption")]).unwrap(),
            TextLinkEvents::default(),
            body.id(),
        )
        .unwrap();
        let passive = settled_semantic_snapshot(body.as_mut(), ctx, (300., 100.)).unwrap();
        let passive = passive
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Passive custom caption"))
            .unwrap();
        assert!(
            !passive.focusable,
            "passive caption text must not advertise an independent native focus target"
        );
        let label_id = passive.id;
        let mut hits = BoxHitTestResult::new();
        body.hit_test(&mut hits, (8., 8.), None).unwrap();
        assert!(
            !hits
                .entries()
                .iter()
                .any(|hit| hit.target == body.text.id()),
            "local caption selection stole the native button's pointer/focus target"
        );
        ctx.provide_text_selection_style(
            body.text.id(),
            TextSelectionStyle {
                user_select: Some(TextUserSelect::Text),
                ..Default::default()
            },
        )
        .unwrap();
        let active = settled_semantic_snapshot(body.as_mut(), ctx, (300., 100.)).unwrap();
        let active = active
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Passive custom caption"))
            .unwrap();
        assert_eq!(
            active.id, label_id,
            "policy changes must retain the glyph/semantic owner"
        );
        assert!(
            active.focusable,
            "an explicit Text policy must restore its authored local focus surface"
        );
        let mut hits = BoxHitTestResult::new();
        body.hit_test(&mut hits, (8., 8.), None).unwrap();
        assert!(
            hits.entries()
                .iter()
                .any(|hit| hit.target == body.text.id()),
            "an explicit Text selection declaration must retain its own input surface"
        );
    });
}
