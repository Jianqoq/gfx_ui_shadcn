//! Paint, typography and layout for the Sonner card's actual native parts.
use super::super::{
    SonnerKind,
    model::{Model, Record},
};
use super::{
    SonnerRow,
    skin::{FAMILY, MEDIUM, Palette},
    transitions::policy,
};
use crate::{
    bindings::Bindings,
    direction::Direction,
    motion,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Display, FlexDirection, LengthPercentage, LengthPercentageAuto},
    motion::MotionPolicy,
    prelude::*,
    props::{BorderRadius, BorderWidths, RectShadow, RectShadowLayer},
    semantics::SemanticRole,
    text::{TextWeight, TextWrap},
    var::StateCell,
};
use std::rc::Rc;

impl SonnerRow {
    pub(super) fn bind_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        palette: &StateCell<Palette>,
        styled: &StateCell<bool>,
    ) {
        let scope = &self.bindings;
        let p = palette.clone();
        let active = styled.clone();
        let background = scope.value([p.dependency(), active.dependency()], move || {
            Brush::Solid(if active.get_val() {
                p.get_val().background
            } else {
                Color::TRANSPARENT
            })
        });
        let p = palette.clone();
        let active = styled.clone();
        let border = scope.value([p.dependency(), active.dependency()], move || {
            Brush::Solid(if active.get_val() {
                p.get_val().border
            } else {
                Color::TRANSPARENT
            })
        });
        let p = palette.clone();
        let active = styled.clone();
        let radius = scope.cell([p.dependency(), active.dependency()], move || {
            BorderRadius::all(if active.get_val() {
                p.get_val().radius
            } else {
                0.0
            })
        });
        let active = styled.clone();
        let stroke = scope.cell([active.dependency()], move || {
            BorderWidths::all(if active.get_val() { 1.0 } else { 0.0 })
        });
        self.root
            .color(background)
            .border_color(border)
            .border_radius(&radius)
            .border_widths(&stroke);
        let active = styled.clone();
        self.root
            .shadows(scope.value([active.dependency()], move || {
                if active.get_val() {
                    vec![RectShadowLayer::new(
                        RectShadow::new(0.0, 4.0, 6.0).outer(),
                        alpha(Color::BLACK, 0.1),
                    )]
                } else {
                    Vec::new()
                }
            }));
        let focus = StateCell::new(false);
        let value = focus.clone();
        self.root.on_focused(ctx, move |e| {
            value.set_if_changed(e.event.focus_visible);
            Ok(())
        });
        let value = focus.clone();
        self.root.on_blurred(ctx, move |_| {
            value.set_if_changed(false);
            Ok(())
        });
        let mode = theme.motion.clone();
        let target = scope.cell([focus.dependency(), mode.dependency()], move || {
            (
                if focus.get_val() { 1.0 } else { 0.0 },
                policy(mode.get_val(), true, 200),
                motion::CSS_EASE,
            )
        });
        let opacity = motion::bind_target(ctx, self.id(), scope, target.as_state());
        let p = palette.clone();
        self.ring
            .position(absolute())
            .inset_left(px(-2.0))
            .inset_right(px(-2.0))
            .inset_top(px(-2.0))
            .inset_bottom(px(-2.0))
            .border_radius(&scope.cell([p.dependency()], move || {
                BorderRadius::all(p.get_val().radius + 2.0)
            }))
            .border_widths(BorderWidths::all(2.0))
            .color(Color::TRANSPARENT)
            .border_color(scope.value([opacity.dependency()], move || {
                Brush::Solid(alpha(Color::BLACK, 0.2 * opacity.get_val()))
            }));
        self.ring.set_pointer_events(PointerEvents::None);
        self.ring.semantics_handle().set_excluded(true);
    }

    pub(super) fn bind_content(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        model: &Rc<Model>,
        record: &Rc<Record>,
        palette: &StateCell<Palette>,
        styled: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<()> {
        let scope = &self.bindings;
        let p = model.props.clone();
        let rtl = scope.cell([p.dependency()], move || {
            p.get_ref().direction == Direction::Rtl
        });
        let dir = rtl.clone();
        let active = styled.clone();
        let padding = scope.cell([active.dependency()], move || {
            LengthPercentage::length(if active.get_val() { 16.0 } else { 0.0 })
        });
        self.body
            .pad(&padding)
            .gap(px(6.0))
            .min_width(px(0.0))
            .align_items(align_center())
            .flex_direction(&scope.cell([dir.dependency()], move || {
                if dir.get_val() {
                    FlexDirection::RowReverse
                } else {
                    FlexDirection::Row
                }
            }));
        // Sonner's unstyled content is block flow. Fill the native flex-only wrapper so
        // percentages resolve against the row; styled content keeps its intrinsic column.
        let active = styled.clone();
        self.content
            .flex_grow(&scope.cell([active.dependency()], move || {
                if active.get_val() { 0.0 } else { 1.0 }
            }))
            .flex_direction(flex_column())
            .gap(px(2.0))
            .min_width(px(0.0));
        self.custom.width(pct(100.0)).min_width(px(0.0));
        let notice = record.notice.clone();
        let title = scope.value([notice.dependency()], move || {
            notice.get_ref().title.clone()
        });
        let notice = record.notice.clone();
        let description = scope.value([notice.dependency()], move || {
            notice
                .get_ref()
                .options
                .description
                .clone()
                .unwrap_or_default()
        });
        let p = palette.clone();
        let title_color = scope.value([p.dependency()], move || {
            Brush::Solid(p.get_val().foreground)
        });
        let p = palette.clone();
        let description_color = scope.value([p.dependency()], move || {
            Brush::Solid(p.get_val().description)
        });
        self.title
            .text(title)
            .family(FAMILY)
            .font_size(13.0)
            .line_height(19.5)
            .weight(MEDIUM)
            .color(title_color)
            .min_width(px(0.0))
            .semantic_role(SemanticRole::Heading);
        self.title.wrap(TextWrap::WordOrGlyph);
        self.description
            .text(description)
            .family(FAMILY)
            .font_size(13.0)
            .line_height(18.1875)
            .weight(TextWeight::NORMAL)
            .color(description_color)
            .min_width(px(0.0))
            .semantic_role(SemanticRole::Paragraph);
        self.description.wrap(TextWrap::WordOrGlyph);
        let source = record.notice.clone();
        display(self.title.as_mut(), scope, &record.notice, move || {
            source.get_ref().custom.is_none()
        });
        let source = record.notice.clone();
        display(
            self.description.as_mut(),
            scope,
            &record.notice,
            move || {
                source
                    .get_ref()
                    .options
                    .description
                    .as_ref()
                    .is_some_and(|text| !text.is_empty())
            },
        );
        let source = record.notice.clone();
        display(self.custom.as_mut(), scope, &record.notice, move || {
            source.get_ref().custom.is_some()
        });
        let source = record.notice.clone();
        display(self.icon.as_mut(), scope, &record.notice, move || {
            source.get_ref().kind != SonnerKind::Default
        });
        let source = record.notice.clone();
        display(self.status.as_mut(), scope, &record.notice, move || {
            !matches!(
                source.get_ref().kind,
                SonnerKind::Default | SonnerKind::Loading
            )
        });
        let source = record.notice.clone();
        display(
            self.spinner.root.as_mut(),
            scope,
            &record.notice,
            move || source.get_ref().kind == SonnerKind::Loading,
        );
        let left = rtl.clone();
        let right = rtl.clone();
        self.icon
            .width(px(16.0))
            .height(px(16.0))
            .flex_shrink(0.0)
            .margin_left(&scope.cell([left.dependency()], move || {
                LengthPercentageAuto::length(if left.get_val() { 4.0 } else { -3.0 })
            }))
            .margin_right(&scope.cell([right.dependency()], move || {
                LengthPercentageAuto::length(if right.get_val() { -3.0 } else { 4.0 })
            }));
        self.icon.semantics_handle().set_excluded(true);
        let dir = rtl.clone();
        let p = palette.clone();
        let ink = scope.cell([p.dependency()], move || p.get_val().foreground);
        self.status
            .position(absolute())
            .width(px(16.0))
            .height(px(16.0))
            .inset_left(&scope.cell([dir.dependency()], move || {
                LengthPercentageAuto::length(if dir.get_val() { 0.0 } else { -1.0 })
            }))
            .current_color(&ink);
        let mode = theme.motion.clone();
        let source = record.notice.clone();
        let stack = record.stack.clone();
        let motion = scope.cell(
            [mode.dependency(), source.dependency(), stack.dependency()],
            move || {
                let s = stack.get_val();
                if source.get_ref().kind == SonnerKind::Loading
                    && s.visible
                    && !s.ending
                    && (s.expanded || s.index == 0)
                {
                    mode.get_val()
                } else {
                    MotionPolicy::Instant
                }
            },
        );
        let spinner_theme = Theme {
            motion: motion.as_state().clone(),
            ..theme.clone()
        };
        self.spinner
            .configure(ctx, &spinner_theme, Default::default())?;
        self.spinner.root.current_color(&ink);
        Ok(())
    }
}

fn display<W: Widget + StyleExt>(
    widget: &mut W,
    scope: &Bindings,
    notice: &gfx_ui::var::State<Rc<super::super::state::Notice>>,
    show: impl Fn() -> bool + 'static,
) {
    let visible = scope.cell([notice.dependency()], show);
    let active = visible.clone();
    widget
        .visible(&visible)
        .display(&scope.cell([active.dependency()], move || {
            if active.get_val() {
                Display::Flex
            } else {
                Display::None
            }
        }));
}
