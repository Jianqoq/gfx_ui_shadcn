//! Source recipes and retained row color transitions; layout constraints belong to context.
use super::{
    CellAlign, TableHeadScope,
    context::{CAPTION_MARGIN_TOP, Kind, Part, Scope},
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
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{self, Display, Position},
    prelude::*,
    semantics::{SemanticRole, SemanticTableSource},
    text::{TextAlign, TextStyle, TextWeight},
    var::StateCell,
};

pub(super) const TABLE_LINE_HEIGHT: f32 = 20.0;

pub(super) struct Presentation<'a> {
    pub selected: Option<&'a StateCell<bool>>,
    pub hover: &'a StateCell<bool>,
    pub selectors: Option<&'a selectors::Part>,
    pub direction: Option<&'a LayoutDirectionReading>,
    pub scope: &'a StateCell<Scope>,
    pub head_scope: Option<&'a StateCell<TableHeadScope>>,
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

pub(super) fn cell_inline_padding(checkbox: bool, collapsed_width: Option<f32>) -> [f32; 2] {
    let pads = [8.0, if checkbox { 0.0 } else { 8.0 }];
    let width: f32 = pads.into_iter().sum();
    let scale = collapsed_width.map_or(1.0, |limit| limit.min(width) / width);
    pads.map(|pad| pad * scale)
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
    if kind.column() {
        // Track declarations participate in the formatter without adding a visible or hit box.
        root.position(absolute()).width(px(0.0)).height(px(0.0));
        root.clip_children(true)
            .exclude_from_semantics()
            .set_pointer_events(PointerEvents::None);
        content.exclude_from_semantics();
        return Ok(());
    }
    let b = &part.bindings;
    let f = part.facts();
    let table_element = match kind {
        Kind::Table => Some(&mut *content),
        Kind::Row | Kind::Head | Kind::Cell => Some(&mut *root),
        _ => None,
    };
    if let Some(element) = table_element {
        let facts = f.clone();
        element
            .semantics_handle()
            .set_table_part(SemanticTableSource::computed(move || {
                facts.get_val().table_part
            }));
    }
    let declared_direction = presentation.direction.map(LayoutDirectionReading::source);
    let content_wrapping = kind.cell().then(|| {
        let scope = presentation.scope.clone();
        b.cell([scope.dependency()], move || {
            scope.get_val().content_wrapping
        })
    });
    let content_direction = declared_direction.as_ref().map(|declared| {
        let declared = declared.clone();
        let grid = f.clone();
        b.cell([declared.dependency(), grid.dependency()], move || {
            declared.get_val().unwrap_or(grid.get_val().direction)
        })
    });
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
        Kind::Column | Kind::ColumnGroup => unreachable!("track declarations are configured above"),
        Kind::Table => {
            content
                .semantic_role(SemanticRole::Table)
                .display(Display::Grid);
            let a = f.clone();
            content.semantic_item_count(&b.cell([a.dependency()], move || a.get_val().rows));
            let a = f.clone();
            content.width(&b.cell([a.dependency()], move || {
                let f = a.get_val();
                if f.captioned && !f.column_collapse {
                    taffy::Dimension::min_content()
                } else {
                    taffy::Dimension::length(f.width.unwrap_or(0.0))
                }
            }));
            let a = f.clone();
            content.min_width(&b.cell([a.dependency()], move || {
                let f = a.get_val();
                // The grid uses the larger of the column budget and the captions' min-content.
                taffy::LengthPercentageAuto::length(if f.captioned {
                    f.width.unwrap_or(0.0)
                } else {
                    0.0
                })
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
                taffy::LengthPercentage::length(a.get_val().bottom)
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
            // Chromium suppresses only paint when every column in the span is collapsed.
            // The original cell and its overflow controls still take part in hit testing.
            let allocation = f.clone();
            root.surface_mut()
                .opacity(&b.cell([allocation.dependency()], move || {
                    if allocation.get_val().fully_collapsed {
                        0.0
                    } else {
                        1.0
                    }
                }));
            let flow = content_direction.as_ref().unwrap().clone();
            let layout_flow = flow.clone();
            let justify = b.cell([flow.dependency()], move || {
                justify_cell(kind, align, flow.get_val())
            });
            let scope = presentation.scope.clone();
            let grid = f.clone();
            let full_inline = b.cell([scope.dependency(), grid.dependency()], move || {
                scope
                    .get_val()
                    .uses_allocated_inline_width(grid.get_val().in_table)
            });
            let scope = presentation.scope.clone();
            let grid = f.clone();
            let block_flow = b.cell([scope.dependency(), grid.dependency()], move || {
                grid.get_val().in_table && scope.get_val().block_flow
            });
            let flow = block_flow.clone();
            content.display(&b.cell([flow.dependency()], move || {
                if flow.get_val() {
                    Display::FlowRoot
                } else {
                    Display::Flex
                }
            }));
            let source = presentation.selectors.unwrap().facts();
            let semantics = root.semantics_handle();
            semantics.set_name_from_descendant_text(true);
            if let Some(scope) = presentation.head_scope {
                let scope = scope.clone();
                let inferred = source.clone();
                let role = b.cell([scope.dependency(), inferred.dependency()], move || {
                    let row = match scope.get_val() {
                        TableHeadScope::Auto => inferred.get_val().row_header,
                        TableHeadScope::Row | TableHeadScope::RowGroup => true,
                        TableHeadScope::Column | TableHeadScope::ColumnGroup => false,
                    };
                    if row {
                        SemanticRole::RowHeader
                    } else {
                        SemanticRole::ColumnHeader
                    }
                });
                b.watch(role.as_state(), move |role| semantics.set_role(role));
            } else {
                semantics.set_role(SemanticRole::Cell);
            }
            let allocation = f.clone();
            let cross_alignment = b.cell([allocation.dependency()], move || {
                if allocation.get_val().expanded_width.is_some() {
                    // Reflow may make a cell's new content taller than its original row.
                    // Start at the inset instead of centering into the preceding row.
                    taffy::AlignItems::SAFE_CENTER
                } else {
                    align_center()
                }
            });
            root.flex_direction(flex_row())
                .align_items(&cross_alignment)
                .layout_direction(&layout_flow)
                .justify_content(&justify);
            let enabled = full_inline.clone();
            content.justify_content(&justify).layout_direction(&b.cell(
                [enabled.dependency(), layout_flow.dependency()],
                move || {
                    if enabled.get_val() {
                        layout_flow.get_val()
                    } else {
                        LayoutDirection::Ltr
                    }
                },
            ));
            let style_source = source.clone();
            let allocation = f.clone();
            let pads = b.cell(
                [style_source.dependency(), allocation.dependency()],
                move || {
                    let facts = allocation.get_val();
                    let checkbox = style_source.get_val().checkbox;
                    let original = cell_inline_padding(checkbox, None);
                    let used = cell_inline_padding(
                        checkbox,
                        if facts.expanded_width.is_some() {
                            facts.width
                        } else {
                            None
                        },
                    );
                    // Keep content positioned after its inline padding even when the projected
                    // box becomes narrower than that padding.
                    let spare_left = original[0] - used[0];
                    // The narrow view clamps the available content width to zero at the
                    // original left inset. This is also the physical RTL alignment edge.
                    (used, [spare_left, -spare_left])
                },
            );
            let left = pads.clone();
            let right = pads.clone();
            root.pad_left(&b.cell([left.dependency()], move || {
                taffy::LengthPercentage::length(left.get_val().0[0])
            }))
            .pad_right(&b.cell([right.dependency()], move || {
                taffy::LengthPercentage::length(right.get_val().0[1])
            }));
            let left = pads.clone();
            content
                .margin_left(&b.cell([left.dependency()], move || {
                    taffy::LengthPercentageAuto::length(left.get_val().1[0])
                }))
                .margin_right(&b.cell([pads.dependency()], move || {
                    taffy::LengthPercentageAuto::length(pads.get_val().1[1])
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
                    .map_or(taffy::Dimension::auto(), taffy::Dimension::length)
            }));
            if kind == Kind::Head {
                let a = f.clone();
                root.min_height(&b.cell([a.dependency()], move || {
                    taffy::LengthPercentageAuto::length(if a.get_val().height.is_none() {
                        40.0
                    } else {
                        0.0
                    })
                }));
            }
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
            content.width(&b.cell([full_inline.dependency()], move || {
                if full_inline.get_val() {
                    taffy::Dimension::percent(1.0)
                } else {
                    taffy::Dimension::max_content()
                }
            }));
            let a = f.clone();
            content.height(&b.cell([a.dependency()], move || {
                if a.get_val().resolve_content_block_percentages {
                    taffy::Dimension::percent(1.0)
                } else {
                    taffy::Dimension::auto()
                }
            }));
            let a = f.clone();
            content.align_items(&b.cell([a.dependency()], move || {
                if a.get_val().resolve_content_block_percentages {
                    taffy::AlignItems::SAFE_CENTER
                } else {
                    taffy::AlignItems::STRETCH
                }
            }));
            let a = f.clone();
            content.align_content(&b.cell([a.dependency(), block_flow.dependency()], move || {
                if block_flow.get_val() && a.get_val().resolve_content_block_percentages {
                    taffy::AlignContent::SAFE_CENTER
                } else {
                    taffy::AlignContent::NORMAL
                }
            }));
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
            root.semantics_handle().set_name_from_descendant_text(true);
            let a = f.clone();
            root.width(&b.cell([a.dependency()], move || {
                if a.get_val().in_table {
                    taffy::Dimension::auto()
                } else {
                    taffy::Dimension::percent(1.0)
                }
            }));
            let a = f.clone();
            root.layout_order(&b.cell(
                [a.dependency()],
                move || {
                    if a.get_val().in_table { 2 } else { 0 }
                },
            ));
            let a = f.clone();
            root.margin_top(&b.cell([a.dependency()], move || {
                let f = a.get_val();
                taffy::LengthPercentageAuto::length(if f.in_table {
                    CAPTION_MARGIN_TOP + f.top
                } else {
                    0.0
                })
            }));
            root.align_items(align_center());
            content
                .layout_direction(content_direction.as_ref().unwrap())
                // Text aligns its individual rows against the caption's available width.
                .align_items(taffy::AlignItems::STRETCH);
        }
    }
    if matches!(kind, Kind::Header | Kind::Body | Kind::Footer | Kind::Row) {
        let a = f.clone();
        // The column allocations are outputs. Exclude them from the caption's intrinsic query.
        root.contain_inline_size(&b.cell([a.dependency()], move || a.get_val().captioned));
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
    let deps = [t.dependency(), a.dependency()]
        .into_iter()
        .chain(
            declared_direction
                .as_ref()
                .map(|source| source.dependency()),
        )
        .chain(content_wrapping.as_ref().map(|source| source.dependency()));
    ctx.provide_default_text_style(
        root.id(),
        b.value(deps, move || TextStyle {
            family: None,
            font_size: matches!(kind, Kind::Table | Kind::Caption).then_some(14.0),
            line_height: matches!(kind, Kind::Table | Kind::Caption)
                .then_some(TABLE_LINE_HEIGHT.into()),
            align: if kind == Kind::Caption {
                Some(TextAlign::Center)
            } else if content_wrapping.as_ref().is_some_and(|wrap| wrap.get_val()) {
                let flow = declared_direction
                    .as_ref()
                    .and_then(|source| source.get_val())
                    .unwrap_or(a.get_val().direction);
                Some(match (justify_cell(kind, align, flow), flow) {
                    (taffy::AlignContent::CENTER, _) => TextAlign::Center,
                    (taffy::AlignContent::START, LayoutDirection::Rtl)
                    | (taffy::AlignContent::END, LayoutDirection::Ltr) => TextAlign::Right,
                    _ => TextAlign::Left,
                })
            } else {
                None
            },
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
            direction: declared_direction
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
