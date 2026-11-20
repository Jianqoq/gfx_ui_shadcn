//! The pinned Nova and Vega Bubble rules are identical; palette stays reactive.
use super::{BubbleAlign, BubbleSide, BubbleVariant, context::Part};
use crate::theme::{Mode, Theme, Tokens, alpha, from_oklab, oklab};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{self, LengthPercentageAuto},
    },
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::TextStyle,
    var::StateCell,
};
pub(super) fn group(root: &mut DynChildren) {
    root.flex_direction(flex_column())
        .min_width(px(0.0))
        .gap(px(8.0));
}
pub(super) fn bubble(root: &mut DynChildren, part: &Part, variant: StateCell<BubbleVariant>) {
    let scope = &part.bindings;
    root.width(taffy::Dimension::fit_content())
        .min_width(px(0.0))
        .flex_direction(flex_column())
        .gap(px(4.0));
    root.max_width(&scope.cell([variant.dependency()], move || {
        taffy::LengthPercentageAuto::percent(if variant.get_val() == BubbleVariant::Ghost {
            1.0
        } else {
            0.8
        })
    }));
    let facts = part.facts();
    root.align_self(&scope.cell([facts.dependency()], move || {
        facts.get_val().end.then(align_end)
    }));
}
#[derive(Clone, Copy, PartialEq)]
struct ContentRecipe {
    background: Color,
    foreground: Option<Color>,
    border: Color,
    radius: f32,
    padding_x: f32,
    padding_y: f32,
}
fn content_recipe(t: &Tokens, variant: Option<BubbleVariant>) -> ContentRecipe {
    let background = match variant {
        Some(BubbleVariant::Default) => t.primary,
        Some(BubbleVariant::Secondary) => t.secondary,
        Some(BubbleVariant::Muted) => t.muted,
        Some(BubbleVariant::Tinted) => {
            let [_, a, b] = oklab(t.primary);
            from_oklab(
                [
                    if t.mode == Mode::Dark { 0.3 } else { 0.93 },
                    a * 0.4,
                    b * 0.4,
                ],
                1.0,
            )
        }
        Some(BubbleVariant::Outline) => t.background,
        Some(BubbleVariant::Destructive) => {
            alpha(t.destructive, if t.mode == Mode::Dark { 0.2 } else { 0.1 })
        }
        _ => Color::TRANSPARENT,
    };
    let foreground = match variant {
        Some(BubbleVariant::Default) => Some(t.primary_foreground),
        Some(BubbleVariant::Secondary) => Some(t.secondary_foreground),
        Some(BubbleVariant::Tinted) => Some(t.foreground),
        Some(BubbleVariant::Destructive) => Some(t.destructive),
        _ => None,
    };
    let ghost = variant == Some(BubbleVariant::Ghost);
    ContentRecipe {
        background,
        foreground,
        border: if variant == Some(BubbleVariant::Outline) {
            t.border
        } else {
            Color::TRANSPARENT
        },
        // The official rounded-xl token scales the base radius by 1.4; 1.2 was a wrong token.
        radius: if ghost { 0.0 } else { t.radius * 1.4 },
        padding_x: if ghost { 0.0 } else { 12.0 },
        padding_y: if ghost { 0.0 } else { 8.0 },
    }
}

