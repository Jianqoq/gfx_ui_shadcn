//! Source prose decoration and native auto-focus paint, separate from routing/input policy.
use super::TextLink;
use crate::theme::Theme;
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    prelude::*,
    text::{TextStyle, TextUnderline},
};
impl TextLink {
    pub(super) fn initialize_skin(&mut self) {
        self.root
            .color(Color::TRANSPARENT)
            .min_width(px(0.0))
            .flex_direction(flex_row());
    }
    pub(super) fn bind_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        actionable: bool,
    ) -> gfx_ui::errors::Result<()> {
        let recipe = self.recipe.clone();
        self.label
            .underline(&self.bindings.cell([recipe.dependency()], move || {
                recipe.get_val().map(|recipe| {
                    TextUnderline::new(recipe.offset(), 1.).expect("source offsets are finite")
                })
            }));
        let state = self.control.state.clone();
        let tokens = theme.tokens.clone();
        let recipe = self.recipe.clone();
        ctx.provide_default_text_style(
            self.id(),
            self.bindings.value(
                [state.dependency(), tokens.dependency(), recipe.dependency()],
                move || TextStyle {
                    color: recipe
                        .get_val()
                        .filter(|_| state.get_val().hovered)
                        .map(|recipe| {
                            Brush::Solid(if recipe.primary_hover() {
                                tokens.get_val().primary
                            } else {
                                tokens.get_val().foreground
                            })
                        }),
                    ..Default::default()
                },
            ),
        )?;
        let state = self.control.state.clone();
        let external = self.external_outline.clone();
        let visible = self
            .bindings
            .cell([state.dependency(), external.dependency()], move || {
                actionable && state.get_val().focused && !external.get_val()
            });
        self.ring
            .configure(theme, self.geometry.as_ref().unwrap().clone(), &visible);
        Ok(())
    }
}
