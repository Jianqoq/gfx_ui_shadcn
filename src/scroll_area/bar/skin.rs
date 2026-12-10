//! Source declarations remain ordinary reactive layout properties, including caller overrides.
use super::{Data, Surface};
use crate::{
    bindings::Bindings,
    direction::Direction,
    scroll_area::{ScrollAreaContext, ScrollOrientation},
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    elements::RectPixelSnapGrid,
    layout::StyleExt,
    lib::taffy::{Dimension, Direction as InlineDirection, FlexDirection, LengthPercentageAuto},
    prelude::*,
    props::BorderWidths,
};
pub(super) fn configure(
    inner: &mut Surface,
    b: &Bindings,
    data: &Data,
    area: &ScrollAreaContext,
    theme: &Theme,
) {
    let axis = data.orientation.clone();
    inner
        .root
        .flex_direction(&b.cell([axis.dependency()], move || {
            if axis.get_val() == ScrollOrientation::Vertical {
                FlexDirection::Row
            } else {
                FlexDirection::Column
            }
        }));
    let axis = data.orientation.clone();
    inner.root.width(&b.cell([axis.dependency()], move || {
        if axis.get_val() == ScrollOrientation::Vertical {
            Dimension::length(10.)
        } else {
            Dimension::auto()
        }
    }));
    let axis = data.orientation.clone();
    inner.root.height(&b.cell([axis.dependency()], move || {
        if axis.get_val() == ScrollOrientation::Vertical {
            Dimension::percent(1.)
        } else {
            Dimension::length(10.)
        }
    }));
    let axis = data.orientation.clone();
    inner.root.inset_top(&b.cell([axis.dependency()], move || {
        if axis.get_val() == ScrollOrientation::Vertical {
            LengthPercentageAuto::length(0.)
        } else {
            LengthPercentageAuto::auto()
        }
    }));
    let (axis, corner) = (data.orientation.clone(), area.0.corner.clone());
    inner
        .root
        .inset_bottom(&b.cell([axis.dependency(), corner.dependency()], move || {
            LengthPercentageAuto::length(if axis.get_val() == ScrollOrientation::Vertical {
                corner.get_val().1
            } else {
                0.
            })
        }));
    let area_snapshot = area.0.snapshot.clone();
    inner
        .root
        .layout_direction(&b.cell([area_snapshot.dependency()], move || {
            match area_snapshot.get_val().direction {
                Direction::Ltr => InlineDirection::Ltr,
                Direction::Rtl => InlineDirection::Rtl,
            }
        }));
    inner.thumb.layout_direction(&data.inline_direction);
    let (axis, corner, inline) = (
        data.orientation.clone(),
        area.0.corner.clone(),
        data.inline_direction.clone(),
    );
    inner.root.inset_left(&b.cell(
        [axis.dependency(), corner.dependency(), inline.dependency()],
        move || {
            let rtl = inline.get_val().is_rtl();
            if axis.get_val() == ScrollOrientation::Horizontal {
                LengthPercentageAuto::length(if rtl { corner.get_val().0 } else { 0. })
            } else if rtl {
                LengthPercentageAuto::length(0.)
            } else {
                LengthPercentageAuto::auto()
            }
        },
    ));
    let (axis, corner, inline) = (
        data.orientation.clone(),
        area.0.corner.clone(),
        data.inline_direction.clone(),
    );
    inner.root.inset_right(&b.cell(
        [axis.dependency(), corner.dependency(), inline.dependency()],
        move || {
            let rtl = inline.get_val().is_rtl();
            if axis.get_val() == ScrollOrientation::Horizontal {
                LengthPercentageAuto::length(if rtl { 0. } else { corner.get_val().0 })
            } else if rtl {
                LengthPercentageAuto::auto()
            } else {
                LengthPercentageAuto::length(0.)
            }
        },
    ));
    let axis = data.orientation.clone();
    inner
        .root
        .border_widths(&b.cell([axis.dependency()], move || {
            if axis.get_val() == ScrollOrientation::Vertical {
                BorderWidths {
                    left: 1.,
                    ..Default::default()
                }
            } else {
                BorderWidths {
                    top: 1.,
                    ..Default::default()
                }
            }
        }))
        .border_color(Color::TRANSPARENT)
        .pad(px(1.));
    inner.root.align_items(align_stretch());
    // The source fits the resting box before translate3d moves it. Device fitting
    // after translation drops fractional movement and changes the painted length.
    inner
        .thumb
        .flex(1.)
        .pixel_snap_grid(RectPixelSnapGrid::Layout);
    let (axis, size) = (data.orientation.clone(), area.0.rails.thumb_size.clone());
    inner
        .thumb
        .width(&b.cell([axis.dependency(), size.dependency()], move || {
            if axis.get_val() == ScrollOrientation::Horizontal {
                Dimension::length(size.get_val().0)
            } else {
                Dimension::auto()
            }
        }));
    let (axis, size) = (data.orientation.clone(), area.0.rails.thumb_size.clone());
    inner
        .thumb
        .height(&b.cell([axis.dependency(), size.dependency()], move || {
            if axis.get_val() == ScrollOrientation::Vertical {
                Dimension::length(size.get_val().1)
            } else {
                Dimension::auto()
            }
        }));
    let tokens = theme.tokens.clone();
    inner.thumb.color(b.value([tokens.dependency()], move || {
        Brush::Solid(tokens.get_val().border)
    }));
}
