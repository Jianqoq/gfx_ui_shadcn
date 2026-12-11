use crate::{
    bindings::Bindings,
    button_group::{ButtonGroupGeometry, ButtonGroupItem, Orientation, ring_radius},
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    props::BorderRadius,
    var::StateCell,
};
pub(super) const CHECK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m20 6-11 11-5-5"/></svg>"##;
pub(super) const UP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m18 15-6-6-6 6"/></svg>"##;
pub(super) const DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"##;
pub(super) struct ItemPaint<'a> {
    pub disabled: &'a StateCell<bool>,
    pub focused: &'a StateCell<bool>,
}
pub(super) fn item(
    ctx: &mut BuildContext,
    root: &mut Rect,
    icon: &mut Svg,
    b: &Bindings,
    theme: &Theme,
    inputs: ItemPaint<'_>,
) -> gfx_ui::errors::Result<StateCell<Color>> {
    let (disabled, active) = (inputs.disabled, inputs.focused);
    let tokens = theme.tokens.clone();
    let a = active.clone();
    root.color(b.value([tokens.dependency(), a.dependency()], move || {
        Brush::Solid(if a.get_val() {
            tokens.get_val().accent
        } else {
            Color::TRANSPARENT
        })
    }));
    let style = theme.style.clone();
    let py = b.cell([style.dependency()], move || {
        gfx_ui::lib::taffy::LengthPercentage::length(
            if style.get_val() == crate::style::Style::Nova {
                4.0
            } else {
                6.0
            },
        )
    });
    let style = theme.style.clone();
    let px = b.cell([style.dependency()], move || {
        gfx_ui::lib::taffy::LengthPercentage::length(
            if style.get_val() == crate::style::Style::Nova {
                6.0
            } else {
                8.0
            },
        )
    });
    use gfx_ui::layout::StyleExt;
    root.pad_top(&py).pad_bottom(&py).pad_left(&px).gap(&px);
    let tokens = theme.tokens.clone();
    let style = theme.style.clone();
    root.border_radius(&b.cell([tokens.dependency(), style.dependency()], move || {
        BorderRadius::all(
            (tokens.get_val().radius
                * if style.get_val() == crate::style::Style::Nova {
                    0.8
                } else {
                    0.6
                })
            .max(0.),
        )
    }));
    let t = theme.tokens.clone();
    let a = active.clone();
    let fg = b.cell([t.dependency(), a.dependency()], move || {
        if a.get_val() {
            t.get_val().accent_foreground
        } else {
            t.get_val().popover_foreground
        }
    });
    icon.current_color(&fg);
    let d = disabled.clone();
    // The root's presentation group also covers ItemText and the indicator, even
    // when the supplied root is itself a widget made from several native parts.
    let opacity = b.cell([d.dependency()], move || if d.get_val() { 0.5 } else { 1. });
    root.bind_subtree_opacity(Some(opacity.as_state()))?;
    theme.provide_text_style(ctx, root.id())?;
    Ok(fg.as_state().clone())
}

pub(super) struct TriggerPaint<'a> {
    pub view: super::model::View,
    pub native_disabled: StateCell<bool>,
    pub interaction: StateCell<crate::style::Interaction>,
    pub size: super::SelectSize,
    pub style: Option<std::rc::Rc<dyn super::SelectTriggerStyle>>,
    pub group: Option<&'a ButtonGroupItem>,
}
pub(super) fn trigger<
    R: super::trigger::SelectTriggerSurface,
    W: gfx_ui::build::Widget + gfx_ui::layout::StyleExt + gfx_ui::build::WidgetTraceNode + 'static,
