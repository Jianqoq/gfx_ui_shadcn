use crate::{
    bindings::Bindings,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Rect,
    props::{BorderRadius, RectShadow, RectShadowLayer},
};
pub(super) fn apply(
    ctx: &mut BuildContext,
    popup: &mut Rect,
    b: &Bindings,
    theme: &Theme,
) -> gfx_ui::errors::Result<()> {
    let t = theme.tokens.clone();
    popup.color(b.value([t.dependency()], move || Brush::Solid(t.get_val().popover)));
    let t = theme.tokens.clone();
    let style = theme.style.clone();
    popup.border_radius(&b.cell([t.dependency(), style.dependency()], move || {
        BorderRadius::all(
            t.get_val().radius
                * if style.get_val() == crate::style::Style::Nova {
                    1.
                } else {
                    0.8
                },
        )
    }));
    let t = theme.tokens.clone();
    popup.shadows(b.value([t.dependency()], move || {
        vec![
            RectShadowLayer::new(
                RectShadow::new(0., 0., 0.).outer().spread(1.),
                alpha(t.get_val().foreground, 0.1),
            ),
            RectShadowLayer::new(
                RectShadow::new(0., 4., 3.).outer().spread(-1.),
                Color::rgba(0, 0, 0, 0.1),
            ),
            RectShadowLayer::new(
                RectShadow::new(0., 2., 2.).outer().spread(-2.),
                Color::rgba(0, 0, 0, 0.1),
            ),
        ]
    }));
    ctx.provide_text_style(
        popup.id(),
        theme.tokens.map_state(|t| gfx_ui::text::TextStyle {
            family: Some(crate::theme::FONT_FAMILY),
            color: Some(Brush::Solid(t.popover_foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}
