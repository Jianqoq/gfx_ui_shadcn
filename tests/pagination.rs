use gfx_ui_shadcn::{
    button::{ButtonEvents, ButtonRenderLink, ButtonSize},
    field::{FieldSet, GroupKind},
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::{flex_column, px},
        semantics::SemanticRole,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    pagination::*,
    style::Style,
    theme::{FONT_INTER, Theme},
};
#[test]
fn links_publish_live_current_page_without_selection_or_identity_changes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let active = StateCell::new(false);
        let disabled = StateCell::new(false);
        let mut link = PaginationLink::build(ctx).unwrap();
        link.configure(
            ctx,
            &theme,
            PaginationLinkProps {
                label: "2",
                is_active: Some(&active),
                disabled: Some(&disabled),
                ..Default::default()
            },
            ButtonEvents::default(),
        )
        .unwrap();
        let id = link.id();
        for (current, unavailable) in [(false, false), (true, false), (true, true), (false, false)]
        {
            active.set(current);
            disabled.set(unavailable);
            let s = semantic_snapshot(&mut *link, ctx, (200.0, 80.0)).unwrap();
            let n = s
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::Button)
                .unwrap();
            assert_eq!(n.current_page, Some(current));
            assert_eq!(n.selected, None);
            assert_eq!(n.disabled, unavailable);
            assert!(
                n.focusable,
                "an aria-disabled anchor retains programmatic focus"
            );
            assert_eq!(link.id(), id);
        }
        let next = StateCell::new(true);
        link.configure(
            ctx,
            &theme,
            PaginationLinkProps {
                label: "3",
                is_active: Some(&next),
                ..Default::default()
            },
            ButtonEvents::default(),
        )
        .unwrap();
        active.set(false);
        disabled.set(true);
        let s = semantic_snapshot(&mut *link, ctx, (200.0, 80.0)).unwrap();
        let n = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(n.current_page, Some(true));
        assert!(!n.disabled);
    });
}
#[test]
fn pagination_anchors_stay_available_inside_a_disabled_fieldset() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let disabled = StateCell::new(false);
        let mut fieldset = FieldSet::build(ctx).unwrap();
        fieldset.configure(&theme, Some(&disabled), GroupKind::Default);
        fieldset
            .content
            .handle()
            .push_with::<PaginationLink, _>(move |link, ctx| {
                link.configure(
                    ctx,
                    &theme,
                    PaginationLinkProps {
                        label: "Page 2",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
            })
            .unwrap();
        for state in [false, true, false] {
            disabled.set(state);
            let snapshot = semantic_snapshot(fieldset.as_mut(), ctx, (200.0, 100.0)).unwrap();
            let link = snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Button)
                .unwrap();
            assert_eq!(link.name.as_deref(), Some("Page 2"));
            assert!(
                !link.disabled,
                "pagination anchors do not inherit FieldSet disability"
            );
            assert!(link.focusable);
        }
    });
}

#[test]
fn replacing_a_destination_retires_the_url_without_replacing_the_control() {
    with_build_context(|ctx| {
        let mut link = PaginationLink::build(ctx).unwrap();
        let theme = Theme::default();
        let first = ButtonRenderLink::new("#page-1", |_, _| Ok(()));
        let second = ButtonRenderLink::new("#page-2", |_, _| Ok(()));
        let id = link.id();
        let mut native_id = None;
        for (destination, url) in [
            (PaginationDestination::Link(&first), Some("#page-1")),
            (PaginationDestination::Link(&second), Some("#page-2")),
            (PaginationDestination::Placeholder, None),
            (PaginationDestination::Application, None),
        ] {
            link.configure(
                ctx,
                &theme,
                PaginationLinkProps {
                    label: "Page",
                    destination,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
            let snapshot = semantic_snapshot(link.as_mut(), ctx, (200.0, 100.0)).unwrap();
            let node = snapshot
                .nodes
                .iter()
                .find(|node| node.role == SemanticRole::Button)
                .unwrap();
            assert_eq!(link.id(), id);
            assert_eq!(node.id, *native_id.get_or_insert(node.id));
            assert_eq!(node.url.as_deref(), url);
            assert!(node.focusable);
        }
    });
}

#[test]
fn rendered_anchor_keeps_authored_children_and_an_independent_current_page_override() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let active = StateCell::new(true);
        let current = StateCell::new(false);
        let mut page = PaginationLinkRender::<DynChildren>::build(ctx).unwrap();
        let (child, _) = page
            .root
            .root
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("Page 4".to_owned())
                    .automation_id("authored-page-text");
                Ok(())
            })
            .unwrap();
        let target = ButtonRenderLink::new("#4", |_, _| Ok(()));
        for (destination, expected_url) in [
            (PaginationDestination::Link(&target), Some("#4")),
            (PaginationDestination::Placeholder, None),
        ] {
            page.configure(
                ctx,
                &theme,
                PaginationLinkRenderProps {
                    is_active: Some(&active),
                    current_page: Some(&current),
                    destination,
                    size: ButtonSize::Default,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
            for value in [false, true] {
                current.set(value);
                let snapshot = semantic_snapshot(page.as_mut(), ctx, (200.0, 100.0)).unwrap();
                let node = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.role == SemanticRole::Button)
                    .unwrap();
                let caption = snapshot
                    .unique_node_by_automation_id("authored-page-text")
                    .unwrap();
                assert_eq!(caption.name.as_deref(), Some("Page 4"));
                assert_eq!(caption.parent, Some(node.id));
                assert_eq!(node.current_page, Some(value));
                assert_eq!(node.url.as_deref(), expected_url);
                assert!(page.root.root.contains(child));
            }
        }
    });
}

