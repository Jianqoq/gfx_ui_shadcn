//! Independent source oracle against the retained fixture used in actual native windows.
#[path = "../examples/support/card_portal_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use fixture::Host;
use gfx_ui_shadcn::{
    card::{CardSize, CardSpacing},
    gfx_ui::{build::Widget, testing::with_build_context},
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
#[test]
fn card_portals_use_physical_source_ancestry_for_slots_spacing_and_small_titles() {
    let oracle: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/card-portal-browser.json")).unwrap();
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let theme = Theme::new(mode, style);
                let mut host = Host::build(ctx).unwrap();
                host.configure(ctx, &theme).unwrap();
                let profile = oracle
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| {
                        p["style"] == if style == Style::Nova { "nova" } else { "vega" }
                            && p["mode"] == if mode == Mode::Light { "light" } else { "dark" }
                    })
                    .unwrap();
                let identity = (
                    host.card.id(),
                    host.portal.id(),
                    host.portal.content.inner.id(),
                );
                for phase in profile["states"].as_array().unwrap() {
                    match phase["phase"].as_str().unwrap() {
                        "small" => host.size.set(CardSize::Sm),
                        "spacing" => host.spacing.set(CardSpacing::pixels(32.).unwrap()),
                        _ => {}
                    }
                    let snapshot = frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
                    assert_eq!(
                        identity,
                        (
                            host.card.id(),
                            host.portal.id(),
                            host.portal.content.inner.id()
                        )
                    );
                    assert_eq!(
                        host.portal.content.footer.resolved_spacing().get_val(),
                        0.,
                        "a standalone Portal Footer inherited its logical Card's CSS spacing"
                    );
                    assert_eq!(
                        host.portal.content.caption.get_font_size(),
                        16.,
                        "a Portal Title inherited the logical Card's small-size selector"
                    );
                    assert_eq!(
                        host.portal.content.inner_caption.get_font_size(),
                        16.,
                        "an inner Portal Card inherited the outer logical Card's small-size selector"
                    );
                    for id in ["card", "header", "content"] {
                        let actual = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                        let expected = &phase["rows"][id]["box"];
                        for (key, value) in [
                            ("x", actual.x),
                            ("y", actual.y),
                            ("width", actual.width),
                            ("height", actual.height),
                        ] {
                            assert!(
                                (f64::from(value) - expected[key].as_f64().unwrap()).abs() < 0.04,
                                "{style:?}/{mode:?}/{} {id}.{key}: {value} != {}",
                                phase["phase"],
                                expected[key]
                            );
                        }
                    }
                }
            });
        }
    }
}
