//! Pinned Nova/Vega Message recipes are identical; no invented avatar or message content.
use super::context::{Kind, Part};
use crate::theme::Theme;
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, Position},
    },
    prelude::*,
    text::{TextStyle, TextWeight, TextWrap},
};
pub(super) fn apply(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
    kind: Kind,
) -> gfx_ui::errors::Result<()> {
    let bindings = &part.indexed.bindings;
    let facts = part.indexed.facts();
    // Taffy resolves logical ordering per node, so each part needs its inherited CSS direction.
    root.display(flex())
        .layout_direction(&part.direction.flow(bindings));
    match kind {
        Kind::Group => {
            root.min_width(px(0.))
                .flex_direction(flex_column())
                .gap(px(8.));
        }
        Kind::Message => {
            root.position(Position::Relative)
                .width(pct(100.))
                .min_width(px(0.))
                .gap(px(8.));
            root.flex_direction(&bindings.cell([facts.dependency()], move || {
                if facts.get_val().end {
                    gfx_ui::lib::taffy::FlexDirection::RowReverse
                } else {
                    flex_row()
                }
            }));
            ctx.provide_default_text_style(
                root.id(),
                TextStyle {
                    font_size: Some(14.),
                    line_height: Some(20.0.into()),
                    ..Default::default()
                },
            )?;
        }
        Kind::Avatar => {
            root.width(Dimension::fit_content())
                .min_width(px(32.))
                .flex_shrink(0.)
                .align_items(align_center())
                .justify_content(justify_center())
                .align_self(Some(align_end()));
            root.clip_children(true);
            let t = theme.tokens.clone();
            root.surface_mut()
                .pill_border_radius()
                .color(bindings.value([t.dependency()], move || Brush::Solid(t.get_val().muted)));
            root.surface_mut()
                .translate(&bindings.cell([facts.dependency()], move || {
                    Affine::translate((0., if facts.get_val().footer { -32. } else { 0. }))
                }));
        }
        Kind::Content => {
            root.width(pct(100.))
                .min_width(px(0.))
                .flex_direction(flex_column())
                .gap(px(10.));
            ctx.provide_default_text_style(
                root.id(),
                TextStyle {
                    wrap: Some(TextWrap::WordOrGlyph),
                    ..Default::default()
                },
            )?;
        }
        Kind::Header | Kind::Footer => {
            root.max_width(pct(100.))
                .min_width(px(0.))
                .align_items(align_center());
            let f = facts.clone();
            let padding = bindings.cell([f.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if f.get_val().ghost {
                    0.
                } else {
                    12.
                })
            });
            root.pad_left(&padding).pad_right(&padding);
            if kind == Kind::Footer {
                root.justify_content(&bindings.cell([facts.dependency()], move || {
                    if facts.get_val().end {
                        gfx_ui::lib::taffy::JustifyContent::FLEX_END
                    } else {
                        gfx_ui::lib::taffy::JustifyContent::NORMAL
                    }
                }));
            }
            let t = theme.tokens.clone();
            ctx.provide_default_text_style(
                root.id(),
                bindings.value([t.dependency()], move || TextStyle {
                    font_size: Some(12.),
                    line_height: Some(16.0.into()),
                    weight: Some(TextWeight::MEDIUM),
                    color: Some(Brush::Solid(t.get_val().muted_foreground)),
                    ..Default::default()
                }),
            )?;
        }
    }
    Ok(())
}
