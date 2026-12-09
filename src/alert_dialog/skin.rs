//! Installed Alert Dialog recipes. Actual ancestors and native Taffy choose the layout.
use crate::{
    popup_parts::{Kind, Part},
    prose::description_wrap,
    style::Style,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, SvgChildPlacement, SvgDescendantStyle},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::{self, GridPlacement, GridTemplateComponent, Line},
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::{SemanticRole, SemanticText},
    text::{TextAlign, TextStyle, TextWeight, TextWrap},
    var::{DerivedCell, StateCell},
};
fn track(fraction: bool) -> GridTemplateComponent<String> {
    GridTemplateComponent::Single(taffy::TrackSizingFunction {
        // Tailwind grid-cols-2 uses minmax(0,1fr); auto would let a long action widen one track.
        min: if fraction {
            taffy::MinTrackSizingFunction::length(0.0)
        } else {
            taffy::MinTrackSizingFunction::auto()
        },
        max: if fraction {
            taffy::MaxTrackSizingFunction::fr(1.0)
        } else {
            taffy::MaxTrackSizingFunction::auto()
        },
    })
}
fn placement(column: Option<i16>, span: Option<u16>) -> Line<GridPlacement> {
    Line {
        start: column.map_or(GridPlacement::Auto, taffy::style_helpers::line),
        end: span.map_or(GridPlacement::Auto, GridPlacement::Span),
    }
}
pub(super) fn container(
    ctx: &mut BuildContext,
    root: &mut Box<DynChildren>,
    part: &Part,
    theme: &Theme,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    let facts = part.facts();
    match part.kind() {
        Kind::Header => {
            root.display(grid());
            let f = facts.clone();
            root.grid_template_rows(b.value([f.dependency()], move || {
                if f.get_val().media
                    && !(f.get_val().grouped && !f.get_val().small && f.get_val().wide)
                {
                    vec![track(false), track(false), track(true)]
                } else {
                    vec![track(false), track(true)]
                }
            }));
            root.gap(px(6.0));
            let (f, s) = (facts.clone(), theme.style.clone());
            root.gap_width(&b.cell([f.dependency(), s.dependency()], move || {
                taffy::LengthPercentage::length(if f.get_val().media {
                    if s.get_val() == Style::Nova {
                        16.0
                    } else {
                        24.0
                    }
                } else {
                    6.0
                })
            }));
            let f = facts.clone();
            let alignment = b.cell([f.dependency()], move || {
                if f.get_val().grouped && !f.get_val().small && f.get_val().wide {
                    align_start()
                } else {
                    align_center()
                }
            });
            root.align_items(&alignment).justify_items(&alignment);
            let f = facts.clone();
            ctx.provide_default_text_style(
                root.id(),
                b.value([f.dependency()], move || TextStyle {
                    align: Some(
                        if f.get_val().grouped && !f.get_val().small && f.get_val().wide {
                            TextAlign::Left
                        } else {
                            TextAlign::Center
                        },
                    ),
                    ..Default::default()
                }),
            )?;
        }
        Kind::Footer => {
            let f = facts.clone();
            root.display(&b.cell([f.dependency()], move || {
                if f.get_val().small {
                    taffy::Display::Grid
                } else {
                    taffy::Display::Flex
                }
            }));
            let f = facts.clone();
            root.grid_template_columns(b.value([f.dependency()], move || {
                if f.get_val().small {
                    vec![track(true), track(true)]
                } else {
                    Vec::new()
                }
            }));
            let f = facts.clone();
            root.flex_direction(&b.cell([f.dependency()], move || {
                if f.get_val().wide {
                    taffy::FlexDirection::Row
                } else {
                    taffy::FlexDirection::ColumnReverse
                }
            }));
            let f = facts.clone();
            root.justify_content(&b.cell([f.dependency()], move || {
                if f.get_val().wide {
                    taffy::JustifyContent::FLEX_END
                } else {
                    taffy::JustifyContent::NORMAL
                }
            }));
            root.gap(px(8.0));
            let s = theme.style.clone();
            let pad = b.cell([s.dependency()], move || {
                taffy::LengthPercentage::length(if s.get_val() == Style::Nova {
                    16.0
                } else {
                    0.0
                })
            });
            root.pad(&pad);
            let s = theme.style.clone();
            let margin = b.cell([s.dependency()], move || {
                taffy::LengthPercentageAuto::length(if s.get_val() == Style::Nova {
                    -16.0
                } else {
                    0.0
                })
            });
            root.margin_left(&margin)
                .margin_right(&margin)
                .margin_bottom(&margin);
            let s = theme.style.clone();
            root.surface_mut()
                .border_widths(&b.cell([s.dependency()], move || {
                    BorderWidths::top(if s.get_val() == Style::Nova { 1.0 } else { 0.0 })
                }));
            let t = theme.tokens.clone();
            root.surface_mut()
                .border_color(b.value([t.dependency()], move || Brush::Solid(t.get_val().border)));
            let (s, t) = (theme.style.clone(), theme.tokens.clone());
            root.surface_mut()
                .color(b.value([s.dependency(), t.dependency()], move || {
                    Brush::Solid(if s.get_val() == Style::Nova {
                        alpha(t.get_val().muted, 0.5)
                    } else {
                        Color::TRANSPARENT
                    })
                }));
            let (s, t) = (theme.style.clone(), theme.tokens.clone());
            root.surface_mut().border_radius(&b.cell(
                [s.dependency(), t.dependency()],
                move || {
                    if s.get_val() == Style::Nova {
                        BorderRadius::bottom(t.get_val().radius * 1.4)
                    } else {
                        BorderRadius::all(0.0)
                    }
                },
            ));
        }
        Kind::Media => {
            root.align_items(align_center())
                .justify_content(justify_center())
                .margin_bottom(px(8.0));
            let s = theme.style.clone();
            let size = b.cell([s.dependency()], move || {
                taffy::Dimension::length(if s.get_val() == Style::Nova {
                    40.0
                } else {
                    64.0
                })
            });
            root.width(&size).height(&size);
            let f = facts.clone();
            root.grid_row(b.value([f.dependency()], move || {
                if f.get_val().grouped && !f.get_val().small && f.get_val().wide {
                    placement(None, Some(2))
                } else {
                    placement(None, None)
                }
            }));
            let t = theme.tokens.clone();
            root.surface_mut()
                .color(b.value([t.dependency()], move || Brush::Solid(t.get_val().muted)));
            let t = theme.tokens.clone();
            root.surface_mut()
                .border_radius(&b.cell([t.dependency()], move || {
                    BorderRadius::all(t.get_val().radius * 0.8)
                }));
        }
        _ => unreachable!("container recipe requires a container part"),
    }
    Ok(())
}
pub(super) fn media_svg(
    ctx: &mut BuildContext,
    owner: ElementId,
    part: &Part,
    theme: &Theme,
) -> gfx_ui::errors::Result<DerivedCell<SvgChildPlacement>> {
    ctx.provide_svg_descendant_style(
        owner,
        SvgDescendantStyle {
            inherit_current_color: true,
            ..Default::default()
        },
    )?;
    let style = theme.style.clone();
    Ok(part.bindings.cell([style.dependency()], move || {
        let size = if style.get_val() == Style::Nova {
            24.0
        } else {
            32.0
        };
        // Match the direct unsized SVG selector without changing a caller's dimensions.
        SvgChildPlacement {
            fallback_size: Some([size, size]),
            ..Default::default()
        }
    }))
}

