//! Source dimensions and paint are independent of tab membership and event transactions.
mod shadow;
use super::Surface;
use crate::{
    bindings::Bindings,
    motion,
    style::{ControlColors, Interaction, Style},
    tabs::{TabsOrientation, TabsVariant},
    theme::{Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::{TextStyle, TextWeight},
    var::StateCell,
};
pub(super) struct Inputs {
    pub selected: StateCell<bool>,
    pub disabled: StateCell<bool>,
    pub orientation: StateCell<TabsOrientation>,
    pub variant: StateCell<TabsVariant>,
    pub interaction: StateCell<Interaction>,
}
pub(super) fn bind<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    ctx: &mut BuildContext,
    surface: &mut Surface<W>,
    scope: &Bindings,
    theme: &Theme,
    inputs: Inputs,
) -> gfx_ui::errors::Result<()> {
    let orientation = inputs.orientation.clone();
    let style = theme.style.clone();
    let o = orientation.clone();
    surface
        .root
        .height(&scope.cell([style.dependency(), o.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(match (style.get_val(), o.get_val()) {
                (Style::Nova, TabsOrientation::Horizontal) => 25.0,
                (Style::Vega, TabsOrientation::Horizontal) => 29.0,
                (Style::Nova, TabsOrientation::Vertical) => 26.0,
                (Style::Vega, TabsOrientation::Vertical) => 30.0,
            })
        }));
    let o = orientation.clone();
    surface.root.width(&scope.cell([o.dependency()], move || {
        if o.get_val() == TabsOrientation::Vertical {
            gfx_ui::lib::taffy::Dimension::percent(1.0)
        } else {
            gfx_ui::lib::taffy::Dimension::auto()
        }
    }));
    let style = theme.style.clone();
    let pad = scope.cell([style.dependency()], move || {
        gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
            6.0
        } else {
            8.0
        })
    });
    let style = theme.style.clone();
    let py = scope.cell([style.dependency()], move || {
        gfx_ui::lib::taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
            2.0
        } else {
            4.0
        })
    });
    surface
        .surface
        .width(pct(100.0))
        .height(pct(100.0))
        .flex_grow(1.0)
        .flex_direction(flex_row())
        .align_items(align_center())
        .gap(px(6.0))
        .pad_2sides(&py, &pad)
        .border_widths(BorderWidths::all(1.0));
    let o = orientation.clone();
    surface
        .surface
        .justify_content(&scope.cell([o.dependency()], move || {
            if o.get_val() == TabsOrientation::Vertical {
                gfx_ui::lib::taffy::JustifyContent::FLEX_START
            } else {
                justify_center()
            }
        }));
    let tokens = theme.tokens.clone();
    let radius = scope.cell([tokens.dependency()], move || {
        BorderRadius::all(tokens.get_val().radius * 0.8)
    });
    surface.surface.border_radius(&radius);
    surface.root.border_radius(&radius);
    let tokens = theme.tokens.clone();
    let selected = inputs.selected.clone();
    let interaction = inputs.interaction.clone();
    let variant = inputs.variant.clone();
    let target = scope.cell(
        [
            tokens.dependency(),
            selected.dependency(),
            interaction.dependency(),
            variant.dependency(),
        ],
        move || {
            let t = tokens.get_val();
            let active = selected.get_val();
            let i = interaction.get_val();
            let line = variant.get_val() == TabsVariant::Line;
            let dark = t.mode == Mode::Dark;
            ControlColors {
                background: if active && !line {
                    if dark {
                        alpha(t.input, 0.3)
                    } else {
                        t.background
                    }
                } else {
                    Color::TRANSPARENT
                },
                foreground: if active || i.hovered {
                    t.foreground
                } else if dark {
                    t.muted_foreground
                } else {
                    alpha(t.foreground, 0.6)
                },
                border: if active && dark {
                    if line { Color::TRANSPARENT } else { t.input }
                } else if i.focused {
                    t.ring
                } else {
                    Color::TRANSPARENT
                },
                ring: if i.focused {
                    alpha(t.ring, 0.5)
                } else {
                    Color::TRANSPARENT
                },
            }
        },
    );
    let colors = motion::bind(ctx, surface.id(), scope, target.as_state(), &theme.motion);
    let c = colors.clone();
    surface
        .surface
        .color(scope.value([c.dependency()], move || {
            Brush::Solid(c.get_val().background)
        }));
    let c = colors.clone();
    surface
        .surface
        .border_color(scope.value([c.dependency()], move || Brush::Solid(c.get_val().border)));
    let c = colors.clone();
    ctx.provide_default_text_style(
        surface.id(),
        scope.value([c.dependency()], move || TextStyle {
            color: Some(Brush::Solid(c.get_val().foreground)),
            font_size: Some(14.0),
            line_height: Some(20.0.into()),
            weight: Some(TextWeight(500)),
            ..Default::default()
        }),
    )?;
    let disabled = inputs.disabled.clone();
    let opacity = scope.cell([disabled.dependency()], move || {
        if disabled.get_val() { 0.5 } else { 1.0 }
    });
    surface.surface.opacity(&opacity);
    surface
        .ring
        .position(absolute())
        .inset_left(px(-3.0))
        .inset_right(px(-3.0))
        .inset_top(px(-3.0))
        .inset_bottom(px(-3.0))
        .border_widths(BorderWidths::all(3.0))
        .border_radius(&radius)
        .exclude_from_semantics();
    let c = colors.clone();
    let disabled = inputs.disabled.clone();
    surface.ring.border_color(
        scope.value([c.dependency(), disabled.dependency()], move || {
            Brush::Solid(alpha(
                c.get_val().ring,
                if disabled.get_val() { 0.5 } else { 1.0 },
            ))
        }),
    );
    let o = orientation.clone();
    surface
        .line
        .position(absolute())
        .inset_left(&scope.cell([o.dependency()], move || {
            if o.get_val() == TabsOrientation::Horizontal {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(0.0)
            } else {
                gfx_ui::lib::taffy::LengthPercentageAuto::auto()
            }
        }));
    let o = orientation.clone();
    surface
        .line
        .inset_top(&scope.cell([o.dependency()], move || {
            if o.get_val() == TabsOrientation::Vertical {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(0.0)
            } else {
                gfx_ui::lib::taffy::LengthPercentageAuto::auto()
            }
        }));
    let o = orientation.clone();
    surface
        .line
        .inset_right(&scope.cell([o.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentageAuto::length(
                if o.get_val() == TabsOrientation::Vertical {
                    -4.0
                } else {
                    0.0
                },
            )
        }));
    let o = orientation.clone();
    surface
        .line
        .inset_bottom(&scope.cell([o.dependency()], move || {
            gfx_ui::lib::taffy::LengthPercentageAuto::length(
                if o.get_val() == TabsOrientation::Horizontal {
                    -5.0
                } else {
                    0.0
                },
            )
        }));
    let o = orientation.clone();
    surface.line.width(&scope.cell([o.dependency()], move || {
        if o.get_val() == TabsOrientation::Vertical {
            gfx_ui::lib::taffy::Dimension::length(2.0)
        } else {
            gfx_ui::lib::taffy::Dimension::auto()
        }
    }));
    let o = orientation.clone();
    surface.line.height(&scope.cell([o.dependency()], move || {
        if o.get_val() == TabsOrientation::Horizontal {
            gfx_ui::lib::taffy::Dimension::length(2.0)
        } else {
            gfx_ui::lib::taffy::Dimension::auto()
        }
    }));
    let tokens = theme.tokens.clone();
    surface
        .line
        .color(scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().foreground)
        }))
        .exclude_from_semantics();
    let selected = inputs.selected.clone();
    let variant = inputs.variant.clone();
    let disabled = inputs.disabled.clone();
    let line = scope.cell(
        [
            selected.dependency(),
            variant.dependency(),
            disabled.dependency(),
        ],
        move || {
            if selected.get_val() && variant.get_val() == TabsVariant::Line {
                if disabled.get_val() { 0.5 } else { 1.0 }
            } else {
                0.0
            }
        },
    );
    let line = motion::bind(ctx, surface.id(), scope, line.as_state(), &theme.motion);
    surface.line.opacity(&line);

    shadow::bind(
        ctx,
        surface.id(),
        scope,
        surface.surface.as_mut(),
        &inputs.selected,
        &inputs.variant,
        &theme.motion,
    );
    Ok(())
}
