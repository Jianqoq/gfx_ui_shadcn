use crate::{
    bindings::Bindings,
    interaction::Control,
    motion,
    style::Style,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Text},
    interaction::ActivationKeys,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentage},
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, RectShadow},
    text::{TextWeight, TextWrap},
    var::StateCell,
};
use std::time::Duration;

#[derive(Clone, Copy)]
pub struct NavigationMenuTriggerStyle {
    pub height: f32,
    pub nova_padding_x: f32,
    pub vega_padding_x: f32,
}
impl NavigationMenuTriggerStyle {
    pub(super) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            [self.height, self.nova_padding_x, self.vega_padding_x]
                .into_iter()
                .all(|value| value.is_finite() && value >= 0.0),
            "navigation trigger dimensions must be finite and nonnegative"
        );
        Ok(())
    }
}
pub const fn navigation_menu_trigger_style() -> NavigationMenuTriggerStyle {
    NavigationMenuTriggerStyle {
        height: 36.0,
        nova_padding_x: 10.0,
        vega_padding_x: 16.0,
    }
}

#[derive(Default)]
pub(super) struct ActionSkin {
    control: Control,
    focused: StateCell<bool>,
}
pub(super) struct ActionStyle {
    pub active: StateCell<bool>,
    pub content: StateCell<bool>,
    pub trigger: Option<NavigationMenuTriggerStyle>,
}

pub(super) fn animated(policy: MotionPolicy, milliseconds: u64) -> MotionPolicy {
    if policy == MotionPolicy::Instant {
        MotionPolicy::Instant
    } else {
        MotionPolicy::Animated(Duration::from_millis(milliseconds))
    }
}

impl ActionStyle {
    pub fn bind(
        self,
        skin: &ActionSkin,
        ctx: &mut BuildContext,
        root: &mut Rect,
        b: &Bindings,
        theme: &Theme,
        keys: ActivationKeys,
    ) {
        skin.control
            .install_with_keys(root, ctx, b, &StateCell::new(false), keys);
        let focused = skin.focused.clone();
        root.on_focused(ctx, move |_| {
            focused.set_if_changed(true);
            Ok(())
        });
        let focused = skin.focused.clone();
        root.on_blurred(ctx, move |_| {
            focused.set_if_changed(false);
            Ok(())
        });
        let style = theme.style.clone();
        let variant = self.trigger;
        let horizontal = b.cell([style.dependency()], move || {
            LengthPercentage::length(variant.map_or(8.0, |p| {
                if style.get_val() == Style::Nova {
                    p.nova_padding_x
                } else {
                    p.vega_padding_x
                }
            }))
        });
        root.pad_left(&horizontal).pad_right(&horizontal);
        if let Some(style) = self.trigger {
            root.height(px(style.height))
                .width(Dimension::max_content())
                .justify_content(justify_center());
        } else {
            root.pad_top(px(8.0)).pad_bottom(px(8.0));
        }
        let content = self.content.clone();
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        root.border_radius(&b.cell(
            [
                tokens.dependency(),
                style.dependency(),
                content.dependency(),
            ],
            move || {
                BorderRadius::all(
                    tokens.get_val().radius
                        * match (style.get_val(), content.get_val()) {
                            (Style::Nova, false) => 1.0,
                            (Style::Nova, true) | (Style::Vega, false) => 0.8,
                            (Style::Vega, true) => 0.6,
                        },
                )
            },
        ));
        let (active, focused, interaction, tokens) = (
            self.active,
            skin.focused.clone(),
            skin.control.state.clone(),
            theme.tokens.clone(),
        );
        let color = b.cell(
            [
                active.dependency(),
                focused.dependency(),
                interaction.dependency(),
                tokens.dependency(),
            ],
            move || {
                let tokens = tokens.get_val();
                if focused.get_val() || interaction.get_val().hovered {
                    tokens.muted
                } else if active.get_val() {
                    alpha(tokens.muted, 0.5)
                } else {
                    Color::TRANSPARENT
                }
            },
        );
        let motion = theme.motion.clone();
        let timing = b.cell([motion.dependency()], move || {
            animated(motion.get_val(), 150)
        });
        let background = motion::bind(ctx, root.id(), b, color.as_state(), timing.as_state());
        root.color(b.value([background.dependency()], move || {
            Brush::Solid(background.get_val())
        }));
        // Base uses aria-disabled for focusable triggers. The CSS :disabled
        // opacity rule does not match those triggers, while focus styling still applies.
        let (state, tokens) = (skin.control.state.clone(), theme.tokens.clone());
        let content = self.content;
        root.shadow(
            RectShadow::new(0.0, 0.0, 0.0).spread(3.0).outer(),
            b.value(
                [
                    state.dependency(),
                    tokens.dependency(),
                    content.dependency(),
                ],
                move || {
                    Brush::Solid(if !content.get_val() && state.get_val().focused {
                        alpha(tokens.get_val().ring, 0.5)
                    } else {
                        Color::TRANSPARENT
                    })
                },
            ),
        );
    }
}

pub(super) fn label(
    text: &mut Text,
    b: &Bindings,
    theme: &Theme,
    label: &str,
    medium: bool,
    content: StateCell<bool>,
) {
    let tokens = theme.tokens.clone();
    text.wrap(TextWrap::None);
    text.text(label.to_owned())
        .font_size(14.0)
        .line_height(20.0)
        .weight(if medium {
            TextWeight::MEDIUM
        } else {
            TextWeight::NORMAL
        })
        .color(
            &b.cell([tokens.dependency(), content.dependency()], move || {
                let tokens = tokens.get_val();
                if content.get_val() {
                    tokens.popover_foreground
                } else {
                    tokens.foreground
                }
            }),
        );
}
