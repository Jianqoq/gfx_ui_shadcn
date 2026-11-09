//! Real Portal text inherits the physical body, not its logical Card owner.
use gfx_ui_shadcn::gfx_ui::layout::StyleExt;
#[path = "../examples/support/card_portal_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context, text::TextStyle},
    theme::{FONT_INTER, Theme},
};
#[test]
fn portal_footer_does_not_inherit_its_logical_cards_font_size() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut host = fixture::Host::build(ctx).unwrap();
        host.configure(ctx, &Theme::default()).unwrap();
        ctx.provide_text_style(
            host.card.id(),
            TextStyle {
                font_size: Some(24.),
                ..Default::default()
            },
        )
        .unwrap();
        frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
        assert_eq!(
            host.portal.content.footer_text.get_font_size(),
            14.,
            "Portal Footer inherited the logical Card instead of the physical body"
        );
    });
}

#[test]
fn css_hidden_logical_owner_does_not_hide_a_physically_separate_portal() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut host = fixture::Host::build(ctx).unwrap();
        host.configure(ctx, &Theme::default()).unwrap();
        let before = frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
        let footer = before
            .unique_node_by_automation_id("floating-footer")
            .unwrap()
            .bounds;
        assert!(footer.height > 0.);
        host.card
            .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::None);
        let after = frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
        let actual = after
            .nodes
            .iter()
            .find(|node| node.automation_id.as_deref() == Some("floating-footer"));
        assert!(
            actual.is_some_and(|node| node.bounds.height > 0.),
            "CSS hiding a logical owner hid its document-body Portal"
        );
    });
}

use gfx_ui_shadcn::{dialog::DialogPortal, gfx_ui};
#[gfx_ui::macros::component(hierarchy:root { owner { portal } })]
struct PortalHost {
    #[child]
    root: gfx_ui::elements::Rect,
    #[child]
    #[view_transform]
    owner: gfx_ui::elements::Rect,
    #[child]
    portal: DialogPortal<gfx_ui::elements::Rect>,
}
#[test]
fn public_dialog_portal_escapes_owner_coordinates_and_tracks_its_viewport() {
    use gfx_ui::{hit_test::result::BoxHitTestResult, lib::peniko::kurbo::Affine, prelude::*};
    with_build_context(|ctx| {
        let mut host = PortalHost::build(ctx).unwrap();
        host.root.width(pct(100.)).height(pct(100.));
        host.owner
            .position(absolute())
            .inset_left(px(35.))
            .inset_top(px(45.))
            .width(px(80.))
            .height(px(60.))
            .clip_children(true);
        host.portal.content.automation_id("source-portal-body");
        let viewport = gfx_ui::var::StateCell::new((300., 200.));
        host.portal.configure_viewport(Some(&viewport));
        for (display, transform) in [
            (gfx_ui::lib::taffy::Display::Flex, Affine::IDENTITY),
            (
                gfx_ui::lib::taffy::Display::Flex,
                Affine::rotate(0.4) * Affine::scale(1.5),
            ),
            (gfx_ui::lib::taffy::Display::Flex, Affine::scale(0.)),
            (gfx_ui::lib::taffy::Display::None, Affine::rotate(0.4)),
        ] {
            host.owner.display(display).translate(transform);
            let snapshot = frames::idle(host.as_mut(), ctx, viewport.get_val()).unwrap();
            let bounds = snapshot
                .unique_node_by_automation_id("source-portal-body")
                .unwrap()
                .bounds;
            assert_eq!(
                (bounds.x, bounds.y, bounds.width, bounds.height),
                (0., 0., 300., 200.)
            );
            assert!(
                host.hit_test_portals(&mut BoxHitTestResult::default(), (100., 100.))
                    .unwrap()
            );
        }
        viewport.set((460., 320.));
        let snapshot = frames::idle(host.as_mut(), ctx, viewport.get_val()).unwrap();
        let bounds = snapshot
            .unique_node_by_automation_id("source-portal-body")
            .unwrap()
            .bounds;
        assert_eq!(
            (bounds.x, bounds.y, bounds.width, bounds.height),
            (0., 0., 460., 320.)
        );
        host.owner.visible(false);
        let snapshot = frames::idle(host.as_mut(), ctx, viewport.get_val()).unwrap();
        assert!(
            !snapshot
                .nodes
                .iter()
                .any(
                    |node| node.automation_id.as_deref() == Some("source-portal-body")
                        && node.bounds.height > 0.
                )
        );
        assert!(
            !host
                .hit_test_portals(&mut BoxHitTestResult::default(), (100., 100.))
                .unwrap()
        );
    });
}