#[test]
fn all_sizes_follow_the_shared_button_recipe_and_ellipsis_is_decorative() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut link = PaginationLink::build(ctx).unwrap();
        let mut ellipsis = PaginationEllipsis::build(ctx).unwrap();
        for style in [Style::Nova, Style::Vega] {
            theme.style.set(style);
            for size in [
                ButtonSize::Xs,
                ButtonSize::Sm,
                ButtonSize::Default,
                ButtonSize::Lg,
                ButtonSize::IconXs,
                ButtonSize::IconSm,
                ButtonSize::Icon,
                ButtonSize::IconLg,
            ] {
                link.configure(
                    ctx,
                    &theme,
                    PaginationLinkProps {
                        label: "8",
                        size,
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )
                .unwrap();
                semantic_snapshot(&mut *link, ctx, (300.0, 80.0)).unwrap();
                let (w, h) = link.root.root.get_size();
                let recipe = style.button(size, theme.tokens.get_val().radius);
                assert_eq!(h, recipe.height);
                if recipe.square {
                    assert_eq!(w, h);
                }
            }
            ellipsis.configure(&theme).unwrap();
            ellipsis.automation_id("decorative");
            let s = semantic_snapshot(&mut *ellipsis, ctx, (200.0, 80.0)).unwrap();
            assert!(s.nodes.is_empty());
            let side = if style == Style::Nova { 32.0 } else { 36.0 };
            assert_eq!(ellipsis.root.get_size(), (side, side));
        }
    });
}
#[test]
fn directional_parts_keep_official_asymmetric_padding_and_compact_labels() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let compact = StateCell::new(false);
        let mut previous = PaginationPrevious::build(ctx).unwrap();
        let mut next = PaginationNext::build(ctx).unwrap();
        previous
            .configure(
                ctx,
                &theme,
                PaginationDirectionProps {
                    compact: Some(&compact),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        next.configure(
            ctx,
            &theme,
            PaginationDirectionProps {
                compact: Some(&compact),
                ..Default::default()
            },
            ButtonEvents::default(),
        )
        .unwrap();
        for (style, height, pw, nw, cw) in [
            (Style::Nova, 32.0, 98.078125, 71.328125, 34.0),
            (Style::Vega, 36.0, 100.078125, 73.328125, 36.0),
        ] {
            theme.style.set(style);
            compact.set(false);
            semantic_snapshot(&mut *previous, ctx, (400.0, 80.0)).unwrap();
            let actual = previous.root.root.root.get_size();
            assert!((actual.0 - pw).abs() < 0.05, "{style:?}: {actual:?}");
            assert_eq!(actual.1, height);
            let s = semantic_snapshot(&mut *next, ctx, (400.0, 80.0)).unwrap();
            assert!(
                s.nodes
                    .iter()
                    .any(|n| n.name.as_deref() == Some("Go to next page"))
            );
            assert!((next.root.root.root.get_size().0 - nw).abs() < 0.05);
            compact.set(true);
            semantic_snapshot(&mut *previous, ctx, (400.0, 80.0)).unwrap();
            semantic_snapshot(&mut *next, ctx, (400.0, 80.0)).unwrap();
            assert_eq!(previous.root.root.root.get_size(), (cw, height));
            assert_eq!(next.root.root.root.get_size(), (cw, height));
            assert!(!previous.root.root.label.is_visible());
        }
    });
}
#[test]
fn invalid_replacement_preserves_the_current_link_and_its_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let active = StateCell::new(true);
        let mut link = PaginationLink::build(ctx).unwrap();
        link.configure(
            ctx,
            &theme,
            PaginationLinkProps {
                label: "Keep",
                is_active: Some(&active),
                ..Default::default()
            },
            ButtonEvents::default(),
        )
        .unwrap();
        assert!(
            link.configure(
                ctx,
                &theme,
                PaginationLinkProps {
                    label: "Lost",
                    leading_icon: Some("<broken"),
                    ..Default::default()
                },
                ButtonEvents::default()
            )
            .is_err()
        );
        active.set(false);
        let s = semantic_snapshot(&mut *link, ctx, (200.0, 80.0)).unwrap();
        let n = s
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Button)
            .unwrap();
        assert_eq!(n.name.as_deref(), Some("Keep"));
        assert_eq!(n.current_page, Some(false));
    });
}
#[test]
fn structural_parts_keep_external_children_and_their_semantic_domains() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut nav = Pagination::build(ctx).unwrap();
        nav.configure(None);
        let snapshot = semantic_snapshot(&mut *nav, ctx, (600.0, 80.0)).unwrap();
        assert!(
            snapshot
                .nodes
                .iter()
                .any(|n| n.role == SemanticRole::Navigation
                    && n.name.as_deref() == Some("pagination"))
        );
        let mut content = PaginationContent::build(ctx).unwrap();
        content.configure(&theme, None);
        let (child, _) = content
            .root
            .handle()
            .push_with::<PaginationItem, _>(|item, _| {
                item.configure();
                item.root.width(px(32.0)).height(px(32.0));
                Ok(())
            })
            .unwrap();
        for style in [Style::Nova, Style::Vega] {
            theme.style.set(style);
            content.configure(&theme, None);
            let snapshot = semantic_snapshot(&mut *content, ctx, (600.0, 80.0)).unwrap();
            assert!(snapshot.nodes.iter().any(|n| n.role == SemanticRole::List));
            assert!(
                snapshot
                    .nodes
                    .iter()
                    .any(|n| n.role == SemanticRole::ListItem)
            );
            assert!(content.root.contains(child));
        }
    });
}

