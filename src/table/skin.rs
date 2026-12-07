//! Source recipes and retained row color transitions; layout constraints belong to context.
use super::{
    CellAlign,
    context::{Kind, Part},
    parts::Surface,
    selectors,
};
use crate::{
    layout_direction::{LayoutDirection, LayoutDirectionReading, paragraph_direction},
    motion,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::taffy::{self, Display, Position},
    prelude::*,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight},
    var::StateCell,
};

pub(super) struct Presentation<'a> {
    pub selected: Option<&'a StateCell<bool>>,
    pub hover: &'a StateCell<bool>,
    pub selectors: Option<&'a selectors::Part>,
    pub direction: Option<&'a LayoutDirectionReading>,
}

fn justify_cell(kind: Kind, align: CellAlign, direction: LayoutDirection) -> taffy::AlignContent {
    let align = match align {
        CellAlign::Default if kind == Kind::Head => CellAlign::Left,
        recipe => recipe,
    };
    let rtl = direction == LayoutDirection::Rtl;
    match align {
        CellAlign::Default | CellAlign::Start => taffy::AlignContent::START,
        CellAlign::End => taffy::AlignContent::END,
        CellAlign::Center => justify_center(),
        CellAlign::Left if !rtl => taffy::AlignContent::START,
        CellAlign::Right if rtl => taffy::AlignContent::START,
        CellAlign::Left | CellAlign::Right => taffy::AlignContent::END,
    }
}

