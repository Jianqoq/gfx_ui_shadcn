use super::{
    Toggle, ToggleIconPosition, ToggleProps, ToggleState,
    style::{self, ToggleSize, ToggleVariant, ToggleVisualState},
};
use crate::{
    motion,
    style::{ControlColors, Style},
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::SvgDocument,
    layout::StyleExt,
    lib::taffy::Dimension,
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow},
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
        // Vega transitions color and box-shadow only; its background/border and opacity change
        // immediately. Exclude those channels so pressing a Vega toggle creates no unused animation.
        let full = target.clone();
        let style = theme.style.clone();
        let animated_target =
            self.bindings
                .cell([full.dependency(), style.dependency()], move || {
                    let c = full.get_val();
                    if style.get_val() == Style::Nova {
                        c
                    } else {
                        ControlColors {
                            background: Color::TRANSPARENT,
                            border: Color::TRANSPARENT,
                            ..c
                        }
                    }
                });
        let animated = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            animated_target.as_state(),
            &theme.motion,
        );
        let full = target.clone();
        let style = theme.style.clone();
        let colors = self.bindings.cell(
            [full.dependency(), style.dependency(), animated.dependency()],
            move || {
                let a = animated.get_val();
                if style.get_val() == Style::Nova {
                    a
                } else {
                    let t = full.get_val();
                    ControlColors {
                        background: t.background,
                        border: t.border,
                        ..a
                    }
                }
            },
        );
        let pick = |f: fn(ControlColors) -> Color| {
            let colors = colors.clone();
            self.bindings.value([colors.dependency()], move || {
                Brush::Solid(f(colors.get_val()))
            })
        };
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
        self.surface
            .layout_direction(&flow)
            .color(pick(|p| p.background))
            .border_color(pick(|p| p.border))
            .height(pct(100.0))
            .width(Dimension::auto())
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(4.0))
            .border_widths(
                &self
                    .bindings
                    .cell([variant.dependency(), group.dependency()], {
                        let variant = variant.clone();
                        let group = group.clone();
                        move || {
                            group.get_val().borders(
                                if variant.get_val() == ToggleVariant::Outline {
                                    1.0
                                } else {
                                    0.0
                                },
                            )
                        }
                    }),
            );
        let output = self.foreground.clone();
        self.bindings.watch(colors.as_state(), move |c| {
            output.set_if_changed(c.foreground);
        });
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
        let content_metrics = metrics.clone();
        // The component recipe supplies text defaults through the render root. Nested authored
        // declarations can override individual fields without reconfiguring the Toggle.
        ctx.provide_default_text_style(
            self.root.id(),
            self.bindings.value(
                [
                    inherited.dependency(),
                    foreground.dependency(),
                    content_metrics.dependency(),
                ],
                move || TextStyle {
                    family: inherited.get_ref().family.or(Some(FONT_FAMILY)),
                    font_size: Some(content_metrics.get_val().font),
                    line_height: Some(20.0.into()),
                    weight: Some(TextWeight::MEDIUM),
                    wrap: Some(TextWrap::None),
                    color: Some(Brush::Solid(foreground.get_val())),
                    ..Default::default()
                },
            ),
        )?;
        let m = metrics.clone();
        let height = self.bindings.cell([m.dependency()], move || {
            Dimension::length(m.get_val().height)
        });
        self.root
            .height(&height)
            .min_width(&self.bindings.cell([metrics.dependency()], {
                let m = metrics.clone();
                move || gfx_ui::lib::taffy::LengthPercentageAuto::length(m.get_val().height)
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
                    gfx_ui::lib::taffy::LengthPercentage::length(if joined {
                        if marker { 6.0 } else { 8.0 }
                    } else if marker {
                        if size.get_val() == ToggleSize::Sm {
                            6.0
                        } else {
                            8.0
                        }
                    } else {
                        10.0
                    })
                },
            );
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
        let disabled = state.disabled.clone();
        let opacity_target = self.bindings.cell([disabled.dependency()], move || {
            if disabled.get_val() { 0.5 } else { 1.0 }
        });
        let policy = theme.motion.clone();
        let style = theme.style.clone();
        let opacity_policy =
            self.bindings
                .cell([policy.dependency(), style.dependency()], move || {
                    if style.get_val() == Style::Vega {
                        MotionPolicy::Instant
                    } else {
                        policy.get_val()
                    }
                });
        let opacity = motion::bind(
            ctx,
            self.id(),
            &self.bindings,
            opacity_target.as_state(),
            opacity_policy.as_state(),
        );
        self.surface.opacity(&opacity);
        let style = theme.style.clone();
        let opacity_source = opacity.clone();
        let shadow_variant = variant.clone();
        let shadow_group = group.clone();
        let grouped = self.group.is_some();
        // CSS shadow-xs knocks out the border box; transparent Toggle interiors must stay clear.
        self.root.shadow(
            RectShadow::new(0.0, 1.0, 1.0).outer(),
            self.bindings.value(
                [
                    style.dependency(),
                    opacity_source.dependency(),
                    variant.dependency(),
                    group.dependency(),
                ],
                move || {
                    Brush::Solid(
                        if shadow_variant.get_val() == ToggleVariant::Outline
                            && style.get_val() == Style::Vega
                            && !(grouped && shadow_group.get_val().spacing == 0.0)
                        {
                            alpha(Color::rgba(0, 0, 0, 0.05), opacity_source.get_val())
                        } else {
                            Color::TRANSPARENT
                        },
                    )
                },
            ),
        );
        let color = colors.clone();
        let opacity_source = opacity.clone();
        // A CSS focus ring is paint-only. A live overlay Rect otherwise wins the hit tree
        // before caller-owned children, even while its border color is transparent.
        self.ring.interaction_handle().set_enabled(false);
        self.ring
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset(px(-3.0))
            .border_widths(BorderWidths::all(3.0))
            .border_color(self.bindings.value(
                [color.dependency(), opacity_source.dependency()],
                move || Brush::Solid(alpha(color.get_val().ring, opacity_source.get_val())),
            ));
        let r = radius.clone();
        self.ring
            .border_radius(&self.bindings.cell([r.dependency()], move || {
                let c = r.get_val();
                BorderRadius {
                    top_left: c.top_left + 3.0,
                    top_right: c.top_right + 3.0,
                    bottom_left: c.bottom_left + 3.0,
                    bottom_right: c.bottom_right + 3.0,
                }
            }));
        Ok(())
    }
}