>(
    ctx: &mut BuildContext,
    s: &mut super::trigger::Surface<W, R>,
    b: &Bindings,
    theme: &Theme,
    inputs: TriggerPaint<'_>,
) -> gfx_ui::errors::Result<()> {
    use gfx_ui::{layout::StyleExt, prelude::*, props::BorderWidths, text::TextStyle};
    let TriggerPaint {
        view,
        native_disabled,
        interaction,
        size,
        style: custom,
        group,
    } = inputs;
    let style = theme.style.clone();
    s.root.height(&b.cell([style.dependency()], move || {
        gfx_ui::lib::taffy::Dimension::length(match (style.get_val(), size) {
            (crate::style::Style::Nova, super::trigger::SelectSize::Default) => 32.,
            (crate::style::Style::Nova, _) => 28.,
            (_, super::trigger::SelectSize::Default) => 36.,
            _ => 32.,
        })
    }));
    s.root
        .select_trigger_surface_mut()
        .color(Color::TRANSPARENT)
        .border_widths(BorderWidths::all(0.));
    s.surface
        .width(pct(100.))
        .height(pct(100.))
        .flex_grow(1.)
        .flex_direction(flex_row())
        .align_items(align_center())
        .justify_content(justify_space_between())
        .gap(px(6.))
        .pad_top(px(8.))
        .pad_bottom(px(8.))
        .pad_left(px(10.))
        .pad_right(px(8.));
    if let Some(group) = group {
        s.surface.border_widths(&group.border_widths(b, 1.));
    } else {
        s.surface.border_widths(BorderWidths::all(1.));
    }
    s.content.flex_grow(1.).min_width(px(0.));
    let t = theme.tokens.clone();
    let style = theme.style.clone();
    let group = group.map(|item| item.geometry_source().clone());
    let mut dependencies = vec![t.dependency(), style.dependency()];
    dependencies.extend(group.iter().map(|geometry| geometry.dependency()));
    let radius = b.cell(dependencies, move || {
        let style = style.get_val();
        let base = trigger_radius(t.get_val().radius, style, size);
        let Some(group) = group.as_ref().map(StateCell::get_val) else {
            return BorderRadius::all(base);
        };
        grouped_trigger_radius(group, base, style, size)
    });
    s.surface.border_radius(&radius);
    s.root.select_trigger_surface_mut().border_radius(&radius);
    let t = theme.tokens.clone();
    let a = interaction.clone();
    let v = view.clone();
    let mut dependencies = vec![
        t.dependency(),
        a.dependency(),
        v.invalid.dependency(),
        v.empty.dependency(),
    ];
    if let Some(style) = &custom {
        dependencies.extend([
            v.open.dependency(),
            v.read_only.dependency(),
            v.disabled.dependency(),
        ]);
        dependencies.extend(style.color_dependencies());
    }
    let target = b.cell(dependencies, move || {
        let tokens = t.get_val();
        let interaction = a.get_val();
        super::appearance::resolve(
            tokens,
            super::SelectTriggerVisualState {
                size,
                mode: tokens.mode,
                hovered: interaction.hovered,
                pressed: interaction.pressed,
                focus_visible: interaction.focused,
                disabled: v.disabled.get_val(),
                expanded: v.open.get_val(),
                invalid: v.invalid.get_val(),
                read_only: v.read_only.get_val(),
                placeholder: v.empty.get_val(),
            },
            custom.as_deref(),
        )
    });
    let colors = crate::motion::bind(ctx, s.root.id(), b, target.as_state(), &theme.motion);
    let style = theme.style.clone();
    let shadow_target = b.cell([style.dependency()], move || {
        if style.get_val() == crate::style::Style::Vega {
            1.0
        } else {
            0.0
        }
    });
    let shadow = crate::motion::bind(ctx, s.root.id(), b, shadow_target.as_state(), &theme.motion);
    let p = shadow.clone();
    let geometry = b.cell([p.dependency()], move || {
        gfx_ui::props::RectShadow::new(0.0, p.get_val(), p.get_val())
            .outer()
            .strength(if p.get_val() > 0.0 { 1.0 } else { 0.0 })
    });
    s.surface.shadow(
        &geometry,
        b.value([shadow.dependency()], move || {
            Brush::Solid(crate::theme::alpha(Color::BLACK, 0.05 * shadow.get_val()))
        }),
    );
    let c = colors.clone();
    s.surface.color(b.value([c.dependency()], move || {
        Brush::Solid(c.get_val().background)
    }));
    let c = colors.clone();
    s.surface
        .border_color(b.value([c.dependency()], move || Brush::Solid(c.get_val().border)));
    // Only native :disabled dims the complete surface, including the overflowing ring.
    let opacity = b.cell([native_disabled.dependency()], move || {
        if native_disabled.get_val() { 0.5 } else { 1. }
    });
    s.root.bind_subtree_opacity(Some(opacity.as_state()))?;
    s.ring
        .position(absolute())
        .inset_left(px(-3.))
        .inset_right(px(-3.))
        .inset_top(px(-3.))
        .inset_bottom(px(-3.))
        .color(Color::TRANSPARENT)
        .border_widths(BorderWidths::all(3.));
    s.ring
        .border_radius(&b.cell([radius.dependency()], move || ring_radius(radius.get_val())));
    let c = colors.clone();
    s.ring
        .border_color(b.value([c.dependency()], move || Brush::Solid(c.get_val().ring)));
    let t = theme.tokens.clone();
    s.arrow
        .current_color(&b.cell([t.dependency()], move || t.get_val().muted_foreground));
    let c = colors.clone();
    ctx.provide_default_text_style(
        s.root.id(),
        b.value([c.dependency()], move || TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(14.),
            line_height: Some(20.0.into()),
            color: Some(Brush::Solid(c.get_val().foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}

fn grouped_trigger_radius(
    group: ButtonGroupGeometry,
    base: f32,
    style: crate::style::Style,
    size: super::SelectSize,
) -> BorderRadius {
    let mut radius = group.corners(base, false);
    // Nova's data-size=sm rounding outranks the group's trailing reset. The
    // leading sibling selector and the final member's important rule still win.
    if group.joined
        && !group.last
        && style == crate::style::Style::Nova
        && size == super::SelectSize::Sm
    {
        match group.orientation {
            Orientation::Horizontal => {
                radius.top_right = base;
                radius.bottom_right = base;
            }
            Orientation::Vertical => {
                radius.bottom_left = base;
                radius.bottom_right = base;
            }
        }
    }
    radius
}

fn trigger_radius(radius: f32, style: crate::style::Style, size: super::SelectSize) -> f32 {
    match (style, size) {
        (crate::style::Style::Nova, super::SelectSize::Default) => radius.max(0.0),
        (crate::style::Style::Nova, super::SelectSize::Sm) => (radius * 0.8).clamp(0.0, 10.0),
        _ => (radius * 0.8).max(0.0),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn joined_select_corners_and_borders_follow_the_installed_browser() {
        use crate::{button_group::button_group_variants, style::Style, theme::Tokens};
        let source: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/button-group-select-browser.json"
        ))
        .unwrap();
        let tokens = Tokens::default();
        for profile in source["profiles"].as_array().unwrap() {
            let style = if profile["style"] == "nova" {
                Style::Nova
            } else {
                Style::Vega
            };
            let orientation = if profile["orientation"] == "horizontal" {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            };
            let recipe = button_group_variants(orientation, style, tokens);
            for group in profile["groups"].as_array().unwrap() {
                let members = group["members"].as_array().unwrap();
                for (index, member) in members.iter().enumerate() {
                    let name = member["name"].as_str().unwrap();
                    if matches!(name, "Next" | "Prev") {
                        continue;
                    }
                    let size = if matches!(name, "middle" | "single") {
                        super::super::SelectSize::Sm
                    } else {
                        super::super::SelectSize::Default
                    };
                    let geometry = recipe.member_geometry(Some((index, members.len())));
                    let radius = grouped_trigger_radius(
                        geometry,
                        trigger_radius(tokens.radius, style, size),
                        style,
                        size,
                    );
                    let widths = geometry.borders(1.0);
                    assert_eq!(
                        [
                            radius.top_left,
                            radius.top_right,
                            radius.bottom_right,
                            radius.bottom_left
                        ],
                        serde_json::from_value::<[f32; 4]>(member["radii"].clone()).unwrap(),
                        "{profile}"
                    );
                    assert_eq!(
                        [widths.top, widths.right, widths.bottom, widths.left],
                        serde_json::from_value::<[f32; 4]>(member["borders"].clone()).unwrap(),
                        "{profile}"
                    );
                }
            }
        }
    }

    #[test]
    fn radius_caps_follow_actual_official_computed_styles() {
        let rows: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/select-radius-browser.json"
        ))
        .unwrap();
        for row in rows.as_array().unwrap() {
            let style = if row["style"] == "nova" {
                crate::style::Style::Nova
            } else {
                crate::style::Style::Vega
            };
            let size = if row["size"] == "small" {
                super::super::SelectSize::Sm
            } else {
                super::super::SelectSize::Default
            };
            assert!(
                (trigger_radius(row["radius"].as_f64().unwrap() as f32, style, size)
                    - row["computed"].as_f64().unwrap() as f32)
                    .abs()
                    < 0.001,
                "{row}"
            );
        }
    }
}
