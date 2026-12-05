use super::{
    Toggle, ToggleIconPosition, ToggleProps, ToggleState,
    geometry::GeometryMotion,
    style::{self, ToggleSize, ToggleVariant, ToggleVisualState},
};
use crate::{
    bindings::Bindings,
    style::Style,
    theme::{FONT_FAMILY, Theme, Tokens},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::SvgDocument,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentage},
    motion::MotionPolicy,
    prelude::*,
    props::BorderWidths,
    semantics::SemanticRole,
    text::{TextStyle, TextWeight, TextWrap},
    var::StateCell,
};

#[derive(Clone, Copy, PartialEq)]
struct Recipe {
    variant: ToggleVariant,
    size: ToggleSize,
    icon_marker: Option<ToggleIconPosition>,
    custom: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Inputs {
    tokens: Tokens,
    style: Style,
    motion: MotionPolicy,
    pressed: bool,
    disabled: bool,
    invalid: bool,
    recipe: Recipe,
}

fn project<T: Copy + PartialEq + 'static>(
    bindings: &Bindings,
    inputs: &StateCell<Inputs>,
    select: fn(Inputs) -> T,
) -> StateCell<T> {
    let current = inputs.clone();
    bindings
        .cell([inputs.dependency()], move || select(current.get_val()))
        .as_state()
        .clone()
}

