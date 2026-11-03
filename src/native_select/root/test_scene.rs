//! Shared actual retained select parts for viewport and popup regressions.
use super::*;
#[component(hierarchy:root {a b c})]
pub(super) struct Rows {
    #[child]
    pub root: Rect,
    #[child]
    pub a: crate::native_select::NativeSelectOption,
    #[child]
    pub b: crate::native_select::NativeSelectOption,
    #[child]
    pub c: crate::native_select::NativeSelectOption,
}
#[component(hierarchy:root {select})]
pub(super) struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub select: NativeSelect<Rows>,
}
pub(super) fn setup(ctx: &mut BuildContext, state: &NativeSelectState) -> Box<Scene> {
    ctx.font_system
        .db_mut()
        .load_font_data(crate::theme::FONT_INTER.to_vec());
    let mut scene = Scene::build(ctx).unwrap();
    scene
        .root
        .width(pct(100.))
        .height(pct(100.))
        .align_items(align_start());
    let theme = Theme::default();
    theme.provide_text_style(ctx, scene.id()).unwrap();
    scene
        .select
        .configure(
            ctx,
            &theme,
            state,
            NativeSelectProps::default(),
            NativeSelectEvents::default(),
        )
        .unwrap();
    let context = scene.select.context();
    let rows = scene.select.body_mut();
    for (part, value, text) in [
        (&mut rows.a, "a", "Apple"),
        (&mut rows.b, "b", "Banana"),
        (&mut rows.c, "c", "Cherry"),
    ] {
        part.configure(
            ctx,
            &context,
            crate::native_select::NativeSelectOptionProps::new(value, text),
        )
        .unwrap();
    }
    scene
}
