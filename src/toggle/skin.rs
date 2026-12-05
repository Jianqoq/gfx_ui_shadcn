use super::{
    Toggle, ToggleIconPosition, ToggleProps, ToggleState,
    geometry::GeometryMotion,
    style::{self, ToggleSize, ToggleVariant, ToggleVisualState},
};
use crate::{
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::SvgDocument,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentage},
    prelude::*,
    props::BorderWidths,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight, TextWrap},
};
impl Toggle {
    pub(super) fn apply_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ToggleState,
        props: ToggleProps<'_>,
        document: Option<SvgDocument>,
    ) -> gfx_ui::errors::Result<()> {
        let inherited = self.content_style.as_ref().unwrap().inherited.source();
        let ambient = inherited.clone();
        let tokens = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let pressed = state.pressed.clone();
        let invalid = state.invalid.clone();
        let group = self.group.as_ref().map(|g| g.config()).unwrap_or_default();
        let group_config = group.clone();
        let own_variant = props.variant;
        let variant = self.bindings.cell([group.dependency()], move || {
            group_config.get_val().variant.unwrap_or(own_variant)
        });
        let group_config = group.clone();
        let own_size = props.size;
        let size = self.bindings.cell([group.dependency()], move || {
            group_config.get_val().size.unwrap_or(own_size)
        });
        let palette_variant = variant.clone();
        let target = self.bindings.cell(
            [
                tokens.dependency(),
                interaction.dependency(),
                pressed.dependency(),
                invalid.dependency(),
                variant.dependency(),
                ambient.dependency(),
            ],
            move || {
                let i = interaction.get_val();
                let mut colors = style::colors(
                    tokens.get_val(),
                    palette_variant.get_val(),
                    ToggleVisualState {
                        hovered: i.hovered,
                        focus_visible: i.focused,
                        pressed: pressed.get_val(),
                        disabled: i.disabled,
                        invalid: invalid.get_val(),
                    },
                );
                if !i.hovered
                    && let Some(Brush::Solid(color)) = ambient.get_ref().color.as_ref()
                {
                    colors.foreground = *color;
                }
                colors
            },
        );
        let style = theme.style.clone();
        let shadow_variant = variant.clone();
        let shadow_group = group.clone();
        let grouped = self.group.is_some();
        let subtle_outline_shadow = self.bindings.cell(
            [
                style.dependency(),
                shadow_variant.dependency(),
                shadow_group.dependency(),
            ],
            move || {
                style.get_val() == Style::Vega
                    && shadow_variant.get_val() == ToggleVariant::Outline
                    // Connected items use the shared ToggleGroup backdrop shadow.
                    && !(grouped && shadow_group.get_val().spacing == 0.0)
            },
        );
        self.bind_paint(
            ctx,
            theme,
            target.as_state(),
            &state.disabled,
            subtle_outline_shadow.as_state(),
        );
        let direction = self.layout_direction.as_ref().unwrap().source();
        let group_direction = self
            .group
            .as_ref()
            .map(|member| member.layout_direction())
            .unwrap_or_default();
        let flow = self.bindings.cell(
            [direction.dependency(), group_direction.dependency()],
            move || {
                direction
                    .get_val()
                    .unwrap_or_else(|| group_direction.get_val())
            },
        );
        self.root
            .color(Color::TRANSPARENT)
            .border_widths(BorderWidths::all(0.0))
            .semantic_role(SemanticRole::Button)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .flex_shrink(if self.group.is_some() { 0.0 } else { 1.0 });
        let layout_motion = GeometryMotion::new(
            &self.bindings,
            self.id(),
            theme,
            &self.layout_mounted,
            grouped,
        );
        let border_target = self
            .bindings
            .cell([variant.dependency(), group.dependency()], {
                let variant = variant.clone();
                let group = group.clone();
                move || {
                    group
                        .get_val()
                        .borders(if variant.get_val() == ToggleVariant::Outline {
                            1.0
                        } else {
                            0.0
                        })
                }
            });
        let border_widths = layout_motion.borders(ctx, border_target.as_state());
        self.surface
            .layout_direction(&flow)
            .height(pct(100.0))
            .width(Dimension::auto())
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(4.0))
            .border_widths(&border_widths);
        let tokens = theme.tokens.clone();
        let style = theme.style.clone();
        let metric_size = size.clone();
        let metrics = self.bindings.cell(
            [tokens.dependency(), style.dependency(), size.dependency()],
            move || {
                style::metrics(
                    style.get_val(),
                    metric_size.get_val(),
                    tokens.get_val().radius,
                )
            },
        );
        self.content_style.as_mut().unwrap().metrics = Some(metrics.as_state().clone());
        let foreground = self.foreground.clone();
        let m = metrics.clone();
        let font_target = self
            .bindings
            .cell([m.dependency()], move || m.get_val().font);
        let content_font = layout_motion.length(ctx, font_target.as_state());
        // The component recipe supplies text defaults through the render root. Nested authored
        // declarations can override individual fields without reconfiguring the Toggle.
        ctx.provide_default_text_style(
            self.root.id(),
            self.bindings.value(
                [
                    inherited.dependency(),
                    foreground.dependency(),
                    content_font.dependency(),
                    flow.dependency(),
                ],
                {
                    let flow = flow.clone();
                    move || TextStyle {
                        direction: Some(crate::layout_direction::paragraph_direction(
                            flow.get_val(),
                        )),
                        family: inherited.get_ref().family.or(Some(FONT_FAMILY)),
                        font_size: Some(content_font.get_val()),
                        line_height: Some(20.0.into()),
                        weight: Some(TextWeight::MEDIUM),
                        wrap: Some(TextWrap::None),
                        color: Some(Brush::Solid(foreground.get_val())),
                        ..Default::default()
                    }
                },
            ),
        )?;
        let m = metrics.clone();
        let height_target = self
            .bindings
            .cell([m.dependency()], move || m.get_val().height);
        let height = layout_motion.length(ctx, height_target.as_state());
        self.root
            .height(&self.bindings.cell([height.dependency()], {
                let height = height.clone();
                move || Dimension::length(height.get_val())
            }))
            .min_width(&self.bindings.cell([height.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(height.get_val())
            }))
            .width(&self.bindings.cell([group.dependency()], {
                let group = group.clone();
                let grouped = self.group.is_some();
                move || {
                    if grouped
                        && group.get_val().orientation == crate::separator::Orientation::Vertical
                    {
                        Dimension::auto()
                    } else {
                        Dimension::fit_content()
                    }
                }
            }));
        let m = metrics.clone();
        let group_config = group.clone();
        let outer = theme.tokens.clone();
        let style = theme.style.clone();
        let radius = self.bindings.cell(
            [
                m.dependency(),
                group.dependency(),
                outer.dependency(),
                style.dependency(),
            ],
            move || {
                group_config.get_val().radius(
                    m.get_val().radius,
                    outer.get_val().radius
                        * if style.get_val() == Style::Vega {
                            0.8
                        } else {
                            1.0
                        },
                )
            },
        );
        let radius = layout_motion.corners(ctx, radius.as_state());
        self.root.border_radius(&radius);
        self.surface.border_radius(&radius);
        // The authored pl/pr markers are physical sides even when flex-inline order reverses.
        let authored = self.content_style.as_ref().unwrap().markers();
        for leading in [true, false] {
            let builtin = props.icon.is_some()
                && props.icon_position
                    == if leading {
                        ToggleIconPosition::InlineStart
                    } else {
                        ToggleIconPosition::InlineEnd
                    };
            let config = group.clone();
            let size = size.clone();
            let grouped = self.group.is_some();
            let authored = authored.clone();
            let custom = props.custom;
            let padding = self.bindings.cell(
                [
                    config.dependency(),
                    size.dependency(),
                    authored.dependency(),
                ],
                move || {
                    let authored = authored.get_val();
                    let marker = builtin
                        || custom
                            && if leading {
                                authored.start
                            } else {
                                authored.end
                            };
                    let joined = grouped && config.get_val().spacing == 0.0;
                    if joined {
                        if marker { 6.0 } else { 8.0 }
                    } else if marker {
                        if size.get_val() == ToggleSize::Sm {
                            6.0
                        } else {
                            8.0
                        }
                    } else {
                        10.0
                    }
                },
            );
            let length = layout_motion.length(ctx, padding.as_state());
            let padding = self.bindings.cell([length.dependency()], move || {
                LengthPercentage::length(length.get_val())
            });
            if leading {
                self.surface.pad_left(&padding);
            } else {
                self.surface.pad_right(&padding);
            }
        }
        self.label
            .text(props.label.to_owned())
            .visible(!props.label.is_empty())
            .flex_shrink(0.0);
        self.content
            .layout_direction(&flow)
            .visible(props.custom)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.0));
        let end = props.icon_position == ToggleIconPosition::InlineEnd;
        for (trailing, icon) in [(false, &mut self.leading), (true, &mut self.trailing)] {
            let m = metrics.clone();
            let size = self.bindings.cell([m.dependency()], move || {
                Dimension::length(m.get_val().icon)
            });
            icon.width(&size)
                .height(&size)
                .flex_shrink(0.0)
                .visible(document.is_some() && trailing == end);
            if trailing == end
                && let Some(document) = &document
            {
                icon.document(document.clone());
            }
        }
        Ok(())
    }
}
