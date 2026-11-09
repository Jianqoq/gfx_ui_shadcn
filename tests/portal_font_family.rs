//! Compare a live inherited family replacement with identical fresh text.
#![cfg(target_os = "windows")]
#[path = "../examples/support/card_portal_fixture.rs"]
mod fixture;
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        testing::with_build_context,
        text::{Family, TextStyle, TextWeight},
        var::State,
    },
    theme::{FONT_INTER, Theme},
};
fn measure(changed: bool) -> f32 {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.font_system
            .db_mut()
            .load_font_file("C:/Windows/Fonts/consola.ttf")
            .unwrap();
        ctx.font_system
            .db_mut()
            .load_font_file("C:/Windows/Fonts/consolab.ttf")
            .unwrap();
        let mut host = fixture::Host::build(ctx).unwrap();
        host.configure(ctx, &Theme::default()).unwrap();
        host.portal.content.footer_text.automation_id("family-text");
        let family = State::new(TextStyle {
            font_size: Some(22.),
            family: Some(Family::Name(if changed { "Inter" } else { "Consolas" })),
            weight: Some(TextWeight::SEMIBOLD),
            ..Default::default()
        });
        ctx.provide_text_style(host.portal.content.footer.id(), &family)
            .unwrap();
        if changed {
            frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
            family.update(|s| s.family = Some(Family::Name("Consolas")));
        }
        let snapshot = frames::idle(host.as_mut(), ctx, (900., 600.)).unwrap();
        let buffer = host.portal.content.footer_text.get_buffer();
        let glyph = buffer
            .layout_runs()
            .next()
            .unwrap()
            .glyphs
            .first()
            .unwrap()
            .clone();
        assert!(
            ctx.font_system
                .db()
                .face(glyph.font_id)
                .unwrap()
                .families
                .iter()
                .any(|(family, _)| family == "Consolas"),
            "named Consolas fell back to another family at an unavailable weight"
        );
        snapshot
            .unique_node_by_automation_id("family-text")
            .unwrap()
            .bounds
            .width
    })
}
#[test]
fn inherited_family_replacement_matches_fresh_shaping() {
    let fresh = measure(false);
    let replaced = measure(true);
    assert!(
        (fresh - replaced).abs() < 0.01,
        "fresh Consolas {fresh}, live replacement {replaced}"
    );
}
