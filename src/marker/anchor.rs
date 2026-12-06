//! The authored source anchor owns its decoration independently of role and activation.
use crate::interaction::HoverObservers;
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    text::{TextColorReading, TextColorScope, TextUnderline, TextUnderlinePaint},
    var::StateCell,
};

#[derive(Default)]
pub(super) struct Anchor {
    hover: HoverObservers,
    color: Option<TextColorReading>,
    paint: StateCell<Option<TextUnderlinePaint>>,
}

impl Anchor {
    pub fn hovered(&self) -> StateCell<bool> {
        self.hover.hovered.clone()
    }

    pub fn prepare(
        &mut self,
        ctx: &mut BuildContext,
        root: &mut impl Widget,
        anchor: bool,
    ) -> gfx_ui::errors::Result<()> {
        let owner = root.id();
        if !anchor {
            if self.color.take().is_some() {
                ctx.provide_text_underline(owner, None)?;
                self.paint.set_if_changed(None);
            }
            return Ok(());
        }

        self.hover.prepare(ctx, root);
        if self.color.is_none() {
            let color = ctx.text_color_reader(owner, TextColorScope::SelfAndAncestors)?;
            ctx.provide_text_underline(owner, &self.paint)?;
            self.color = Some(color);
        }
        let color = self.color.as_ref().unwrap();
        color.prepare(ctx)?;
        // CSS propagates the originating ink. A differently colored child only changes
        // its own glyphs, and out-of-flow children use the renderer's decoration boundary.
        self.paint
            .set_if_changed(match color.source().get_ref().as_ref() {
                Some(Brush::Solid(color)) => Some(TextUnderlinePaint {
                    underline: TextUnderline::new(3., 1.).expect("valid Marker decoration"),
                    color: *color,
                }),
                _ => None,
            });
        Ok(())
    }

    #[cfg(test)]
    pub fn paint(&self) -> Option<TextUnderlinePaint> {
        self.paint.get_val()
    }
}