impl Toggle {
    pub(super) fn configure_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ToggleState,
        native_disabled: &StateCell<bool>,
        props: ToggleProps<'_>,
        document: Option<SvgDocument>,
    ) -> gfx_ui::errors::Result<()> {
        let recipe = Recipe {
            variant: props.variant,
            size: props.size,
            icon_marker: document.as_ref().map(|_| props.icon_position),
            custom: props.custom,
        };
        let theme = theme.clone();
        let state = state.clone();
        let native_disabled = native_disabled.clone();
        // One input publication keeps theme, policy, props, and effective state coherent.
        let inputs = self.bindings.cell(
            [
                theme.tokens.dependency(),
                theme.style.dependency(),
                theme.motion.dependency(),
                state.pressed.dependency(),
                native_disabled.dependency(),
                state.invalid.dependency(),
            ],
            move || Inputs {
                tokens: theme.tokens.get_val(),
                style: theme.style.get_val(),
                motion: theme.motion.get_val(),
                pressed: state.pressed.get_val(),
                disabled: native_disabled.get_val(),
                invalid: state.invalid.get_val(),
                recipe,
            },
        );
        let current = if let Some(current) = &self.skin_inputs {
            current.clone()
        } else {
            let current = StateCell::new(inputs.get_val());
            self.install_skin(ctx, &current)?;
            self.skin_inputs = Some(current.clone());
            current
        };
        // Rebind inputs into existing tracks so unchanged CSS targets keep their playheads.
        self.bindings.watch(inputs.as_state(), move |inputs| {
            current.set_if_changed(inputs)
        });
        self.apply_content(props, document);
        Ok(())
    }

    fn apply_content(&mut self, props: ToggleProps<'_>, document: Option<SvgDocument>) {
        self.label
            .text(props.label.to_owned())
            .visible(!props.label.is_empty());
        self.content.visible(props.custom);
        let end = props.icon_position == ToggleIconPosition::InlineEnd;
        for (trailing, icon) in [(false, &mut self.leading), (true, &mut self.trailing)] {
            icon.visible(document.is_some() && trailing == end);
            if trailing == end
                && let Some(document) = &document
            {
                icon.document(document.clone());
            }
        }
    }

    fn install_skin(
        &mut self,
        ctx: &mut BuildContext,
        inputs: &StateCell<Inputs>,
    ) -> gfx_ui::errors::Result<()> {
        let bindings = self.skin_bindings.clone();
        let theme = Theme {
            tokens: project(&bindings, inputs, |inputs| inputs.tokens),
            style: project(&bindings, inputs, |inputs| inputs.style),
            motion: project(&bindings, inputs, |inputs| inputs.motion),
        };
        let pressed = project(&bindings, inputs, |inputs| inputs.pressed);
        let invalid = project(&bindings, inputs, |inputs| inputs.invalid);
        let disabled = project(&bindings, inputs, |inputs| inputs.disabled);
        let recipe = project(&bindings, inputs, |inputs| inputs.recipe);
        let inherited = self.content_style.as_ref().unwrap().inherited.source();
        let ambient = inherited.clone();
        let tokens = theme.tokens.clone();
        let interaction = self.control.state.clone();
        let group = self.group.as_ref().map(|g| g.config()).unwrap_or_default();
        let variant = bindings.cell([group.dependency(), recipe.dependency()], {
            let group = group.clone();
            let recipe = recipe.clone();
            move || group.get_val().variant.unwrap_or(recipe.get_val().variant)
        });
        let size = bindings.cell([group.dependency(), recipe.dependency()], {
            let group = group.clone();
            let recipe = recipe.clone();
            move || group.get_val().size.unwrap_or(recipe.get_val().size)
        });
        let palette_variant = variant.clone();
        let target = bindings.cell(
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
        let subtle_outline_shadow = bindings.cell(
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
            &theme,
            target.as_state(),
            &disabled,
            subtle_outline_shadow.as_state(),
        );
        let direction = self.layout_direction.as_ref().unwrap().source();
        let group_direction = self
            .group
            .as_ref()
            .map(|member| member.layout_direction())
            .unwrap_or_default();
        let flow = bindings.cell(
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
        let layout_motion = GeometryMotion::new(&bindings, self.id(), &theme, &self.layout_mounted);
        let border_target = bindings.cell([variant.dependency(), group.dependency()], {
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
        let metrics = bindings.cell(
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
        let font_target = bindings.cell([m.dependency()], move || m.get_val().font);
        let content_font = layout_motion.length(ctx, font_target.as_state());
        // The component recipe supplies text defaults through the render root. Nested authored
        // declarations can override individual fields without reconfiguring the Toggle.
        ctx.provide_default_text_style(
            self.root.id(),
            bindings.value(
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
        let height_target = bindings.cell([m.dependency()], move || m.get_val().height);
        let height = layout_motion.length(ctx, height_target.as_state());
        self.root
            .height(&bindings.cell([height.dependency()], {
                let height = height.clone();
                move || Dimension::length(height.get_val())
            }))
            .min_width(&bindings.cell([height.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentageAuto::length(height.get_val())
            }))
            .width(&bindings.cell([group.dependency()], {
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
        let radius = bindings.cell(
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
            let edge = if leading {
                ToggleIconPosition::InlineStart
            } else {
                ToggleIconPosition::InlineEnd
            };
            let config = group.clone();
            let size = size.clone();
            let authored = authored.clone();
            let recipe = recipe.clone();
            let padding = bindings.cell(
                [
                    config.dependency(),
                    size.dependency(),
                    authored.dependency(),
                    recipe.dependency(),
                ],
                move || {
                    let authored = authored.get_val();
                    let recipe = recipe.get_val();
                    let marker = recipe.icon_marker == Some(edge)
                        || recipe.custom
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
            let padding = bindings.cell([length.dependency()], move || {
                LengthPercentage::length(length.get_val())
            });
            if leading {
                self.surface.pad_left(&padding);
            } else {
                self.surface.pad_right(&padding);
            }
        }
        self.label.flex_shrink(0.0);
        self.content
            .layout_direction(&flow)
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.0));
        let icon_size = bindings.cell([metrics.dependency()], move || {
            Dimension::length(metrics.get_val().icon)
        });
        for icon in [&mut self.leading, &mut self.trailing] {
            icon.width(&icon_size).height(&icon_size).flex_shrink(0.0);
        }
        Ok(())
    }
}
