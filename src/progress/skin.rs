use super::part::{Kind, Part};
use crate::{bindings::Bindings, style::Style, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{self, Dimension, LengthPercentageAuto},
    prelude::*,
    props::BorderRadius,
    text::{FontFeatures, TextAlignDirection, TextLineHeight, TextStyle, TextWeight},
};
pub(super) fn initialize(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    kind: Kind,
) -> gfx_ui::errors::Result<()> {
    root.group_opacity(true);
    let theme = &part.theme;
    border(root, &part.defaults, theme);
    let flow = part.flow.source();
    root.layout_direction(&part.defaults.cell([flow.dependency()], {
        let flow = flow.clone();
        move || flow.get_val().unwrap_or_default()
    }));
    match kind {
        Kind::Root => unreachable!(),
        Kind::Label => {
            root.display(taffy::Display::Block)
                .semantic_role(gfx_ui::semantics::SemanticRole::Label);
            // The root references this native Label. Ordinary Text children have no
            // semantic node unless the intended name source opts into descendant text.
            root.semantics_handle().set_name_from_descendant_text(true);
            ctx.provide_default_text_style(
                root.id(),
                part.defaults.value([flow.dependency()], move || TextStyle {
                    font_size: Some(14.),
                    line_height: Some(TextLineHeight::Multiple(20. / 14.)),
                    weight: Some(TextWeight::MEDIUM),
                    align_direction: Some(direction(flow.get_val())),
                    ..Default::default()
                }),
            )?;
        }
        Kind::Value => {
            root.display(taffy::Display::Block)
                .margin_left(LengthPercentageAuto::auto());
            let tokens = theme.tokens.clone();
            ctx.provide_default_text_style(
                root.id(),
                part.defaults
                    .value([tokens.dependency(), flow.dependency()], move || {
                        TextStyle {
                            font_size: Some(14.),
                            line_height: Some(TextLineHeight::Multiple(20. / 14.)),
                            color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                            font_features: Some(FontFeatures::tabular_numbers()),
                            align_direction: Some(direction(flow.get_val())),
                            ..Default::default()
                        }
                    }),
            )?;
        }
        Kind::Track => {
            let style = theme.style.clone();
            root.display(flex())
                .position(relative())
                .width(pct(100.))
                .align_items(align_center())
                .overflow_x(taffy::Overflow::Hidden)
                .overflow_y(taffy::Overflow::Hidden)
                .height(&part.defaults.cell([style.dependency()], move || {
                    Dimension::length(if style.get_val() == Style::Nova {
                        4.
                    } else {
                        6.
                    })
                }));
            root.clip_children(true);
            root.surface_mut().border_radius(BorderRadius::all(9999.));
            let tokens = theme.tokens.clone();
            root.surface_mut()
                .color(part.defaults.value([tokens.dependency()], move || {
                    Brush::Solid(tokens.get_val().muted)
                }));
        }
        Kind::Indicator => {
            root.surface_mut().style_transition(
                ctx,
                Some(gfx_ui::motion::StyleTransition::controlled(&theme.motion)),
            )?;
            let data = part.reading.display.clone();
            root.height(&part.height)
                .width(&part.defaults.cell([data.dependency()], {
                    let data = data.clone();
                    let accepted = std::cell::Cell::new(Dimension::auto());
                    move || {
                        let reading = data.get_ref().reading;
                        // CSS rejects an invalid assignment; it does not remove the accepted
                        // declaration. Null removes it. This stores declarations, never layout.
                        if reading
                            .percent
                            .is_some_and(|value| !value.is_finite() || value < 0.)
                        {
                            return accepted.get();
                        }
                        let width = reading.dimension();
                        accepted.set(width);
                        width
                    }
                }));
            let positioned =
                part.defaults
                    .cell([data.dependency(), flow.dependency()], move || {
                        (
                            data.get_ref().reading.percent.is_some(),
                            flow.get_val().unwrap_or_default(),
                        )
                    });
            let left = positioned.clone();
            root.inset_left(&part.defaults.cell([left.dependency()], move || {
                let (active, direction) = left.get_val();
                if active && direction == taffy::Direction::Ltr {
                    LengthPercentageAuto::length(0.)
                } else {
                    LengthPercentageAuto::auto()
                }
            }));
            root.inset_right(&part.defaults.cell([positioned.dependency()], move || {
                let (active, direction) = positioned.get_val();
                if active && direction == taffy::Direction::Rtl {
                    LengthPercentageAuto::length(0.)
                } else {
                    LengthPercentageAuto::auto()
                }
            }));
            let tokens = theme.tokens.clone();
            root.surface_mut().color_in(
                part.defaults.value([tokens.dependency()], move || {
                    Brush::Solid(tokens.get_val().primary)
                }),
                gfx_ui::motion::StyleColorSpace::Oklab,
            );
        }
    }
    Ok(())
}
pub(super) fn border(root: &mut DynChildren, bindings: &Bindings, theme: &Theme) {
    // The official universal border-border rule supplies color before callers add widths.
    // Install it once: Rect's transparent default hid borders, while rebinding would erase
    // a consumer's own color. The stable theme facade still follows live token changes.
    let tokens = theme.tokens.clone();
    root.surface_mut().border_color_in(
        bindings.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().border)
        }),
        gfx_ui::motion::StyleColorSpace::Oklab,
    );
}
fn direction(flow: Option<taffy::Direction>) -> TextAlignDirection {
    if flow == Some(taffy::Direction::Rtl) {
        TextAlignDirection::Rtl
    } else {
        TextAlignDirection::Ltr
    }
}
