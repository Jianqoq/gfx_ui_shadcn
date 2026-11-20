//! Source prose decoration and native auto-focus paint, separate from routing/input policy.
use super::TextLink;
use crate::theme::{Theme, alpha};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::{TextStyle, TextUnderline},
};
impl TextLink {
    pub(super) fn initialize_skin(&mut self) {
        self.ring
            .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
        self.root
            .color(Color::TRANSPARENT)
            .min_width(px(0.0))
            .flex_direction(flex_row());
        // The source auto outline paints a device-fitted 2px stroke around its 1px offset
        // path. Fit only the focus cue: the link's layout and Text stay fractional.
        self.ring
            .pixel_snap(true)
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(-2.0))
            .inset_right(px(-2.0))
            .inset_top(px(-2.0))
            .inset_bottom(px(-2.0))
            .border_widths(BorderWidths::all(2.0))
            .border_radius(BorderRadius::all(4.0))
            .visible(false)
            .exclude_from_semantics();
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
        self.ring.visible(
            &self
                .bindings
                .cell([state.dependency(), external.dependency()], move || {
                    actionable && state.get_val().focused && !external.get_val()
                }),
        );
        let tokens = theme.tokens.clone();
        self.ring
            .border_color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().ring, 0.5))
            }));
        Ok(())
    }
}