#[component(hierarchy:root {nav})]
struct PaginationHost {
    #[child]
    root: Rect,
    #[child]
    nav: Pagination,
}

#[test]
fn a_constrained_landmark_centers_and_retains_the_callers_layout() {
    with_build_context(|ctx| {
        let mut host = PaginationHost::build(ctx).unwrap();
        host.root.flex_direction(flex_column()).width(px(472.0));
        host.nav.configure(None);
        host.nav.root.height(px(32.0)).automation_id("nav");
        let id = host.nav.id();
        let bounds = |host: &mut PaginationHost, ctx: &mut _| {
            let snapshot = semantic_snapshot(host, ctx, (640.0, 80.0)).unwrap();
            let node = snapshot.unique_node_by_automation_id("nav").unwrap();
            assert_eq!(host.nav.id(), id);
            (node.bounds.x, node.bounds.width)
        };
        assert_eq!(bounds(&mut host, ctx), (0.0, 472.0));
        host.nav.root.width(px(180.0));
        assert_eq!(bounds(&mut host, ctx), (146.0, 180.0));
        host.root.width(px(332.0));
        assert_eq!(bounds(&mut host, ctx), (76.0, 180.0));
        host.nav.root.margin_left(px(12.0));
        host.nav.configure(Some("Search results"));
        assert_eq!(bounds(&mut host, ctx), (12.0, 180.0));
    });
}

#[test]
fn literal_page_labels_collapse_html_spaces_before_measurement_and_naming() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let mut page = PaginationLink::build(ctx).unwrap();
        page.automation_id("page");
        let id = page.id();
        for (source, name, width) in [
            ("  4\t \r\n 5  ", "4 5", 43.375),
            ("4  5", "4 5", 43.375),
            ("4\u{a0}\u{a0}5", "4\u{a0}\u{a0}5", 47.109375),
        ] {
            page.configure(
                ctx,
                &theme,
                PaginationLinkProps {
                    label: source,
                    size: ButtonSize::Default,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
            let snapshot = semantic_snapshot(page.as_mut(), ctx, (300.0, 80.0)).unwrap();
            let node = snapshot.unique_node_by_automation_id("page").unwrap();
            assert_eq!(page.id(), id);
            assert_eq!(node.name.as_deref(), Some(name));
            assert!(
                (node.bounds.width - width).abs() < 0.05,
                "{source:?}: {:?}",
                node.bounds
            );
        }
    });
}

