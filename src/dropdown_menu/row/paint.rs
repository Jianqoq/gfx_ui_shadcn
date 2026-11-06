use super::{
    DropdownMenuItem, DropdownMenuItemProps, DropdownMenuItemVariant, Kind, ShortcutHighlight,
};
use crate::{
    direction::Direction,
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentage},
    prelude::*,
    props::BorderRadius,
    text::TextStyle,
    var::StateCell,
};

impl DropdownMenuItem {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn paint(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: &DropdownMenuItemProps<'_>,
        kind: &Kind,
        disabled: &StateCell<bool>,
        expanded: &StateCell<bool>,
        direction: &StateCell<Direction>,
        context_style: bool,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        // The Context wrapper has no data-popup-open color rule for its trigger.
        // A keyboard-opened submenu therefore clears its parent's accent on blur.
        let active = if context_style {
            self.focused.clone()
        } else {
            let (focused, expanded) = (self.focused.clone(), expanded.clone());
            b.cell([focused.dependency(), expanded.dependency()], move || {
                focused.get_val() || expanded.get_val()
            })
            .as_state()
            .clone()
        };
        let destructive = props.variant == DropdownMenuItemVariant::Destructive;
        let shortcut = self.shortcut.as_ref().unwrap().value();
        b.watch(&self.focused, move |focused| {
            shortcut.set_if_changed(ShortcutHighlight(focused))
        });
        let (tokens, highlight) = (theme.tokens.clone(), active.clone());
        self.root.color(
            b.value([tokens.dependency(), highlight.dependency()], move || {
                let tokens = tokens.get_val();
                Brush::Solid(if !highlight.get_val() {
                    Color::TRANSPARENT
                } else if destructive {
                    alpha(
                        tokens.destructive,
                        if tokens.mode == Mode::Dark { 0.2 } else { 0.1 },
                    )
                } else {
                    tokens.accent
                })
            }),
        );
        let tokens = theme.tokens.clone();
        let fg = b.cell([tokens.dependency(), active.dependency()], move || {
            let tokens = tokens.get_val();
            if destructive {
                tokens.destructive
            } else if active.get_val() {
                tokens.accent_foreground
            } else {
                tokens.popover_foreground
            }
        });
        let paint = fg.as_state().clone();
        self.label
            .text(props.label.to_owned())
            .color(b.value([paint.dependency()], move || Brush::Solid(paint.get_val())));
        self.icon.current_color(&fg);
        self.indicator.current_color(&fg);
        self.reversed.current_color(&fg);
        let paint = fg.as_state().clone();
        ctx.provide_text_style(
            self.id(),
            b.value([paint.dependency()], move || TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0),
                color: Some(Brush::Solid(paint.get_val())),
                ..Default::default()
            }),
        )?;
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        self.root
            .border_radius(&b.cell([tokens.dependency(), style.dependency()], move || {
                BorderRadius::all(
                    tokens.get_val().radius
                        * if style.get_val() == Style::Nova {
                            0.8
                        } else {
                            0.6
                        },
                )
            }));
        let style = theme.style.clone();
        let vertical = b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                4.0
            } else {
                6.0
            })
        });
        let style = theme.style.clone();
        let horizontal = b.cell([style.dependency()], move || {
            LengthPercentage::length(if style.get_val() == Style::Nova {
                6.0
            } else {
                8.0
            })
        });
        let style = theme.style.clone();
        let inset = props.inset && !(context_style && kind.checked().is_some());
        let vega_context_sub = context_style && matches!(kind, Kind::Submenu { .. });
        let gap_style = theme.style.clone();
        let gap = b.cell([gap_style.dependency()], move || {
            LengthPercentage::length(if gap_style.get_val() == Style::Nova {
                6.0
            } else if vega_context_sub {
                0.0
            } else {
                8.0
            })
        });
        self.root
            .gap(&gap)
            .pad_top(&vertical)
            .pad_bottom(&vertical)
            .pad_left(&b.cell([style.dependency()], move || {
                LengthPercentage::length(match (style.get_val(), inset) {
                    (Style::Nova, false) => 6.0,
                    (Style::Nova, true) => 28.0,
                    (_, false) => 8.0,
                    (_, true) => 32.0,
                })
            }));
        if kind.checked().is_some() {
            self.root.pad_right(px(32.0));
        } else {
            self.root.pad_right(&horizontal);
        }
        if let Some(icon) = props.icon.clone() {
            self.icon.document(icon).display(Display::Flex);
        } else {
            self.icon.display(Display::None);
        }
        let disabled = disabled.clone();
        self.root.opacity(&b.cell([disabled.dependency()], move || {
            if disabled.get_val() { 0.5 } else { 1.0 }
        }));
        // Check marks overlay the reserved right padding; the chevron is an inline end adornment.
        match kind {
            Kind::Checkbox(checked) | Kind::Radio(checked) => {
                let checked = checked.clone();
                self.indicator
                    .position(absolute())
                    .inset_right(px(8.0))
                    .display(&b.cell([checked.dependency()], move || {
                        if checked.get_val() {
                            Display::Flex
                        } else {
                            Display::None
                        }
                    }));
                self.reversed.display(Display::None);
            }
            Kind::Submenu { .. } => {
                let direction = direction.clone();
                let rtl = b.cell([direction.dependency()], move || {
                    direction.get_val() == Direction::Rtl
                });
                let reverse = rtl.as_state().clone();
                self.indicator
                    .display(&b.cell([reverse.dependency()], move || {
                        if reverse.get_val() {
                            Display::None
                        } else {
                            Display::Flex
                        }
                    }));
                let reverse = rtl.as_state().clone();
                self.reversed
                    .display(&b.cell([reverse.dependency()], move || {
                        if reverse.get_val() {
                            Display::Flex
                        } else {
                            Display::None
                        }
                    }));
            }
            Kind::Item => {
                self.indicator.display(Display::None);
                self.reversed.display(Display::None);
            }
        }
        Ok(())
    }
}