pub(super) fn install(
    ctx: &mut BuildContext,
    surface: &mut impl Surface,
    part: &Part,
    theme: &Theme,
    align: CellAlign,
    presentation: Presentation<'_>,
) -> gfx_ui::errors::Result<()> {
    let (root, content) = surface.parts_mut();
    let kind = part.kind();
    let b = &part.bindings;
    let f = part.facts();
    root.display(Display::Flex)
        .flex_direction(flex_column())
        .width(pct(100.0))
        .min_width(px(0.0))
        .flex_shrink(0.0);
    root.surface_mut().color(Color::TRANSPARENT);
    content
        .display(Display::Flex)
        .flex_direction(if kind == Kind::Row || kind.cell() {
            flex_row()
        } else {
            flex_column()
        })
        .width(pct(100.0))
        .min_width(px(0.0))
        .flex_shrink(0.0)
        .gap(px(0.0));
    match kind {
        Kind::Table => {
            content
                .semantic_role(SemanticRole::Table)
                .display(Display::Grid);
            let a = f.clone();
            content.semantic_item_count(&b.cell([a.dependency()], move || a.get_val().rows));
            let a = f.clone();
            content.width(&b.cell([a.dependency()], move || {
                taffy::Dimension::length(a.get_val().width.unwrap_or(0.0))
            }));
            let a = f.clone();
            content.height(&b.cell([a.dependency()], move || {
                a.get_val()
                    .height
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length)
            }));
            let a = f.clone();
            content.pad_top(&b.cell([a.dependency()], move || {
                taffy::LengthPercentage::length(a.get_val().top)
            }));
            let a = f.clone();
            content.pad_bottom(&b.cell([a.dependency()], move || {
                let f = a.get_val();
                taffy::LengthPercentage::length(f.bottom + f.caption_space)
            }));
        }
        Kind::Header | Kind::Body | Kind::Footer => {
            root.semantic_role(SemanticRole::RowGroup);
            let a = f.clone();
            root.height(&b.cell([a.dependency()], move || {
                a.get_val()
                    .height
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length)
            }));
        }
        Kind::Row => {
            root.semantic_role(SemanticRole::Row);
            let grid = f.clone();
            content
                .align_items(align_stretch())
                .layout_direction(&b.cell([grid.dependency()], move || grid.get_val().direction));
            let a = f.clone();
            let height = b.cell([a.dependency()], move || {
                a.get_val()
                    .height
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length)
            });
            root.height(&height);
            content.height(&height);
            let selected = presentation.selected.cloned().unwrap_or_default();
            let hovered = presentation.hover.clone();
            let source = presentation.selectors.unwrap().facts();
            let tokens = theme.tokens.clone();
            let target = b.cell(
                [
                    selected.dependency(),
                    hovered.dependency(),
                    source.dependency(),
                    tokens.dependency(),
                ],
                move || {
                    let t = tokens.get_val();
                    if selected.get_val() {
                        t.muted
                    } else if hovered.get_val() || source.get_val().expanded {
                        alpha(t.muted, 0.5)
                    } else {
                        Color::TRANSPARENT
                    }
                },
            );
            let color = motion::bind(ctx, root.id(), b, target.as_state(), &theme.motion);
            root.surface_mut()
                .color(b.value([color.dependency()], move || Brush::Solid(color.get_val())));
        }
        Kind::Head | Kind::Cell => {
            let declared = presentation.direction.unwrap().source();
            let grid = f.clone();
            let flow = b.cell([declared.dependency(), grid.dependency()], move || {
                declared.get_val().unwrap_or(grid.get_val().direction)
            });
            root.semantic_role(if kind == Kind::Head {
                SemanticRole::ColumnHeader
            } else {
                SemanticRole::Cell
            })
            .flex_direction(flex_row())
            .align_items(align_center())
            .layout_direction(&flow)
            .justify_content(&b.cell([flow.dependency()], move || {
                justify_cell(kind, align, flow.get_val())
            }));
            let source = presentation.selectors.unwrap().facts();
            root.pad_left(px(8.0))
                .pad_right(&b.cell([source.dependency()], move || {
                    taffy::LengthPercentage::length(if source.get_val().checkbox {
                        0.0
                    } else {
                        8.0
                    })
                }));
            if kind == Kind::Cell {
                root.pad_top(px(8.0)).pad_bottom(px(8.0));
            }
            // Span groups publish their complete grid in one pass. Out-of-flow cells
            // keep their logical row but cannot inflate it by their spanning height.
            let a = f.clone();
            root.height(&b.cell([a.dependency()], move || {
                a.get_val()
                    .height
                    .or((kind == Kind::Head).then_some(40.0))
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length)
            }));
            let a = f.clone();
            root.position(&b.cell([a.dependency()], move || {
                if a.get_val().left.is_some() {
                    Position::Absolute
                } else {
                    Position::Relative
                }
            }));
            let a = f.clone();
            root.inset_top(px(0.0))
                .inset_left(&b.cell([a.dependency()], move || {
                    a.get_val().left.map_or(
                        taffy::LengthPercentageAuto::auto(),
                        taffy::LengthPercentageAuto::length,
                    )
                }));
            content.width(taffy::Dimension::max_content());
            let a = f.clone();
            root.width(&b.cell([a.dependency()], move || {
                a.get_val()
                    .width
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length)
            }));
            let a = f.clone();
            root.border_top(&b.cell([a.dependency()], move || {
                taffy::LengthPercentage::length(a.get_val().top)
            }));
            let a = f.clone();
            root.border_bottom(&b.cell([a.dependency()], move || {
                taffy::LengthPercentage::length(a.get_val().bottom)
            }));
        }
        Kind::Caption => {
            root.semantic_role(SemanticRole::Caption);
            let a = f.clone();
            root.position(&b.cell([a.dependency()], move || {
                if a.get_val().in_table {
                    Position::Absolute
                } else {
                    Position::Relative
                }
            }));
            let a = f.clone();
            root.inset_bottom(&b.cell([a.dependency()], move || {
                taffy::LengthPercentageAuto::length(a.get_val().caption_bottom)
            }));
            root.align_items(align_center());
            content.align_items(align_center());
        }
    }
    if matches!(kind, Kind::Header | Kind::Footer) {
        let a = f.clone();
        root.layout_order(&b.cell([a.dependency()], move || a.get_val().order));
    }
    if kind == Kind::Footer {
        let t = theme.tokens.clone();
        root.surface_mut().color(b.value([t.dependency()], move || {
            Brush::Solid(alpha(t.get_val().muted, 0.5))
        }));
    }
    let t = theme.tokens.clone();
    let a = f.clone();
    let direction = presentation.direction.map(LayoutDirectionReading::source);
    let deps = [t.dependency(), a.dependency()]
        .into_iter()
        .chain(direction.as_ref().map(|source| source.dependency()));
    ctx.provide_default_text_style(
        root.id(),
        b.value(deps, move || TextStyle {
            family: None,
            font_size: matches!(kind, Kind::Table | Kind::Caption).then_some(14.0),
            line_height: matches!(kind, Kind::Table | Kind::Caption).then_some(20.0.into()),
            weight: if kind == Kind::Head || kind == Kind::Footer || a.get_val().footer {
                Some(TextWeight::MEDIUM)
            } else {
                None
            },
            color: match kind {
                Kind::Caption => Some(Brush::Solid(t.get_val().muted_foreground)),
                Kind::Table | Kind::Head => Some(Brush::Solid(t.get_val().foreground)),
                _ => None,
            },
            direction: direction
                .as_ref()
                .and_then(|source| source.get_val())
                .or_else(|| {
                    (a.get_val().direction == LayoutDirection::Rtl).then_some(LayoutDirection::Rtl)
                })
                .map(paragraph_direction),
            ..Default::default()
        }),
    )?;
    Ok(())
}
