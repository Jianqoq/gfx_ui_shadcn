//! Source geometry and inherited typography; no caller content is synthesized.
use super::{
    AvatarSize,
    structure::{Kind, Part},
};
use crate::theme::{FONT_FAMILY, Tokens};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{self, Position},
    prelude::*,
    props::BorderRadius,
    text::TextStyle,
    var::StateCell,
};
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    tokens: &StateCell<Tokens>,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    let f = part.facts();
    let kind = part.kind();
    root.flex_direction(flex_row())
        .flex_shrink(0.0)
        .position(Position::Relative);
    root.surface_mut().color(Color::TRANSPARENT);
    let a = f.clone();
    root.margin_right(&b.cell([a.dependency()], move || {
        taffy::LengthPercentageAuto::length(if a.get_val().overlap { -8.0 } else { 0.0 })
    }));
    if kind == Kind::Group {
        return Ok(());
    }
    root.surface_mut().border_radius(BorderRadius::all(9999.0));
    if matches!(kind, Kind::Avatar | Kind::Count | Kind::Badge) {
        let a = f.clone();
        let size = b.cell([a.dependency()], move || {
            let v = a.get_val();
            let size = if kind == Kind::Badge {
                if v.large {
                    12.0
                } else if v.size == AvatarSize::Default {
                    10.0
                } else if v.small {
                    8.0
                } else {
                    0.0
                }
            } else {
                v.size.pixels()
            };
            taffy::Dimension::length(size)
        });
        root.width(&size).height(&size);
    } else {
        root.width(pct(100.0)).height(pct(100.0));
    }
    if kind == Kind::Badge {
        root.position(Position::Absolute)
            .inset_right(px(0.0))
            .inset_bottom(px(0.0));
    }
    if matches!(kind, Kind::Badge | Kind::Count | Kind::Fallback) {
        root.align_items(align_center())
            .justify_content(justify_center());
        let t = tokens.clone();
        root.surface_mut().color(b.value([t.dependency()], move || {
            Brush::Solid(if kind == Kind::Badge {
                t.get_val().primary
            } else {
                t.get_val().muted
            })
        }));
        let t = tokens.clone();
        let a = f.clone();
        ctx.provide_default_text_style(
            root.id(),
            b.value([t.dependency(), a.dependency()], move || {
                let small = kind == Kind::Fallback && a.get_val().small;
                TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(if small { 12.0 } else { 14.0 }),
                    line_height: Some((if small { 16.0 } else { 20.0 }).into()),
                    color: Some(Brush::Solid(if kind == Kind::Badge {
                        t.get_val().primary_foreground
                    } else {
                        t.get_val().muted_foreground
                    })),
                    ..Default::default()
                }
            }),
        )?;
    }
    if matches!(kind, Kind::Avatar | Kind::Badge | Kind::Count) {
        let a = f.clone();
        let width = b.cell([a.dependency()], move || {
            if kind != Kind::Avatar || a.get_val().group_ring {
                2.0
            } else {
                0.0
            }
        });
        let t = tokens.clone();
        root.surface_mut().ring(
            &width,
            b.value([t.dependency()], move || {
                Brush::Solid(t.get_val().background)
            }),
        );
    }
    Ok(())
}
