use super::{
    super::{
        ActionOutcome, CloseReason, SonnerKind,
        model::{Model, Record},
    },
    skin::{CLOSE, FAMILY, MEDIUM, Palette, styled},
};
use crate::{
    bindings::Bindings,
    direction::Direction,
    interaction::Control,
    motion,
    style::ControlColors,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    input::CursorIcon,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentageAuto},
    macros::component,
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::{SemanticRole, SemanticText},
    text::{TextAlign, TextWrap},
    var::StateCell,
};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Copy)]
pub(super) enum Part {
    Close,
    Cancel,
    Action,
}

#[component(hierarchy:root {text icon ring},initialize:initialize)]
pub(super) struct RowButton {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    text: Text,
    #[child]
    icon: Svg,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl RowButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        model: &Rc<Model>,
        record: &Rc<Record>,
        palette: &StateCell<Palette>,
        part: Part,
    ) -> gfx_ui::errors::Result<()> {
        let bindings = &self.bindings;
        let close = matches!(part, Part::Close);
        let props = model.props.clone();
        let notice = record.notice.clone();
        let visible = bindings.cell([props.dependency(), notice.dependency()], move || {
            let props = props.get_ref();
            let notice = notice.get_ref();
            match part {
                Part::Close => {
                    notice.kind != SonnerKind::Loading
                        && notice.custom.is_none()
                        && notice.options.close_button.unwrap_or(props.close_button)
                }
                Part::Cancel => notice.options.cancel.is_some(),
                Part::Action => notice.options.action.is_some(),
            }
        });
        let shown = visible.clone();
        let display = bindings.cell([shown.dependency()], move || {
            if shown.get_val() {
                Display::Flex
            } else {
                Display::None
            }
        });
        let props = model.props.clone();
        let notice = record.notice.clone();
        let label = bindings.value(
            [props.dependency(), notice.dependency()],
            move || match part {
                Part::Close => props.get_ref().close_label.clone(),
                Part::Cancel => notice
                    .get_ref()
                    .options
                    .cancel
                    .as_ref()
                    .map(|action| action.label.clone())
                    .unwrap_or_default(),
                Part::Action => notice
                    .get_ref()
                    .options
                    .action
                    .as_ref()
                    .map(|action| action.label.clone())
                    .unwrap_or_default(),
            },
        );
        let s = record.stack.clone();
        let props = model.props.clone();
        let notice = record.notice.clone();
        let disabled = bindings.cell(
            [s.dependency(), props.dependency(), notice.dependency()],
            move || {
                let s = s.get_val();
                let notice = notice.get_ref();
                s.ending
                    || !s.visible
                    || !s.expanded && s.index != 0 && styled(&props.get_ref(), &notice)
                    || notice.options.dismissible == Some(false) && !matches!(part, Part::Action)
            },
        );
        let control = Control::default();
        control.install(self.root.as_mut(), ctx, bindings, disabled.as_state());
        // When the pointer is directly over a button, its hover callback is the
        // frontmost one delivered on a stationary hit refresh.
        let hover = Rc::downgrade(model);
        bindings.watch(&control.state, move |state| {
            if state.hovered
                && let Some(model) = hover.upgrade()
            {
                model.set_expanded(true);
            }
        });
        let target = Rc::downgrade(record);
        let store = Rc::downgrade(model);
        self.root.on_activated(ctx, move |_| {
            let (Some(record), Some(model)) = (target.upgrade(), store.upgrade()) else {
                return Ok(());
            };
            if !record.accepts_input() {
                return Ok(());
            }
            let notice = record.notice.get_ref().clone();
            let reason = match part {
                Part::Close if notice.options.dismissible != Some(false) => CloseReason::Dismissed,
                Part::Cancel if notice.options.dismissible != Some(false) => {
                    if let Some(action) = &notice.options.cancel {
                        (action.run)()?;
                    }
                    CloseReason::Cancel
                }
                Part::Action => {
                    let Some(action) = &notice.options.action else {
                        return Ok(());
                    };
                    if (action.run)()? == ActionOutcome::KeepOpen {
                        return Ok(());
                    }
                    CloseReason::Action
                }
                _ => return Ok(()),
            };
            model.manager().finish(&notice, reason, None);
            Ok(())
        });
        let label_semantic = label.clone();
        self.root
            .visible(&visible)
            .display(&display)
            .semantic_role(SemanticRole::Button)
            .accessible_name(SemanticText::computed(move || {
                label_semantic.as_state().get_ref().clone()
            }))
            .height(px(if close { 20.0 } else { 24.0 }))
            .flex_shrink(0.0)
            .flex_direction(flex_row())
            .align_items(align_center())
            .justify_content(justify_center())
            .cursor_icon(CursorIcon::Pointer);
        let palette_source = palette.clone();
        let control_state = control.state.clone();
        let tokens = theme.tokens.clone();
        let policy = theme.motion.clone();
        let notice = record.notice.clone();
        let props = model.props.clone();
        let paint = bindings.cell(
            [
                palette.dependency(),
                control_state.dependency(),
                tokens.dependency(),
                policy.dependency(),
                notice.dependency(),
                props.dependency(),
            ],
            move || {
                let p = palette_source.get_val();
                let state = control_state.get_val();
                let props = props.get_ref();
                let notice = notice.get_ref();
                let (background, border) = match part {
                    Part::Close if state.hovered => (p.close_hover, p.close_hover_border),
                    Part::Close => (p.close, p.close_border),
                    Part::Action => (p.action, Color::TRANSPARENT),
                    Part::Cancel => (p.cancel, Color::TRANSPARENT),
                };
                let (background, border) = if styled(&props, &notice) {
                    (background, border)
                } else {
                    (Color::TRANSPARENT, Color::TRANSPARENT)
                };
                let policy = if policy.get_val().duration().is_some() {
                    MotionPolicy::Animated(Duration::from_millis(200))
                } else {
                    MotionPolicy::Instant
                };
                (
                    ControlColors {
                        background,
                        border,
                        foreground: Color::TRANSPARENT,
                        ring: Color::TRANSPARENT,
                    },
                    policy,
                    motion::CSS_EASE,
                )
            },
        );
        let colors = motion::bind_target(ctx, self.id(), bindings, paint.as_state());
        let background = colors.clone();
        self.root
            .color(bindings.value([background.dependency()], move || {
                Brush::Solid(background.get_val().background)
            }))
            .border_color(bindings.value([colors.dependency()], move || {
                Brush::Solid(colors.get_val().border)
            }))
            .border_radius(BorderRadius::all(if close { 10.0 } else { 4.0 }))
            .border_widths(BorderWidths::all(if close { 1.0 } else { 0.0 }));
        let fg = palette.clone();
        let foreground = bindings.cell([palette.dependency()], move || {
            let p = fg.get_val();
            match part {
                Part::Close => p.close_text,
                Part::Action => p.action_text,
                Part::Cancel => p.action,
            }
        });
        let style = model.props.clone();
        let rtl = bindings.cell([style.dependency()], move || {
            style.get_ref().direction == Direction::Rtl
        });
        if close {
            let left = rtl.clone();
            let right = rtl.clone();
            self.root
                .position(absolute())
                .width(px(20.0))
                .inset_top(px(-7.0))
                .inset_left(&bindings.cell([left.dependency()], move || {
                    if left.get_val() {
                        LengthPercentageAuto::auto()
                    } else {
                        LengthPercentageAuto::length(-7.0)
                    }
                }))
                .inset_right(&bindings.cell([right.dependency()], move || {
                    if right.get_val() {
                        LengthPercentageAuto::length(-7.0)
                    } else {
                        LengthPercentageAuto::auto()
                    }
                }));
            self.icon.data(CLOSE)?;
            self.icon
                .width(px(12.0))
                .height(px(12.0))
                .current_color(&foreground);
            self.text.visible(false).display(Display::None);
        } else {
            let left = rtl.clone();
            let right = rtl.clone();
            self.root
                .pad_left(px(8.0))
                .pad_right(px(8.0))
                .margin_left(&bindings.cell([left.dependency()], move || {
                    if left.get_val() {
                        LengthPercentageAuto::length(0.0)
                    } else {
                        LengthPercentageAuto::auto()
                    }
                }))
                .margin_right(&bindings.cell([right.dependency()], move || {
                    if right.get_val() {
                        LengthPercentageAuto::auto()
                    } else {
                        LengthPercentageAuto::length(0.0)
                    }
                }));
            let ink = foreground.clone();
            let color = bindings.value([ink.dependency()], move || Brush::Solid(ink.get_val()));
            self.text
                .text(label)
                .font_size(12.0)
                .line_height(18.0)
                .family(FAMILY)
                .weight(MEDIUM)
                .color(color)
                .align(TextAlign::Center);
            self.text.wrap(TextWrap::None);
            self.icon.visible(false).display(Display::None);
        }
        self.icon.set_pointer_events(PointerEvents::None);
        self.text.set_pointer_events(PointerEvents::None);
        let focus = control.state;
        let target = bindings.cell([focus.dependency(), theme.motion.dependency()], {
            let policy = theme.motion.clone();
            move || {
                (
                    if focus.get_val().focused { 1.0 } else { 0.0 },
                    if policy.get_val().duration().is_some() {
                        MotionPolicy::Animated(Duration::from_millis(200))
                    } else {
                        MotionPolicy::Instant
                    },
                    motion::CSS_EASE,
                )
            }
        });
        let focus = motion::bind_target(ctx, self.id(), bindings, target.as_state());
        self.ring
            .position(absolute())
            .inset_left(px(-2.0))
            .inset_right(px(-2.0))
            .inset_top(px(-2.0))
            .inset_bottom(px(-2.0))
            .border_radius(BorderRadius::all(if close { 12.0 } else { 6.0 }))
            .border_widths(BorderWidths::all(2.0))
            .color(Color::TRANSPARENT)
            .border_color(bindings.value([focus.dependency()], move || {
                Brush::Solid(alpha(
                    Color::BLACK,
                    focus.get_val() * if close { 0.2 } else { 0.4 },
                ))
            }));
        self.ring.set_pointer_events(PointerEvents::None);
        self.ring.semantics_handle().set_excluded(true);
        Ok(())
    }
}