#[test]
fn content_direction_changes_order_without_replacing_items_or_retaining_old_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let rtl = StateCell::new(false);
        let mut content = PaginationContent::build(ctx).unwrap();
        content.configure(&theme, Some(&rtl));
        for (name, width) in [("First", 20.0), ("Second", 30.0)] {
            content
                .root
                .handle()
                .push_with::<PaginationItem, _>(move |item, _| {
                    item.configure();
                    item.root
                        .width(px(width))
                        .height(px(16.0))
                        .accessible_name(name);
                    Ok(())
                })
                .unwrap();
        }
        let mut identities = None;
        for direction in [false, true, false] {
            rtl.set(direction);
            let snapshot = semantic_snapshot(&mut *content, ctx, (200.0, 50.0)).unwrap();
            let first = snapshot
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("First"))
                .unwrap();
            let second = snapshot
                .nodes
                .iter()
                .find(|n| n.name.as_deref() == Some("Second"))
                .unwrap();
            assert_eq!(first.bounds.x > second.bounds.x, direction);
            let ids = (first.id, second.id);
            if let Some(expected) = identities {
                assert_eq!(ids, expected);
            } else {
                identities = Some(ids);
            }
        }
        content.configure(&theme, None);
        rtl.set(true);
        let snapshot = semantic_snapshot(&mut *content, ctx, (200.0, 50.0)).unwrap();
        let first = snapshot
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("First"))
            .unwrap();
        let second = snapshot
            .nodes
            .iter()
            .find(|n| n.name.as_deref() == Some("Second"))
            .unwrap();
        assert!(first.bounds.x < second.bounds.x);
    });
}

#[component(hierarchy:root {previous next})]
struct DirectionalLinks {
    #[child]
    root: Rect,
    #[child]
    previous: PaginationPrevious,
    #[child]
    next: PaginationNext,
}

#[test]
fn blank_directional_labels_keep_the_official_gap_only_when_shown() {
    use gfx_ui_shadcn::gfx_ui::testing::settled_semantic_snapshot;

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut links = DirectionalLinks::build(ctx).unwrap();
        let compact = StateCell::new(false);
        links
            .previous
            .configure(
                ctx,
                &theme,
                PaginationDirectionProps {
                    text: Some(""),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        links
            .next
            .configure_with_logical_sides(
                ctx,
                &theme,
                PaginationDirectionProps {
                    text: Some(" \t\n "),
                    compact: Some(&compact),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        links.previous.automation_id("previous");
        links.next.automation_id("next");
        let ids = (links.previous.id(), links.next.id());
        for (style, height, compact_width) in [(Style::Nova, 32.0, 34.0), (Style::Vega, 36.0, 36.0)]
        {
            theme.style.set(style);
            for (window_width, force_compact) in [
                (720.0, false),
                (639.0, false),
                (640.0, true),
                (720.0, false),
            ] {
                compact.set(force_compact);
                let snapshot =
                    settled_semantic_snapshot(links.as_mut(), ctx, (window_width, 120.0)).unwrap();
                let previous = snapshot.unique_node_by_automation_id("previous").unwrap();
                let next = snapshot.unique_node_by_automation_id("next").unwrap();
                for (node, expected_compact, name) in [
                    (previous, window_width < 640.0, "Go to previous page"),
                    (next, force_compact, "Go to next page"),
                ] {
                    let expected_width = compact_width + if expected_compact { 0.0 } else { 6.0 };
                    assert_eq!(
                        (node.bounds.width, node.bounds.height),
                        (expected_width, height),
                        "{style:?} at {window_width}px for {name}",
                    );
                    assert_eq!(node.name.as_deref(), Some(name));
                    assert!(node.focusable);
                }
                assert_eq!((links.previous.id(), links.next.id()), ids);
            }
        }
    });
}

#[test]
fn layout_direction_reverses_real_link_contents_without_reordering_native_owners() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut host = LayoutDirectionProvider::<DirectionalLinks>::build(ctx).unwrap();
        let flow = StateCell::new(LayoutDirection::Ltr);
        host.configure(ctx, &flow).unwrap();
        let theme = Theme::default();
        let compact = StateCell::new(false);
        host.root
            .previous
            .configure(
                ctx,
                &theme,
                PaginationDirectionProps {
                    compact: Some(&compact),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();
        host.root
            .next
            .configure(
                ctx,
                &theme,
                PaginationDirectionProps {
                    compact: Some(&compact),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )
            .unwrap();

        let identities = (host.root.previous.id(), host.root.next.id());
        for direction in [
            LayoutDirection::Ltr,
            LayoutDirection::Rtl,
            LayoutDirection::Ltr,
        ] {
            flow.set(direction);
            semantic_snapshot(host.as_mut(), ctx, (720.0, 120.0)).unwrap();
            let previous = &host.root.previous.root.root;
            let next = &host.root.next.root.root;
            let previous_icon_x = previous.leading.get_base().world_bounds().x0;
            let previous_text_x = previous.label.get_base().world_bounds().x0;
            let next_icon_x = next.trailing.get_base().world_bounds().x0;
            let next_text_x = next.label.get_base().world_bounds().x0;
            assert_eq!(
                previous_icon_x > previous_text_x,
                direction == LayoutDirection::Rtl
            );
            assert_eq!(next_icon_x < next_text_x, direction == LayoutDirection::Rtl);
            assert_eq!((host.root.previous.id(), host.root.next.id()), identities);
        }
    });
}
