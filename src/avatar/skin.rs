//! Source geometry and inherited typography; no caller content is synthesized.
use super::{
    AvatarSize,
    structure::{Kind, Part},
};
use crate::theme::{FONT_FAMILY, Tokens};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, SvgDescendantStyle},
    ids::ElementId,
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
            if kind == Kind::Badge {
                // Without a matching ancestor the absolutely positioned badge
                // uses its contents' intrinsic dimensions.
                match v.ancestor_size {
                    Some(AvatarSize::Sm) => taffy::Dimension::length(8.0),
                    Some(AvatarSize::Default) => taffy::Dimension::length(10.0),
                    Some(AvatarSize::Lg) => taffy::Dimension::length(12.0),
                    None => taffy::Dimension::auto(),
                }
            } else {
                taffy::Dimension::length(v.size.pixels())
            }
        });
        root.width(&size).height(&size);
    } else {
        root.width(pct(100.0)).height(pct(100.0));
    }
    if kind == Kind::Badge {
        root.position(Position::Absolute)
            .inset_right(px(0.0))
            .inset_bottom(px(0.0))
            .scoped_foreground(true);
        ctx.register_foreground_owner(root.id())?;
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
                let small =
                    kind == Kind::Fallback && a.get_val().ancestor_size == Some(AvatarSize::Sm);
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

pub(super) fn prepare_svg(
    ctx: &mut BuildContext,
    owner: ElementId,
    part: &Part,
) -> gfx_ui::errors::Result<()> {
    let facts = part.facts().get_val();
    let (size, hidden) = match part.kind() {
        Kind::Badge => match facts.ancestor_size {
            Some(AvatarSize::Sm) => (None, true),
            Some(_) => (Some(8.0), false),
            None => (None, false),
        },
        Kind::Count => (
            Some(match facts.size {
                AvatarSize::Sm => 12.0,
                AvatarSize::Default => 16.0,
                AvatarSize::Lg => 20.0,
            }),
            false,
        ),
        _ => return Ok(()),
    };
    ctx.provide_svg_descendant_style(
        owner,
        SvgDescendantStyle {
            direct_size: size.map(|edge| [edge; 2]),
            inherit_current_color: true,
            ..Default::default()
        },
    )?;
    ctx.provide_svg_direct_children_hidden(owner, hidden)?;
    Ok(())
}
