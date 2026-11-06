use super::context::{CardPart, Kind, Part};
use crate::{
    layout_direction::LayoutDirection,
    style::Style,
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{self, GridPlacement, GridTemplateComponent, Line},
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
    text::{TextAlign, TextStyle, TextWeight},
};
fn track(fraction: bool) -> GridTemplateComponent<String> {
    GridTemplateComponent::Single(taffy::TrackSizingFunction {
        min: taffy::MinTrackSizingFunction::auto(),
        max: if fraction {
            taffy::MaxTrackSizingFunction::fr(1.0)
        } else {
            taffy::MaxTrackSizingFunction::auto()
        },
    })
}
pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    node: &CardPart,
    theme: &Theme,
    border: bool,
) -> gfx_ui::errors::Result<()> {
    let part = &node.part;
    let kind = part.kind();
    let bindings = &part.bindings;
    let facts = part.facts();
    let flow = node.layout_direction();
    let layout = flow.clone();
    // The authored direction belongs to each retained layout node. Taffy's grid and flex
    // algorithms then resolve logical columns and inline start directly.
    root.layout_direction(&bindings.cell([layout.dependency()], move || {
        layout.get_val().unwrap_or_default()
    }));
    root.display(taffy::Display::Block);
    match kind {
        Kind::Card => {
            let space = spacing(part);
            root.clip_children(true);
            root.display(flex())
                .flex_direction(flex_column())
                .gap(&space);
            let f = facts.clone();
            root.pad_top(&bindings.cell([f.dependency()], move || {
                taffy::LengthPercentage::length(if f.get_val().leading_image {
                    0.0
                } else {
                    f.get_val().spacing
                })
            }));
            let f = facts.clone();
            let style = theme.style.clone();
            root.pad_bottom(
                &bindings.cell([f.dependency(), style.dependency()], move || {
                    taffy::LengthPercentage::length(
                        if style.get_val() == Style::Nova && f.get_val().footer {
                            0.0
                        } else {
                            f.get_val().spacing
                        },
                    )
                }),
            );
            let t = theme.tokens.clone();
            root.surface_mut()
                .color(bindings.value([t.dependency()], move || Brush::Solid(t.get_val().card)));
            let t = theme.tokens.clone();
            root.surface_mut()
                .border_radius(&bindings.cell([t.dependency()], move || {
                    BorderRadius::all(t.get_val().radius * 1.4)
                }));
            let t = theme.tokens.clone();
            root.surface_mut().ring(
                1.0,
                bindings.value([t.dependency()], move || {
                    Brush::Solid(alpha(t.get_val().foreground, 0.1))
                }),
            );
            let style = theme.style.clone();
            root.surface_mut().shadow(
                &bindings.cell([style.dependency()], move || {
                    RectShadow::new(0.0, 1.0, 1.0).outer().strength(
                        if style.get_val() == Style::Vega {
                            1.0
                        } else {
                            0.0
                        },
                    )
                }),
                Color::rgba(0, 0, 0, 0.05),
            );
        }
        Kind::Header => {
            let space = spacing(part);
            root.display(grid())
                .contain_inline_size(true)
                .gap(px(4.0))
                .align_items(align_start())
                .pad_left(&space)
                .pad_right(&space);
            root.grid_auto_rows(vec![taffy::style_helpers::min_content()]);
            let f = facts.clone();
            root.grid_template_columns(bindings.value([f.dependency()], move || {
                if f.get_val().action {
                    vec![track(true), track(false)]
                } else {
                    vec![]
                }
            }));
            let f = facts.clone();
            root.grid_template_rows(bindings.value([f.dependency()], move || {
                if f.get_val().description {
                    vec![track(false), track(false)]
                } else {
                    vec![]
                }
            }));
            root.surface_mut()
                .border_widths(BorderWidths::bottom(if border { 1.0 } else { 0.0 }));
            if border {
                root.pad_bottom(&space);
            } else {
                root.pad_bottom(px(0.0));
            }
            let t = theme.tokens.clone();
            root.surface_mut()
                .border_radius(&bindings.cell([t.dependency()], move || {
                    BorderRadius::top(t.get_val().radius * 1.4)
                }));
        }
        Kind::Action => {
            root.grid_column(Line {
                start: taffy::style_helpers::line(2),
                end: GridPlacement::Auto,
            })
            .grid_row(Line {
                start: taffy::style_helpers::line(1),
                end: GridPlacement::Span(2),
            })
            .align_self(Some(align_start()))
            .justify_self(Some(align_end()));
        }
        Kind::Content => {
            let space = spacing(part);
            root.pad_left(&space).pad_right(&space);
            // The pinned official install transform flattens Vega's questionnaire selector into its
            // unconditional flex-column recipe. Match the installed component, not the raw CSS intent.
            let style = theme.style.clone();
            root.display(&bindings.cell([style.dependency()], move || {
                if style.get_val() == Style::Vega {
                    flex()
                } else {
                    taffy::Display::Block
                }
            }))
            .flex_direction(flex_column());
            let style = theme.style.clone();
            root.gap(&bindings.cell([style.dependency()], move || {
                taffy::LengthPercentage::length(if style.get_val() == Style::Vega {
                    12.0
                } else {
                    0.0
                })
            }));
        }
        Kind::Footer => {
            let space = spacing(part);
            root.display(flex())
                .align_items(align_center())
                .pad_left(&space)
                .pad_right(&space);
            let style = theme.style.clone();
            root.surface_mut()
                .border_widths(&bindings.cell([style.dependency()], move || {
                    BorderWidths::top(if border || style.get_val() == Style::Nova {
                        1.0
                    } else {
                        0.0
                    })
                }));
            let f = facts.clone();
            let style = theme.style.clone();
            root.pad_top(
                &bindings.cell([f.dependency(), style.dependency()], move || {
                    taffy::LengthPercentage::length(if border || style.get_val() == Style::Nova {
                        f.get_val().spacing
                    } else {
                        0.0
                    })
                }),
            );
            let f = facts.clone();
            let style = theme.style.clone();
            root.pad_bottom(
                &bindings.cell([f.dependency(), style.dependency()], move || {
                    taffy::LengthPercentage::length(if style.get_val() == Style::Nova {
                        f.get_val().spacing
                    } else {
                        0.0
                    })
                }),
            );
            let t = theme.tokens.clone();
            root.surface_mut()
                .border_radius(&bindings.cell([t.dependency()], move || {
                    BorderRadius::bottom(t.get_val().radius * 1.4)
                }));
            let style = theme.style.clone();
            let t = theme.tokens.clone();
            root.surface_mut().color(bindings.value(
                [style.dependency(), t.dependency()],
                move || {
                    Brush::Solid(if style.get_val() == Style::Nova {
                        alpha(t.get_val().muted, 0.5)
                    } else {
                        Color::TRANSPARENT
                    })
                },
            ));
        }
        _ => {}
    }
    if matches!(kind, Kind::Header | Kind::Footer) {
        let t = theme.tokens.clone();
        root.surface_mut().border_color(
            bindings.value([t.dependency()], move || Brush::Solid(t.get_val().border)),
        );
    }
    match kind {
        Kind::Card | Kind::Description => {
            let t = theme.tokens.clone();
            let source = bindings.value([t.dependency(), flow.dependency()], move || TextStyle {
                font_size: Some(14.0),
                line_height: Some(20.0),
                align: start_alignment(flow.get_val()),
                color: Some(Brush::Solid(if kind == Kind::Card {
                    t.get_val().card_foreground
                } else {
                    t.get_val().muted_foreground
                })),
                ..Default::default()
            });
            ctx.provide_text_style(root.id(), source)?;
        }
        Kind::Title => {
            let style = theme.style.clone();
            let facts = part.facts();
            let source = bindings.value(
                [style.dependency(), facts.dependency(), flow.dependency()],
                move || {
                    let size = if facts.get_val().small { 14.0 } else { 16.0 };
                    TextStyle {
                        family: Some(FONT_FAMILY),
                        font_size: Some(size),
                        line_height: Some(
                            size * if style.get_val() == Style::Nova {
                                1.375
                            } else {
                                1.5
                            },
                        ),
                        weight: Some(TextWeight::MEDIUM),
                        align: start_alignment(flow.get_val()),
                        ..Default::default()
                    }
                },
            );
            ctx.provide_text_style(root.id(), source)?;
        }
        // These parts inherit the Card's text defaults and may already own an authored
        // TextStyle declaration. Installing a second source here would replace it.
        _ => {}
    }
    Ok(())
}

fn start_alignment(direction: Option<LayoutDirection>) -> Option<TextAlign> {
    direction.map(|direction| match direction {
        LayoutDirection::Ltr => TextAlign::Left,
        LayoutDirection::Rtl => TextAlign::Right,
    })
}

fn spacing(part: &Part) -> gfx_ui::var::DerivedCell<taffy::LengthPercentage> {
    let facts = part.facts();
    part.bindings.cell([facts.dependency()], move || {
        taffy::LengthPercentage::length(facts.get_val().spacing)
    })
}
