#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    empty::{Empty, EmptyHeader},
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        lib::taffy::LengthPercentage,
        prelude::*,
        props::{BorderStyle, BorderWidths},
        testing::with_build_context,
        var::StateCell,
    },
    style::Style,
    theme::{Mode, Theme},
};

#[test]
fn empty_has_the_source_dash_recipe_without_inventing_border_widths() {
    for style in [Style::Nova, Style::Vega] {
        for mode in [Mode::Light, Mode::Dark] {
            with_build_context(|ctx| {
                let theme = Theme::new(mode, style);
                let mut empty = Empty::build(ctx).unwrap();
                empty.configure(ctx, &theme).unwrap();
                frames::idle(empty.as_mut(), ctx, (320., 180.)).unwrap();
                assert_eq!(
                    empty.root.surface_mut().get_border_style(),
                    BorderStyle::Dashed
                );
                let border = ctx.tree.taffy_style(empty.id()).unwrap().border;
                for width in [border.left, border.top, border.right, border.bottom] {
                    assert_eq!(width, LengthPercentage::length(0.));
                }
                let mut header = EmptyHeader::build(ctx).unwrap();
                header.configure(ctx, &theme).unwrap();
                assert_eq!(
                    header.root.surface_mut().get_border_style(),
                    BorderStyle::Solid
                );
            });
        }
    }
}

#[test]
fn caller_widths_and_style_overrides_remain_live_without_changing_geometry() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut empty = Empty::build(ctx).unwrap();
        empty.configure(ctx, &theme).unwrap();
        empty.width(px(260.)).height(px(140.)).flex_grow(0.);
        let widths = StateCell::new(BorderWidths {
            left: 4.,
            top: 1.,
            right: 2.,
            bottom: 3.,
        });
        empty.root.surface_mut().border_widths(&widths);
        frames::idle(empty.as_mut(), ctx, (400., 220.)).unwrap();
        assert_eq!(
            empty.root.surface_mut().get_border_style(),
            BorderStyle::Dashed
        );
        let size = empty.get_base().get_size();
        let id = empty.id();
        let style = StateCell::new(BorderStyle::Solid);
        empty.root.surface_mut().border_style(&style);
        for value in [BorderStyle::Solid, BorderStyle::Dashed, BorderStyle::Solid] {
            style.set(value);
            theme.style.set(Style::Vega);
            frames::idle(empty.as_mut(), ctx, (400., 220.)).unwrap();
            assert_eq!(empty.root.surface_mut().get_border_style(), value);
            assert_eq!(empty.get_base().get_size(), size);
            assert_eq!(empty.id(), id);
        }
        empty.configure(ctx, &theme).unwrap();
        style.set(BorderStyle::Solid);
        widths.set(BorderWidths {
            left: 2.,
            top: 3.,
            right: 4.,
            bottom: 1.,
        });
        frames::idle(empty.as_mut(), ctx, (400., 220.)).unwrap();
        assert_eq!(
            empty.root.surface_mut().get_border_style(),
            BorderStyle::Dashed
        );
        let border = ctx.tree.taffy_style(id).unwrap().border;
        assert_eq!(border.left, LengthPercentage::length(2.));
        assert_eq!(border.top, LengthPercentage::length(3.));
        assert_eq!(border.right, LengthPercentage::length(4.));
        assert_eq!(border.bottom, LengthPercentage::length(1.));
    });
}
