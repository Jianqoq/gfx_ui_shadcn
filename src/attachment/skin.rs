use super::{
    AttachmentMediaVariant, AttachmentOrientation, AttachmentSize,
    context::{Facts, Kind, Part},
};
use crate::theme::{Theme, alpha};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Svg},
    layout::StyleExt,
    lib::taffy::{Dimension, Display, FlexWrap, LengthPercentage, LengthPercentageAuto, Position},
    prelude::*,
    props::{BorderRadius, BorderStyle, BorderWidths},
    text::{TextEllipsize, TextStyle, TextWeight, TextWrap},
    var::StateCell,
};
pub(super) fn root(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
    size: StateCell<AttachmentSize>,
    orientation: StateCell<AttachmentOrientation>,
    interaction: (StateCell<bool>, StateCell<bool>),
) -> gfx_ui::errors::Result<()> {
    let (focused, hovered) = interaction;
    let b = &part.bindings;
    let facts = part.facts();
    root.display(flex())
        .flex_wrap(FlexWrap::Wrap)
        .min_width(px(0.))
        .max_width(pct(100.))
        .flex_shrink(0.)
        .border(px(1.));
    let o = orientation.clone();
    root.flex_direction(&b.cell([o.dependency()], move || {
        if o.get_val() == AttachmentOrientation::Vertical {
            flex_column()
        } else {
            flex_row()
        }
    }));
    let o = orientation.clone();
    root.align_items(&b.cell([o.dependency()], move || {
        if o.get_val() == AttachmentOrientation::Horizontal {
            align_center()
        } else {
            align_stretch()
        }
    }));
    let o = orientation.clone();
    let f = facts.clone();
    root.width(&b.cell([o.dependency(), f.dependency()], move || {
        if o.get_val() == AttachmentOrientation::Vertical {
            Dimension::length(if f.get_val().content { 120. } else { 96. })
        } else {
            Dimension::auto()
        }
    }));
    let o = orientation.clone();
    root.min_width(&b.cell([o.dependency()], move || {
        LengthPercentageAuto::length(if o.get_val() == AttachmentOrientation::Horizontal {
            160.
        } else {
            0.
        })
    }));
    let z = size.clone();
    root.gap(&b.cell([z.dependency()], move || {
        LengthPercentage::length(match z.get_val() {
            AttachmentSize::Default => 8.,
            AttachmentSize::Sm => 10.,
            AttachmentSize::Xs => 6.,
        })
    }));
    let z = size.clone();
    let f = facts.clone();
    let horizontal = b.cell([z.dependency(), f.dependency()], move || {
        LengthPercentage::length(padding(z.get_val(), f.get_val()).0)
    });
    root.pad_left(&horizontal).pad_right(&horizontal);
    let z = size.clone();
    let f = facts.clone();
    let vertical = b.cell([z.dependency(), f.dependency()], move || {
        LengthPercentage::length(padding(z.get_val(), f.get_val()).1)
    });
    root.pad_top(&vertical).pad_bottom(&vertical);
    let z = size.clone();
    let t = theme.tokens.clone();
    root.surface_mut()
        .border_radius(&b.cell([z.dependency(), t.dependency()], move || {
            BorderRadius::all(
                t.get_val().radius
                    * if z.get_val() == AttachmentSize::Xs {
                        1.0
                    } else {
                        1.4
                    },
            )
        }));
    root.surface_mut().border_widths(BorderWidths::all(1.));
    let f = facts.clone();
    // Match the effective root data selector, independently of the prop-selected recipe.
    // The retained Rect changes paint only; native parts and their geometry stay mounted.
    root.surface_mut()
        .border_style(&b.cell([f.dependency()], move || {
            if f.get_val().idle {
                BorderStyle::Dashed
            } else {
                BorderStyle::Solid
            }
        }));
    let t = theme.tokens.clone();
    let f = facts.clone();
    root.surface_mut().color(b.value(
        [t.dependency(), f.dependency(), hovered.dependency()],
        move || {
            Brush::Solid(if f.get_val().control && hovered.get_val() {
                alpha(t.get_val().muted, 0.5)
            } else {
                t.get_val().card
            })
        },
    ));
    let t = theme.tokens.clone();
    root.surface_mut().ring(
        &b.cell([focused.dependency()], move || {
            if focused.get_val() { 1. } else { 0. }
        }),
        b.value([t.dependency()], move || {
            Brush::Solid(alpha(t.get_val().ring, 0.5))
        }),
    );
    let t = theme.tokens.clone();
    let f = facts.clone();
    root.surface_mut()
        .border_color(b.value([t.dependency(), f.dependency()], move || {
            Brush::Solid(if f.get_val().error {
                alpha(t.get_val().destructive, 0.3)
            } else {
                t.get_val().border
            })
        }));
    let t = theme.tokens.clone();
    let z = size;
    ctx.provide_default_text_style(
        root.id(),
        b.value([t.dependency(), z.dependency()], move || {
            let small = z.get_val() != AttachmentSize::Default;
            TextStyle {
                font_size: Some(if small { 12. } else { 14. }),
                line_height: Some((if small { 16. } else { 20. }).into()),
                color: Some(Brush::Solid(t.get_val().card_foreground)),
                ..Default::default()
            }
        }),
    )?;
    Ok(())
}
fn padding(size: AttachmentSize, f: Facts) -> (f32, f32) {
    if f.media {
        let p = match size {
            AttachmentSize::Default => 8.,
            AttachmentSize::Sm => 6.,
            AttachmentSize::Xs => 4.,
        };
        (p, p)
    } else if f.content {
        match size {
            AttachmentSize::Default => (10., 8.),
            AttachmentSize::Sm => (8., 6.),
            AttachmentSize::Xs => (6., 4.),
        }
    } else {
        (0., 0.)
    }
}
pub(super) fn plain(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
    kind: Kind,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    let facts = part.facts();
    root.surface_mut().color(Color::TRANSPARENT);
    match kind {
        Kind::Content => {
            root.display(Display::Block)
                .min_width(px(0.))
                .max_width(pct(100.))
                .flex_grow(1.)
                .flex_shrink(1.)
                .flex_basis(pct(0.));
            let f = facts.clone();
            let horizontal = b.cell([f.dependency()], move || {
                LengthPercentage::length(if f.get_val().vertical { 4. } else { 0. })
            });
            root.pad_left(&horizontal).pad_right(&horizontal);
            let f = facts;
            ctx.provide_default_text_style(
                root.id(),
                b.value([f.dependency()], move || TextStyle {
                    line_height: Some((f.get_val().font_size * 1.25).into()),
                    ..Default::default()
                }),
            )?;
        }
        Kind::Title | Kind::Description => {
            root.display(Display::Block)
                .min_width(px(0.))
                .max_width(pct(100.))
                .overflow_x(gfx_ui::lib::taffy::Overflow::Hidden)
                .clip_children(true);
            let t = theme.tokens.clone();
            let f = facts;
            ctx.provide_default_text_style(
                root.id(),
                b.value([t.dependency(), f.dependency()], move || TextStyle {
                    weight: (kind == Kind::Title).then_some(TextWeight::MEDIUM),
                    font_size: (kind == Kind::Description).then_some(12.),
                    line_height: (kind == Kind::Description).then_some(16.0.into()),
                    wrap: Some(TextWrap::None),
                    ellipsize: Some(TextEllipsize::End(std::num::NonZeroUsize::new(1).unwrap())),
                    color: if kind == Kind::Description {
                        Some(Brush::Solid(if f.get_val().error {
                            alpha(t.get_val().destructive, 0.8)
                        } else {
                            t.get_val().muted_foreground
                        }))
                    } else {
                        None
                    },
                    ..Default::default()
                }),
            )?;
            if kind == Kind::Description {
                root.margin_top(px(2.));
            }
        }
        Kind::Actions => {
            root.paint_layer(20);
            root.display(flex())
                .align_items(align_center())
                .flex_shrink(0.);
            let f = facts.clone();
            root.position(&b.cell([f.dependency()], move || {
                if f.get_val().vertical {
                    Position::Absolute
                } else {
                    Position::Relative
                }
            }));
            let f = facts.clone();
            root.inset_top(&b.cell([f.dependency()], move || {
                if f.get_val().vertical {
                    LengthPercentageAuto::length(12.)
                } else {
                    LengthPercentageAuto::auto()
                }
            }));
            let f = facts.clone();
            root.inset_right(&b.cell([f.dependency()], move || {
                if f.get_val().vertical {
                    LengthPercentageAuto::length(12.)
                } else {
                    LengthPercentageAuto::auto()
                }
            }));
            let f = facts;
            root.gap(&b.cell([f.dependency()], move || {
                LengthPercentage::length(if f.get_val().vertical { 4. } else { 0. })
            }));
        }
        _ => unreachable!(),
    }
    Ok(())
}
pub(super) fn media(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    glyph: &mut Svg,
    part: &Part,
    theme: &Theme,
    variant: StateCell<AttachmentMediaVariant>,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    let facts = part.facts();
    root.display(flex())
        .align_items(align_center())
        .justify_content(justify_center())
        .aspect_ratio(Some(1.))
        .flex_shrink(0.)
        .clip_children(true);
    let f = facts.clone();
    root.width(&b.cell([f.dependency()], move || {
        let f = f.get_val();
        if f.xs {
            Dimension::length(28.)
        } else if f.small {
            Dimension::length(32.)
        } else if f.vertical {
            Dimension::percent(1.)
        } else {
            Dimension::length(40.)
        }
    }));
    let f = facts.clone();
    let t = theme.tokens.clone();
    root.surface_mut()
        .border_radius(&b.cell([f.dependency(), t.dependency()], move || {
            BorderRadius::all(t.get_val().radius * if f.get_val().xs { 0.8 } else { 1.0 })
        }));
    let f = facts.clone();
    let t = theme.tokens.clone();
    root.surface_mut()
        .color(b.value([f.dependency(), t.dependency()], move || {
            Brush::Solid(if f.get_val().error {
                alpha(t.get_val().destructive, 0.1)
            } else {
                t.get_val().muted
            })
        }));
    let f = facts.clone();
    let t = theme.tokens.clone();
    ctx.provide_default_text_style(
        root.id(),
        b.value([f.dependency(), t.dependency()], move || TextStyle {
            color: Some(Brush::Solid(if f.get_val().error {
                t.get_val().destructive
            } else {
                t.get_val().foreground
            })),
            ..Default::default()
        }),
    )?;
    let f = facts.clone();
    let v = variant;
    root.surface_mut()
        .opacity(&b.cell([f.dependency(), v.dependency()], move || {
            if v.get_val() == AttachmentMediaVariant::Image && !f.get_val().opaque {
                0.6
            } else {
                1.
            }
        }));
    let f = facts.clone();
    glyph.width(&b.cell([f.dependency()], move || {
        Dimension::length(if f.get_val().xs {
            14.
        } else if f.get_val().vertical {
            24.
        } else {
            16.
        })
    }));
    let f = facts;
    glyph.height(&b.cell([f.dependency()], move || {
        Dimension::length(if f.get_val().xs {
            14.
        } else if f.get_val().vertical {
            24.
        } else {
            16.
        })
    }));
    glyph.set_pointer_events(gfx_ui::interaction::PointerEvents::None);
    glyph.semantics_handle().set_excluded(true);
    Ok(())
}
