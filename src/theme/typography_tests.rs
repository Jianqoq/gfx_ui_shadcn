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
