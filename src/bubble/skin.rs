//! The pinned Nova and Vega Bubble rules are identical; palette stays reactive.
use super::{
    BubbleAlign, BubbleContentSurface, BubbleSide, BubbleVariant, content::is_action, context::Part,
};
use crate::{
    data::SourceElement,
    interaction::VisualObservers,
    layout_direction::LayoutDirection,
    motion,
    style::ControlColors,
    theme::{Mode, Theme, Tokens, alpha, from_oklab, mix_oklch, oklab},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{self, LengthPercentageAuto},
    },
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    text::{TextAlign, TextAlignDirection, TextColorReading, TextStyle, TextWrap},
    var::StateCell,
};
fn text_direction(direction: Option<LayoutDirection>) -> Option<TextAlignDirection> {
    direction.map(|direction| match direction {
        LayoutDirection::Ltr => TextAlignDirection::Ltr,
        LayoutDirection::Rtl => TextAlignDirection::Rtl,
    })
}
pub(super) fn group(root: &mut DynChildren, part: &Part) {
    part.bind_direction(root);
    root.position(taffy::Position::Static)
        .flex_direction(flex_column())
        .min_width(px(0.0))
        .gap(px(8.0));
}
pub(super) fn bubble(root: &mut DynChildren, part: &Part) {
    part.bind_direction(root);
    let scope = &part.indexed.bindings;
    root.position(relative())
        .width(taffy::Dimension::fit_content())
        .min_width(px(0.0))
        .flex_direction(flex_column())
        .gap(px(4.0));
    let facts = part.facts();
    let width_facts = facts.clone();
    // The recorded variant attribute controls the width selector. Parent recipe classes
    // are authored independently by the variant prop and still style the direct child.
    root.max_width(&scope.cell([width_facts.dependency()], move || {
        taffy::LengthPercentageAuto::percent(if width_facts.get_val().full_width {
            1.0
        } else {
            0.8
        })
    }));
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
        Some(BubbleVariant::Tinted) => tinted(t, 0.93, 0.30, 0.4),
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

fn tinted(tokens: &Tokens, light: f64, dark: f64, chroma: f64) -> Color {
    let [_, a, b] = oklab(tokens.primary);
    let l = if tokens.mode == Mode::Dark {
        dark
    } else {
        light
    };
    from_oklab([l, a * chroma, b * chroma], 1.0)
}

fn action_colors(
    tokens: &Tokens,
    variant: Option<BubbleVariant>,
    inherited: Color,
    hovered: bool,
    focused: bool,
) -> ControlColors {
    let recipe = content_recipe(tokens, variant);
    let dark = tokens.mode == Mode::Dark;
    let background = if hovered {
        match variant {
            Some(BubbleVariant::Default) => alpha(tokens.primary, 0.8),
            Some(BubbleVariant::Secondary) => mix_oklch(tokens.secondary, tokens.foreground, 0.05),
            Some(BubbleVariant::Muted) => mix_oklch(tokens.muted, tokens.foreground, 0.05),
            Some(BubbleVariant::Tinted) => tinted(tokens, 0.88, 0.35, 0.5),
            Some(BubbleVariant::Outline) if dark => alpha(tokens.input, 0.3),
            Some(BubbleVariant::Outline) => tokens.muted,
            Some(BubbleVariant::Ghost) if dark => alpha(tokens.muted, 0.5),
            Some(BubbleVariant::Ghost) => tokens.muted,
            Some(BubbleVariant::Destructive) => {
                alpha(tokens.destructive, if dark { 0.3 } else { 0.2 })
            }
            None => recipe.background,
        }
    } else {
        recipe.background
    };
    let exposes_foreground =
        hovered && matches!(variant, Some(BubbleVariant::Outline | BubbleVariant::Ghost));
    ControlColors {
        background,
        foreground: if exposes_foreground {
            tokens.foreground
        } else {
            recipe.foreground.unwrap_or(inherited)
        },
        border: if focused { tokens.ring } else { recipe.border },
        ring: Color::TRANSPARENT,
    }
}

pub(super) fn content(
    ctx: &mut BuildContext,
    root: &mut impl BubbleContentSurface,
    part: &Part,
    theme: &Theme,
    render: Option<(&VisualObservers, &TextColorReading)>,
) -> gfx_ui::errors::Result<()> {
    part.bind_direction(root);
    let scope = &part.indexed.bindings;
    let facts = part.facts();
    let f = facts.clone();
    // Ordinary authored captions need a native text scope to appear in platform accessibility.
    root.bubble_surface_mut()
        .semantics_handle()
        .set_name_from_descendant_text(true);
    // The native surface owns paint/input clipping. Preserve text's intrinsic block height
    // while excluding overflow from the surrounding layout's scrollable bounds.
    root.position(taffy::Position::Static)
        .display(taffy::Display::Block)
        .overflow_x(taffy::Overflow::Clip)
        .overflow_y(taffy::Overflow::Clip)
        .width(taffy::Dimension::fit_content())
        .max_width(pct(100.0))
        .min_width(px(0.0));
    root.align_self(&scope.cell([f.dependency()], move || {
        if f.get_val().end {
            Some(align_end())
        } else {
            None
        }
    }));
    let tokens = theme.tokens.clone();
    let recipe_facts = facts.clone();
    let recipe = scope.cell(
        [tokens.dependency(), recipe_facts.dependency()],
        move || content_recipe(&tokens.get_val(), recipe_facts.get_val().variant),
    );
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
    root.bubble_surface_mut()
        .clip_positioned_overflow(true)
        .border_widths(BorderWidths::all(1.0))
        .border_radius(&scope.cell([r.dependency()], move || {
            BorderRadius::all(r.get_val().radius)
        }));

    let owner = root.id();
    let direction = part.direction();
    if let Some((observers, reader)) = render {
        let inherited = reader.source();
        let tokens = theme.tokens.clone();
        let hover = observers.hover.hovered.clone();
        let focus = observers.focused.clone();
        let target_facts = facts.clone();
        let policy = theme.motion.clone();
        let target = scope.cell(
            [
                tokens.dependency(),
                hover.dependency(),
                focus.dependency(),
                inherited.dependency(),
                target_facts.dependency(),
                policy.dependency(),
            ],
            move || {
                let tokens = tokens.get_val();
                let facts = target_facts.get_val();
                let interactive = is_action(facts.content_element);
                let inherited = match inherited.get_ref().as_ref() {
                    Some(Brush::Solid(color)) => *color,
                    _ => tokens.foreground,
                };
                (
                    action_colors(
                        &tokens,
                        facts.variant,
                        inherited,
                        interactive && hover.get_val(),
                        interactive && focus.get_val(),
                    ),
                    if interactive {
                        policy.get_val()
                    } else {
                        MotionPolicy::Instant
                    },
                    motion::STANDARD,
                )
            },
        );
        let paint = motion::bind_target(ctx, owner, scope, target.as_state());
        let p = paint.clone();
        let surface = root.bubble_surface_mut();
        surface.color(scope.value([p.dependency()], move || {
            Brush::Solid(p.get_val().background)
        }));
        let p = paint.clone();
        surface
            .border_color(scope.value([p.dependency()], move || Brush::Solid(p.get_val().border)));

        let ring_facts = facts.clone();
        let focus = observers.focused.clone();
        let width = scope.cell([ring_facts.dependency(), focus.dependency()], move || {
            if is_action(ring_facts.get_val().content_element) && focus.get_val() {
                3.0
            } else {
                0.0
            }
        });
        let tokens = theme.tokens.clone();
        surface.ring(
            &width,
            scope.value([tokens.dependency()], move || {
                Brush::Solid(alpha(tokens.get_val().ring, 0.5))
            }),
        );

        if let Some(caption) = root.bubble_caption_mut() {
            let p = paint.clone();
            caption.font_size(14.0).line_height(22.75).color(
                scope.value([p.dependency()], move || {
                    Brush::Solid(p.get_val().foreground)
                }),
            );
        }
        ctx.provide_default_text_style(
            owner,
            scope.value(
                [
                    paint.dependency(),
                    facts.dependency(),
                    direction.dependency(),
                ],
                move || TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(22.75.into()),
                    wrap: Some(TextWrap::BreakWord),
                    align: (facts.get_val().content_element == Some(SourceElement::Button))
                        .then_some(TextAlign::Left),
                    align_direction: text_direction(direction.get_val()),
                    color: Some(Brush::Solid(paint.get_val().foreground)),
                    ..Default::default()
                },
            ),
        )?;
    } else {
        let r = recipe.clone();
        root.bubble_surface_mut()
            .color(scope.value([r.dependency()], move || {
                Brush::Solid(r.get_val().background)
            }));
        let r = recipe.clone();
        root.bubble_surface_mut()
            .border_color(scope.value([r.dependency()], move || Brush::Solid(r.get_val().border)));
        ctx.provide_default_text_style(
            owner,
            scope.value([recipe.dependency(), direction.dependency()], move || {
                TextStyle {
                    font_size: Some(14.0),
                    line_height: Some(22.75.into()),
                    wrap: Some(TextWrap::BreakWord),
                    align_direction: text_direction(direction.get_val()),
                    color: recipe.get_val().foreground.map(Brush::Solid),
                    ..Default::default()
                }
            }),
        )?;
    }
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
    part.bind_direction(root);
    let scope = &part.indexed.bindings;
    // Plain reaction counts are exposed as text alongside any authored controls.
    root.semantics_handle().set_name_from_descendant_text(true);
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
    let direction = part.direction();
    ctx.provide_default_text_style(
        root.id(),
        scope.value([direction.dependency()], move || TextStyle {
            font_size: Some(14.0),
            line_height: Some(20.0.into()),
            align_direction: text_direction(direction.get_val()),
            ..Default::default()
        }),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn action_recipes_match_pinned_chrome_in_every_variant_and_state() {
        use sha2::{Digest, Sha256};

        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/bubble-content-action-browser.json"
        ))
        .unwrap();
        let package = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for (path, expected) in fixture["sources"].as_object().unwrap() {
            let digest = Sha256::digest(std::fs::read(package.join(path)).unwrap());
            assert_eq!(format!("{digest:x}"), expected.as_str().unwrap(), "{path}");
        }

        let mut checked = 0;
        for profile in fixture["profiles"].as_array().unwrap() {
            let mode = if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            };
            let tokens = Tokens::neutral(mode);
            let transition = &profile["transition"];
            assert_eq!(transition[1], "0.15s");
            assert_eq!(transition[2], "cubic-bezier(0.4, 0, 0.2, 1)");
            assert!(!transition[0].as_str().unwrap().contains("box-shadow"));

            let compare = |data: &serde_json::Value, variant, state, hovered, focused| {
                let actual =
                    action_colors(&tokens, Some(variant), tokens.foreground, hovered, focused);
                let expected = data[state].as_array().unwrap();
                for (color, rgba) in [actual.background, actual.foreground, actual.border]
                    .into_iter()
                    .zip(expected)
                {
                    let channels = rgba.as_array().unwrap();
                    let alpha = channels[3].as_f64().unwrap();
                    assert!(
                        (f64::from(color.a) - alpha).abs() <= 1.,
                        "{mode:?} {variant:?} {state}"
                    );
                    // Chrome's canvas rounds the stored premultiplied color before readback.
                    for (channel, expected) in [color.r, color.g, color.b].into_iter().zip(channels)
                    {
                        let error = (f64::from(channel) * f64::from(color.a)
                            - expected.as_f64().unwrap() * alpha)
                            .abs()
                            / 255.0;
                        assert!(
                            error <= 1.,
                            "{mode:?} {variant:?} {state}: {color:?} vs {rgba}"
                        );
                    }
                }
            };

            for variant in profile["variants"].as_array().unwrap() {
                let v = match variant["variant"].as_str().unwrap() {
                    "default" => BubbleVariant::Default,
                    "secondary" => BubbleVariant::Secondary,
                    "muted" => BubbleVariant::Muted,
                    "tinted" => BubbleVariant::Tinted,
                    "outline" => BubbleVariant::Outline,
                    "ghost" => BubbleVariant::Ghost,
                    "destructive" => BubbleVariant::Destructive,
                    other => panic!("unexpected Bubble variant {other}"),
                };
                compare(variant, v, "idle", false, false);
                compare(variant, v, "hover", true, false);
                compare(variant, v, "focus", false, true);
                assert!(
                    variant["focusShadow"]
                        .as_str()
                        .unwrap()
                        .contains("/ 0.5) 0px 0px 0px 3px")
                );
                checked += 3;
            }
            for element in profile["exceptions"].as_array().unwrap() {
                compare(element, BubbleVariant::Default, "idle", false, false);
                compare(element, BubbleVariant::Default, "hover", true, false);
                checked += 2;
            }
        }
        assert_eq!(checked, 100);
    }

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
