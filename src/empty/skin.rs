use super::{EmptyMediaVariant, Kind};
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::RectPixelSnapGrid,
    elements::{DynChildren, SvgDescendantDefaults, SvgDescendantStyle},
    ids::ElementId,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy,
    prelude::*,
    props::{BorderRadius, BorderStyle},
    text::{TextAlign, TextLineHeight, TextStyle, TextWeight, TextWrapStyle},
    var::DerivedCell,
};

#[derive(Default)]
pub(super) struct Runtime {
    svg: Option<DerivedCell<SvgDescendantDefaults>>,
}
impl Runtime {
    pub(super) fn prepare(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        if let Some(defaults) = &self.svg {
            // The shared SVG registry compares declarations; stable frames neither rewalk the
            // tree nor invalidate layout. Never mutate arbitrary caller-owned SVG widgets.
            ctx.provide_svg_descendant_defaults(owner, defaults.get_val())?;
        }
        Ok(())
    }
}

pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    bindings: &Bindings,
    theme: &Theme,
    kind: Kind,
) -> gfx_ui::errors::Result<Runtime> {
    let mut runtime = Runtime::default();
    root.display(flex());
    // The official universal border-border rule supplies color even before a caller adds width.
    // A native Rect defaults to transparent; omitting this made caller-added borders invisible.
    let tokens = theme.tokens.clone();
    root.surface_mut()
        .pixel_snap_grid(RectPixelSnapGrid::Layout)
        .border_color(bindings.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().border)
        }));
    match kind {
        Kind::Root => {
            // The source sets border-dashed even at zero width; caller-added widths reuse it.
            root.surface_mut().border_style(BorderStyle::Dashed);
            root.width(pct(100.0))
                .min_width(px(0.0))
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .flex_basis(pct(0.0))
                .flex_direction(flex_column())
                .align_items(align_center())
                .justify_content(justify_center())
                .gap(px(16.0));
            let style = theme.style.clone();
            root.pad(&bindings.cell([style.dependency()], move || {
                taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    24.0
                } else {
                    48.0
                })
            }));
            let style = theme.style.clone();
            let tokens = theme.tokens.clone();
            root.surface_mut().border_radius(&bindings.cell(
                [style.dependency(), tokens.dependency()],
                move || {
                    BorderRadius::all(
                        tokens.get_val().radius
                            * if style.get_val() == Style::Nova {
                                1.4
                            } else {
                                1.0
                            },
                    )
                },
            ));
            // No border width or background is invented: border-dashed alone paints no border.
            ctx.provide_default_text_style(
                root.id(),
                TextStyle {
                    align: Some(TextAlign::Center),
                    wrap_style: Some(TextWrapStyle::Balance),
                    ..Default::default()
                },
            )?;
        }
        Kind::Header => {
            root.max_width(px(384.0))
                .flex_direction(flex_column())
                .align_items(align_center())
                .gap(px(8.0));
        }
        Kind::Content => {
            root.width(pct(100.0))
                .max_width(px(384.0))
                .min_width(px(0.0))
                .flex_direction(flex_column())
                .align_items(align_center());
            let style = theme.style.clone();
            root.gap(&bindings.cell([style.dependency()], move || {
                taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                    10.0
                } else {
                    16.0
                })
            }));
            ctx.provide_default_text_style(
                root.id(),
                TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(TextLineHeight::Multiple(20. / 14.)),
                    wrap_style: Some(TextWrapStyle::Balance),
                    ..Default::default()
                },
            )?;
        }
        Kind::Title => {
            root.display(taffy::Display::Block);
            let style = theme.style.clone();
            ctx.provide_default_text_style(
                root.id(),
                bindings.value([style.dependency()], move || {
                    let nova = style.get_val() == Style::Nova;
                    let size = if nova { 14.0 } else { 18.0 };
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(size),
                        line_height: Some(TextLineHeight::Multiple(
                            (if nova { 20. } else { 28. }) / size,
                        )),
                        // Native tracking is already in em, exactly like Tailwind tracking-tight.
                        weight: Some(TextWeight::MEDIUM),
                        letter_spacing: Some(-0.025),
                        ..Default::default()
                    }
                }),
            )?;
        }
        Kind::Description => {
            root.display(taffy::Display::Block);
            let tokens = theme.tokens.clone();
            ctx.provide_default_text_style(
                root.id(),
                bindings.value([tokens.dependency()], move || TextStyle {
                    font_size: Some(14.0),
                    // Inherit the unitless CSS leading even when a child sets its own font size.
                    line_height: Some(TextLineHeight::Multiple(1.625)),
                    color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                    ..Default::default()
                }),
            )?;
        }
        Kind::Media(variant) => {
            ctx.provide_svg_descendant_layout_pixel_grid(root.id(), Some(true))?;
            ctx.provide_svg_descendant_style(
                root.id(),
                SvgDescendantStyle {
                    inherit_current_color: true,
                    ..Default::default()
                },
            )?;
            let style = theme.style.clone();
            let svg_variant = variant.clone();
            runtime.svg = Some(bindings.cell(
                [style.dependency(), svg_variant.dependency()],
                move || SvgDescendantDefaults {
                    size: (svg_variant.get_val() == EmptyMediaVariant::Icon).then(|| {
                        let size = if style.get_val() == Style::Nova {
                            16.0
                        } else {
                            24.0
                        };
                        [size, size]
                    }),
                    flex_shrink: Some(0.0),
                    pointer_events: Some(PointerEvents::None),
                },
            ));
            root.flex_shrink(0.0)
                .align_items(align_center())
                .justify_content(justify_center())
                .margin_bottom(px(8.0));
            let style = theme.style.clone();
            let size_variant = variant.clone();
            let size = bindings.cell([style.dependency(), size_variant.dependency()], move || {
                if size_variant.get_val() == EmptyMediaVariant::Icon {
                    taffy::Dimension::length(if style.get_val() == Style::Nova {
                        32.0
                    } else {
                        40.0
                    })
                } else {
                    taffy::Dimension::auto()
                }
            });
            root.width(&size).height(&size);
            let tokens = theme.tokens.clone();
            let fill_variant = variant.clone();
            root.surface_mut().color(bindings.value(
                [tokens.dependency(), fill_variant.dependency()],
                move || {
                    Brush::Solid(if fill_variant.get_val() == EmptyMediaVariant::Icon {
                        tokens.get_val().muted
                    } else {
                        Color::TRANSPARENT
                    })
                },
            ));
            let tokens = theme.tokens.clone();
            let radius_variant = variant.clone();
            root.surface_mut().border_radius(&bindings.cell(
                [tokens.dependency(), radius_variant.dependency()],
                move || {
                    BorderRadius::all(if radius_variant.get_val() == EmptyMediaVariant::Icon {
                        tokens.get_val().radius
                    } else {
                        0.0
                    })
                },
            ));
            let tokens = theme.tokens.clone();
            let text_variant = variant.clone();
            ctx.provide_default_text_style(
                root.id(),
                bindings.value(
                    [tokens.dependency(), text_variant.dependency()],
                    move || TextStyle {
                        color: (text_variant.get_val() == EmptyMediaVariant::Icon)
                            .then(|| Brush::Solid(tokens.get_val().foreground)),
                        ..Default::default()
                    },
                ),
            )?;
        }
    }
    runtime.prepare(ctx, root.id())?;
    Ok(runtime)
}
