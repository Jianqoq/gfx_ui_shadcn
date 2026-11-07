use crate::{
    bindings::Bindings,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow, RectShadowLayer},
    var::StateCell,
};
pub(super) fn apply(
    ctx: &mut BuildContext,
    popup: &mut Rect,
    focus_outline: &mut Rect,
    b: &Bindings,
    theme: &Theme,
    focus_visible: &StateCell<bool>,
) -> gfx_ui::errors::Result<()> {
    let t = theme.tokens.clone();
    popup.color(b.value([t.dependency()], move || Brush::Solid(t.get_val().popover)));
    let t = theme.tokens.clone();
    let style = theme.style.clone();
    let radius = b.cell([t.dependency(), style.dependency()], move || {
        BorderRadius::all(
            t.get_val().radius
                * if style.get_val() == crate::style::Style::Nova {
                    1.
                } else {
                    0.8
                },
        )
    });
    popup.border_radius(&radius);
    focus_outline
        .border_radius(&radius)
        .color(Color::TRANSPARENT)
        .position(absolute())
        .inset_left(px(0.))
        .inset_top(px(0.))
        .width(pct(100.))
        .height(pct(100.))
        .border_widths(BorderWidths::all(1.))
        .visible(focus_visible);
    let t = theme.tokens.clone();
    focus_outline.border_color(b.value([t.dependency()], move || {
        Brush::Solid(alpha(t.get_val().ring, 0.5))
    }));
    let t = theme.tokens.clone();
    let focus = focus_visible.clone();
    popup.shadows(b.value([t.dependency(), focus.dependency()], move || {
        let outline = if focus.get_val() {
            alpha(t.get_val().ring, 0.5)
        } else {
            alpha(t.get_val().foreground, 0.1)
        };
        // The source auto outline straddles the edge. Replace the outer ring here;
        // a nonparticipating overlay paints its inner pixel without consuming layout space.
        vec![
            RectShadowLayer::new(RectShadow::new(0., 0., 0.).outer().spread(1.), outline),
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
    ctx.provide_default_text_style(
        popup.id(),
        theme.tokens.map_state(|t| gfx_ui::text::TextStyle {
            family: Some(crate::theme::FONT_FAMILY),
            color: Some(Brush::Solid(t.popover_foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}
