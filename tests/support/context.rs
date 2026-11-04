//! Match the component examples' explicit font-resource setup in semantic layout tests.
use gfx_ui_shadcn::{gfx_ui::build::BuildContext, theme::FONT_INTER};
pub fn with_fonts<R>(test: impl FnOnce(&mut BuildContext<'_>) -> R) -> R {
    gfx_ui_shadcn::gfx_ui::testing::with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        test(ctx)
    })
}
