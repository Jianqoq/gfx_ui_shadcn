use super::{MarkerSurface, MarkerVariant, context::Part, marker_variants};
use crate::theme::Theme;
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDescendantStyle},
    interaction::PointerEvents,
    layout::{LayoutSlot, StyleExt},
    lib::taffy::{Display, LengthPercentage},
    prelude::*,
    props::BorderWidths,
    text::{TextAlign, TextStyle, TextStyleOverlay, TextWrap},
    var::StateCell,
};
pub(super) fn root(
    ctx: &BuildContext,
    root: &mut impl MarkerSurface,
    part: &Part,
    theme: &Theme,
    variant: StateCell<MarkerVariant>,
    hovered: StateCell<bool>,
    text: &TextStyleOverlay,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    root.display(flex())
        .flex_direction(flex_row())
        .width(pct(100.))
        .min_height(px(16.))
        .align_items(align_center())
        .gap(px(8.));
    let v = variant.clone();
    root.pad_bottom(&b.cell([v.dependency()], move || {
        LengthPercentage::length(marker_variants(v.get_val()).padding_bottom)
    }));
    let v = variant.clone();
    root.border_bottom(&b.cell([v.dependency()], move || {
        LengthPercentage::length(marker_variants(v.get_val()).border_bottom)
    }));
    let v = variant.clone();
    let surface = root.marker_surface_mut();
    surface
        .color(Color::TRANSPARENT)
        .border_widths(&b.cell([v.dependency()], move || BorderWidths {
            top: 0.,
            left: 0.,
            right: 0.,
            bottom: marker_variants(v.get_val()).border_bottom,
        }));
    let t = theme.tokens.clone();
    surface.border_color(b.value([t.dependency()], move || Brush::Solid(t.get_val().border)));
    let tokens = theme.tokens.clone();
    let facts = part.facts();
    text.set(
        ctx,
        b.value(
            [
                tokens.dependency(),
                facts.dependency(),
                hovered.dependency(),
            ],
            move || {
                let tokens = tokens.get_val();
                let color = if facts.get_val().anchor && hovered.get_val() {
                    tokens.foreground
                } else {
                    tokens.muted_foreground
                };
                TextStyle {
                    font_size: Some(14.),
                    line_height: Some(20.0.into()),
                    align: Some(TextAlign::Left),
                    color: Some(Brush::Solid(color)),
                    ..Default::default()
                }
            },
        ),
    )?;
    Ok(())
}

/// The source supplies size/currentColor on SVG descendants, including through authored wrappers.
/// Install on the owning root so explicit sizes on the real SVG keep priority.
pub(super) fn provide_icons(
    ctx: &mut BuildContext,
    root: &impl Widget,
) -> gfx_ui::errors::Result<()> {
    ctx.provide_svg_descendant_size(root.id(), Some([16., 16.]))?;
    ctx.provide_svg_descendant_style(
        root.id(),
        SvgDescendantStyle {
            inherit_current_color: true,
            ..Default::default()
        },
    )?;
    Ok(())
}

pub(super) fn line(
    line: &mut Rect,
    part: &Part,
    theme: &Theme,
    variant: StateCell<MarkerVariant>,
    before: bool,
) {
    let b = &part.bindings;
    let v = variant.clone();
    line.display(&b.cell([v.dependency()], move || {
        if marker_variants(v.get_val()).separator {
            Display::Flex
        } else {
            Display::None
        }
    }));
    let v = variant.clone();
    line.layout_slot(&b.cell([v.dependency()], move || {
        if marker_variants(v.get_val()).separator {
            if before {
                LayoutSlot::Before
            } else {
                LayoutSlot::After
            }
        } else {
            LayoutSlot::Content
        }
    }));
    line.height(px(1.))
        .min_width(px(0.))
        .flex_basis(pct(0.))
        .flex_grow(1.)
        .flex_shrink(1.);
    line.margin_left(px(if before { 0. } else { 4. }))
        .margin_right(px(if before { 4. } else { 0. }));
    let t = theme.tokens.clone();
    line.color(b.value([t.dependency()], move || Brush::Solid(t.get_val().border)));
    line.set_pointer_events(PointerEvents::None);
    line.semantics_handle().set_excluded(true);
}
pub(super) fn icon(root: &mut DynChildren, glyph: &mut Svg) {
    root.width(px(16.)).height(px(16.)).flex_shrink(0.);
    root.surface_mut().color(Color::TRANSPARENT);
    root.semantics_handle().set_excluded(true);
    glyph.width(pct(100.)).height(pct(100.));
}
pub(super) fn content(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    root.display(Display::Block).min_width(px(0.));
    root.surface_mut().color(Color::TRANSPARENT);
    let facts = part.facts();
    root.flex_shrink(&b.cell([facts.dependency()], move || {
        if facts.get_val().separator { 0. } else { 1. }
    }));
    root.flex_grow(0.);
    let facts = part.facts();
    ctx.provide_default_text_style(
        root.id(),
        b.value([facts.dependency()], move || TextStyle {
            align: facts.get_val().separator.then_some(TextAlign::Center),
            wrap: Some(TextWrap::WordOrGlyph),
            ..Default::default()
        }),
    )?;
    Ok(())
}