pub(super) fn text(
    ctx: &mut BuildContext,
    root: &mut impl StyleExt,
    part: &Part,
    theme: &Theme,
    name: impl Into<SemanticText>,
    viewport: &StateCell<f32>,
) -> gfx_ui::errors::Result<()> {
    let b = &part.bindings;
    let title = part.kind() == Kind::Title;
    root.accessible_name(name).semantic_role(if title {
        SemanticRole::Heading
    } else {
        SemanticRole::Paragraph
    });
    let style = theme.style.clone();
    let tokens = theme.tokens.clone();
    let viewport = viewport.clone();
    // Apply typography to the part so plain text and authored inline children inherit
    // the same source recipe and keep caller-authored typography overrides.
    ctx.provide_default_text_style(
        root.id(),
        b.value(
            [
                style.dependency(),
                tokens.dependency(),
                viewport.dependency(),
            ],
            move || {
                let (size, line_height, color) = if title {
                    let (size, height) = match style.get_val() {
                        Style::Nova => (16.0, 24.0),
                        _ => (18.0, 28.0),
                    };
                    (size, height, tokens.get_val().popover_foreground)
                } else {
                    (14.0, 20.0, tokens.get_val().muted_foreground)
                };
                TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(size),
                    line_height: Some(line_height.into()),
                    weight: title.then_some(TextWeight::MEDIUM),
                    wrap: (!title).then_some(TextWrap::Word),
                    wrap_style: (!title).then(|| description_wrap(viewport.get_val())),
                    color: Some(Brush::Solid(color)),
                    ..Default::default()
                }
            },
        ),
    )?;
    if title {
        root.semantic_heading_level(std::num::NonZeroUsize::new(2).unwrap());
        let f = part.facts();
        root.grid_column(b.value([f.dependency()], move || {
            placement(
                if f.get_val().grouped
                    && !f.get_val().small
                    && f.get_val().wide
                    && f.get_val().content_media
                {
                    Some(2)
                } else {
                    None
                },
                None,
            )
        }));
    }
    Ok(())
}
