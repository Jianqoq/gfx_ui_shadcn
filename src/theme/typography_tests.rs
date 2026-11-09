use super::*;
use gfx_ui::{
    lib::cosmic_text::{FontSystem, fontdb::Database},
    text::Family,
};
fn fonts(names: &[&str]) -> FontSystem {
    // Controlled names test availability/order policy, not glyph identity. Real Windows
    // glyph selection is covered by kbd_ui_font and the source/native captures.
    let mut seed = Database::new();
    seed.load_font_data(super::super::FONT_INTER.to_vec());
    let face = seed.faces().next().unwrap().clone();
    let mut db = Database::new();
    for name in names {
        let mut alias = face.clone();
        alias.families = vec![(name.to_string(), face.families[0].1)];
        db.push_face_info(alias);
    }
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}
#[test]
fn mono_stack_uses_source_order_not_database_enumeration() {
    for names in [
        ["Courier New", "Consolas", "Menlo"],
        ["Menlo", "Consolas", "Courier New"],
    ] {
        let fonts = fonts(&names);
        assert_eq!(ui_monospace_family(&fonts), Family::Name("Menlo"));
    }
    let fonts = fonts(&["Courier New", "Consolas"]);
    assert_eq!(ui_monospace_family(&fonts), Family::Name("Consolas"));
}
#[test]
fn unavailable_named_mono_faces_keep_the_real_generic_fallback() {
    for names in [vec![], vec!["Only embedded face"]] {
        let mut fonts = fonts(&names);
        fonts.db_mut().set_monospace_family("Only embedded face");
        assert_eq!(ui_monospace_family(&fonts), Family::Monospace);
    }
}

#[test]
fn explicit_window_theme_is_live_and_independent_of_local_surface_themes() {
    use gfx_ui::{
        Brush, build::Widget, elements::Rect, testing::with_build_context, text::TextStyleScope,
    };
    with_build_context(|ctx| {
        let body = Theme::default();
        let local = Theme::new(super::super::Mode::Dark, crate::style::Style::Nova);
        let owner = Rect::build(ctx).unwrap();
        let popup = Rect::build(ctx).unwrap();
        ctx.tree.add_child(owner.id(), popup.id()).unwrap();
        body.provide_window_text_style(ctx).unwrap();
        local.provide_text_style(ctx, owner.id()).unwrap();
        ctx.set_text_style_inheritance(popup.as_ref(), gfx_ui::text::TextStyleInheritance::Window)
            .unwrap();
        let root = ctx
            .text_style_reader(popup.id(), TextStyleScope::Ancestors)
            .unwrap();
        let surface = ctx
            .text_style_reader(owner.id(), TextStyleScope::SelfAndAncestors)
            .unwrap();
        assert_eq!(
            root.source().get_ref().family,
            Some(super::super::FONT_FAMILY)
        );
        assert_eq!(
            root.source().get_ref().color,
            Some(Brush::Solid(body.tokens.get_val().foreground))
        );
        assert_eq!(
            surface.source().get_ref().color,
            Some(Brush::Solid(local.tokens.get_val().foreground))
        );
        local.set_mode(super::super::Mode::Light);
        root.prepare(ctx).unwrap();
        surface.prepare(ctx).unwrap();
        assert_eq!(
            root.source().get_ref().color,
            Some(Brush::Solid(body.tokens.get_val().foreground))
        );
        body.set_mode(super::super::Mode::Dark);
        root.prepare(ctx).unwrap();
        surface.prepare(ctx).unwrap();
        assert_eq!(
            root.source().get_ref().color,
            Some(Brush::Solid(body.tokens.get_val().foreground))
        );
        assert_eq!(
            surface.source().get_ref().color,
            Some(Brush::Solid(local.tokens.get_val().foreground))
        );
    });
}