pub(super) fn content(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
) -> gfx_ui::errors::Result<()> {
    let scope = &part.bindings;
    let facts = part.facts();
    let f = facts.clone();
    root.display(taffy::Display::Block)
        .width(taffy::Dimension::fit_content())
        .max_width(pct(100.0))
        .min_width(px(0.0))
        .clip_children(true);
    root.align_self(&scope.cell([f.dependency()], move || {
        if f.get_val().end {
            Some(align_end())
        } else {
            None
        }
    }));
    let tokens = theme.tokens.clone();
    let recipe = scope.cell([tokens.dependency(), facts.dependency()], move || {
        content_recipe(&tokens.get_val(), facts.get_val().variant)
    });
    let r = recipe.clone();
    let py = scope.cell([r.dependency()], move || {
        taffy::LengthPercentage::length(r.get_val().padding_y)
    });
    let r = recipe.clone();
    let px = scope.cell([r.dependency()], move || {
        taffy::LengthPercentage::length(r.get_val().padding_x)
    });
    root.pad_2sides(&py, &px);
    let r = recipe.clone();
    root.surface_mut()
        .border_widths(BorderWidths::all(1.0))
        .border_radius(&scope.cell([r.dependency()], move || {
            BorderRadius::all(r.get_val().radius)
        }));
    let r = recipe.clone();
    root.surface_mut()
        .color(scope.value([r.dependency()], move || {
            Brush::Solid(r.get_val().background)
        }));
    let r = recipe.clone();
    root.surface_mut()
        .border_color(scope.value([r.dependency()], move || Brush::Solid(r.get_val().border)));
    ctx.provide_default_text_style(
        root.id(),
        scope.value([recipe.dependency()], move || TextStyle {
            font_size: Some(14.0),
            line_height: Some(22.75.into()),
            color: recipe.get_val().foreground.map(Brush::Solid),
            ..Default::default()
        }),
    )?;
    Ok(())
}
pub(super) fn reactions(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    part: &Part,
    theme: &Theme,
    side: StateCell<BubbleSide>,
    align: StateCell<BubbleAlign>,
    height: StateCell<f32>,
) -> gfx_ui::errors::Result<()> {
    let scope = &part.bindings;
    // Match the source z-10 stacking level for both paint and hit testing.
    root.paint_layer(10)
        .position(absolute())
        .width(taffy::Dimension::fit_content())
        .flex_direction(flex_row())
        .align_items(align_center())
        .justify_content(justify_center())
        .flex_shrink(0.0)
        .gap(px(4.0));
    let facts = part.facts();
    let vertical = facts.clone();
    let vertical = scope.cell([vertical.dependency()], move || {
        taffy::LengthPercentage::length(if vertical.get_val().button_descendant {
            0.
        } else {
            2.
        })
    });
    let horizontal = scope.cell([facts.dependency()], move || {
        taffy::LengthPercentage::length(if facts.get_val().button_descendant {
            0.
        } else {
            6.
        })
    });
    root.pad_2sides(&vertical, &horizontal);
    let a = align.clone();
    root.inset_left(&scope.cell([a.dependency()], move || {
        if a.get_val() == BubbleAlign::Start {
            LengthPercentageAuto::length(12.0)
        } else {
            LengthPercentageAuto::auto()
        }
    }));
    root.inset_right(&scope.cell([align.dependency()], move || {
        if align.get_val() == BubbleAlign::End {
            LengthPercentageAuto::length(12.0)
        } else {
            LengthPercentageAuto::auto()
        }
    }));
    let s = side.clone();
    root.inset_top(&scope.cell([s.dependency()], move || {
        if s.get_val() == BubbleSide::Top {
            LengthPercentageAuto::length(0.0)
        } else {
            LengthPercentageAuto::auto()
        }
    }));
    let s = side.clone();
    root.inset_bottom(&scope.cell([s.dependency()], move || {
        if s.get_val() == BubbleSide::Bottom {
            LengthPercentageAuto::length(0.0)
        } else {
            LengthPercentageAuto::auto()
        }
    }));
    root.surface_mut().translate(&scope.cell(
        [height.dependency(), side.dependency()],
        move || {
            Affine::translate((
                0.0,
                f64::from(height.get_val())
                    * if side.get_val() == BubbleSide::Top {
                        -0.75
                    } else {
                        0.75
                    },
            ))
        },
    ));
    let tokens = theme.tokens.clone();
    root.surface_mut()
        .border_radius(BorderRadius::all(9999.0))
        .color(scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().muted)
        }));
    let tokens = theme.tokens.clone();
    root.surface_mut().ring(
        3.0,
        scope.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().card)
        }),
    );
    ctx.provide_default_text_style(
        root.id(),
        TextStyle {
            font_size: Some(14.0),
            line_height: Some(20.0.into()),
            ..Default::default()
        },
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn content_recipes_match_independent_official_browser_colors_and_geometry() {
        let scenes: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../tests/fixtures/bubbles-browser.json"))
                .unwrap();
        let mut checked = 0;
        for scene in scenes {
            let tokens = Tokens::neutral(if scene["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            });
            for node in scene["nodes"].as_array().unwrap() {
                let id = node["id"].as_str().unwrap();
                if !id.ends_with("-content") {
                    continue;
                }
                let variant = match id.split('-').next().unwrap() {
                    "default" => BubbleVariant::Default,
                    "secondary" => BubbleVariant::Secondary,
                    "muted" => BubbleVariant::Muted,
                    "tinted" => BubbleVariant::Tinted,
                    "outline" => BubbleVariant::Outline,
                    "ghost" => BubbleVariant::Ghost,
                    "destructive" => BubbleVariant::Destructive,
                    _ => unreachable!(),
                };
                let r = content_recipe(&tokens, Some(variant));
                assert_eq!(
                    format!("{}px", r.radius),
                    node["radius"].as_str().unwrap(),
                    "source radius {id}"
                );
                let source_padding: Vec<f32> = node["padding"]
                    .as_str()
                    .unwrap()
                    .split_whitespace()
                    .map(|v| v.trim_end_matches("px").parse().unwrap())
                    .collect();
                assert_eq!(
                    r.padding_y, source_padding[0],
                    "source vertical padding {id}"
                );
                assert_eq!(
                    r.padding_x,
                    *source_padding.get(1).unwrap_or(&source_padding[0]),
                    "source horizontal padding {id}"
                );
                for (color, key) in [
                    (r.background, "backgroundRgba"),
                    (r.foreground.unwrap_or(tokens.foreground), "colorRgba"),
                ] {
                    let source: Vec<f64> = node[key]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|n| n.as_f64().unwrap())
                        .collect();
                    assert!(
                        (f64::from(color.a) - source[3]).abs() <= 1.0,
                        "source alpha {id} {key}"
                    );
                    // Canvas unpremultiplication quantizes low-alpha RGB. Compare the actual stored coverage.
                    for (actual, expected) in
                        [color.r, color.g, color.b].into_iter().zip(source.iter())
                    {
                        assert!(
                            (f64::from(actual) * f64::from(color.a) / 255.0
                                - expected * source[3] / 255.0)
                                .abs()
                                <= 1.0,
                            "source color {id} {key}: {color:?} {source:?}"
                        );
                    }
                }
                checked += 1;
            }
        }
        assert_eq!(checked, 56);
    }
}
