//! Official recipe paint is independent of native selection and popup lifecycle.
use super::*;
use crate::native_select::{
    CONTROL_PADDING_LEFT, CONTROL_PADDING_RIGHT, GROUP_LABEL_PADDING, GROUPED_INLINE_INDENT,
    PICKER_BORDER,
};
pub(super) fn apply<W: Widget + StyleExt + WidgetTraceNode + 'static>(
    s: &mut NativeSelect<W>,
    ctx: &mut BuildContext,
    theme: &Theme,
    props: NativeSelectProps<'_>,
) -> gfx_ui::errors::Result<()> {
    let b = &s.bindings;
    let view = s.model.view();
    let style = theme.style.clone();
    let size = props.size;
    let padding_style = theme.style.clone();
    let padding = b.cell([padding_style.dependency()], move || {
        gfx_ui::lib::taffy::LengthPercentage::length(
            if padding_style.get_val() == crate::style::Style::Nova && size == NativeSelectSize::Sm
            {
                2.
            } else {
                4.
            },
        )
    });
    s.inner
        .surface
        .width(pct(100.))
        .min_width(px(0.))
        .height(&b.cell([style.dependency()], move || {
            Dimension::length(match (style.get_val(), size) {
                (crate::style::Style::Nova, NativeSelectSize::Default) => 32.,
                (crate::style::Style::Nova, _) => 28.,
                (_, NativeSelectSize::Default) => 36.,
                _ => 32.,
            })
        }))
        .border_widths(BorderWidths::all(1.))
        .pad_left(px(CONTROL_PADDING_LEFT))
        .pad_right(px(CONTROL_PADDING_RIGHT))
        .pad_top(&padding)
        .pad_bottom(&padding);
    s.inner
        .measure_host
        .width(&s.intrinsic)
        .height(px(0.))
        .opacity(0.)
        .overflow_x(Overflow::Visible)
        .overflow_y(Overflow::Visible);
    s.inner
        .measurement
        .text(&view.measure)
        .line_height_normal()
        .wrap(TextWrap::None);
    s.inner
        .measurement
        .width(Dimension::max_content())
        .flex_shrink(0.);
    s.inner.measure_host.interaction_handle().set_enabled(false);
    s.inner.measurement.exclude_from_semantics();
    let popup_measure = view.popup_measure.clone();
    // Plain visible options already share the owner's intrinsic text measurement.
    s.inner
        .popup_measurement
        .text(b.value([popup_measure.dependency()], move || {
            popup_measure.get_ref().clone().unwrap_or_default()
        }))
        .line_height_normal()
        .wrap(TextWrap::None);
    s.inner
        .popup_measurement
        .width(Dimension::max_content())
        .flex_shrink(0.)
        .exclude_from_semantics();
    // The anonymous optgroup label has its own native 2px inline padding and bold font.
    // A separate retained text node lets ordinary layout account for that box, not a width shim.
    s.inner
        .group_measurement
        .text(&view.group_measure)
        .weight(gfx_ui::text::TextWeight::BOLD)
        .wrap(TextWrap::None);
    s.inner
        .group_measurement
        .width(Dimension::max_content())
        .flex_shrink(0.)
        .pad_left(px(GROUP_LABEL_PADDING))
        .pad_right(px(GROUP_LABEL_PADDING));
    s.inner.group_measurement.exclude_from_semantics();
    s.inner
        .grouped_measurement
        .text(&view.grouped_measure)
        .wrap(TextWrap::None);
    s.inner
        .grouped_measurement
        .width(Dimension::max_content())
        .flex_shrink(0.)
        .pad_left(px(GROUPED_INLINE_INDENT));
    s.inner.grouped_measurement.exclude_from_semantics();
    s.inner.value.text(&view.text).wrap(TextWrap::None);
    s.inner
        .value_clip
        .position(absolute())
        .inset_left(px(CONTROL_PADDING_LEFT))
        .inset_right(px(CONTROL_PADDING_RIGHT))
        .inset_top(pct(50.))
        .height(px(20.))
        .translate(Affine::translate((0., -10.)))
        .clip_children(true)
        .visible(&b.cell([view.multiple.dependency()], {
            let m = view.multiple.clone();
            move || !m.get_val()
        }));
    s.inner.value.width(pct(100.)).height(px(20.));
    s.inner.value_clip.interaction_handle().set_enabled(false);
    s.inner.value.interaction_handle().set_enabled(false);
    s.inner.value.exclude_from_semantics();
    let tokens = theme.tokens.clone();
    let style = theme.style.clone();
    let size = props.size;
    let radius = b.cell([tokens.dependency(), style.dependency()], move || {
        BorderRadius::all(match (style.get_val(), size) {
            (crate::style::Style::Nova, NativeSelectSize::Default) => tokens.get_val().radius,
            (crate::style::Style::Nova, _) => (tokens.get_val().radius * 0.8).min(10.),
            _ => tokens.get_val().radius * 0.8,
        })
    });
    s.inner.surface.border_radius(&radius);
    let style = theme.style.clone();
    s.inner.surface.shadow(
        &b.cell([style.dependency()], move || {
            gfx_ui::props::RectShadow::new(0., 1., 1.).outer().strength(
                if style.get_val() == crate::style::Style::Vega {
                    1.
                } else {
                    0.
                },
            )
        }),
        Brush::Solid(crate::theme::alpha(Color::BLACK, 0.05)),
    );

    let d = view.disabled.clone();
    s.inner
        .root
        .opacity(&b.cell([d.dependency()], move || if d.get_val() { 0.5 } else { 1. }));
    let a = s.interaction.state.clone();
    let t = theme.tokens.clone();
    let v = view.clone();
    let colors = b.cell(
        [a.dependency(), t.dependency(), v.invalid.dependency()],
        move || {
            let a = a.get_val();
            let t = t.get_val();
            let dark = t.mode == crate::theme::Mode::Dark;
            crate::style::ControlColors {
                background: if dark {
                    crate::theme::alpha(t.input, if a.hovered { 0.5 } else { 0.3 })
                } else {
                    Color::TRANSPARENT
                },
                foreground: t.foreground,
                border: if v.invalid.get_val() {
                    crate::theme::alpha(t.destructive, if dark { 0.5 } else { 1. })
                } else if a.focused {
                    t.ring
                } else {
                    t.input
                },
                ring: if v.invalid.get_val() {
                    crate::theme::alpha(t.destructive, if dark { 0.4 } else { 0.2 })
                } else if a.focused {
                    crate::theme::alpha(t.ring, 0.5)
                } else {
                    Color::TRANSPARENT
                },
            }
        },
    );
    let colors = crate::motion::bind(ctx, s.id(), b, colors.as_state(), &theme.motion);
    s.inner
        .surface
        .color(b.value([colors.dependency()], {
            let c = colors.clone();
            move || Brush::Solid(c.get_val().background)
        }))
        .border_color(b.value([colors.dependency()], {
            let c = colors.clone();
            move || Brush::Solid(c.get_val().border)
        }));
    s.inner
        .ring
        .position(absolute())
        .inset_left(px(-3.))
        .inset_top(px(-3.))
        .inset_right(px(-3.))
        .inset_bottom(px(-3.))
        .border_widths(BorderWidths::all(3.))
        .color(Color::TRANSPARENT)
        .border_color(b.value([colors.dependency()], {
            let c = colors.clone();
            move || Brush::Solid(c.get_val().ring)
        }))
        .border_radius(&b.cell([radius.dependency()], move || {
            let r = radius.get_val();
            BorderRadius::all(r.top_left + 3.)
        }));
    s.inner.ring.interaction_handle().set_enabled(false);
    s.inner.ring.exclude_from_semantics();
    s.inner.arrow.data(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"##)?;
    s.inner
        .arrow
        .width(px(16.))
        .height(px(16.))
        .position(absolute())
        .inset_right(px(10.))
        .inset_top(pct(50.))
        .translate(Affine::translate((0., -8.)))
        .exclude_from_semantics();
    s.inner.arrow.interaction_handle().set_enabled(false);
    let t = theme.tokens.clone();
    s.inner
        .arrow
        .current_color(&b.cell([t.dependency()], move || t.get_val().muted_foreground));
    s.inner
        .list
        .root
        .width(&s.list_width)
        .height(&s.list_height)
        .position(absolute())
        .inset_left(px(0.))
        .inset_top(px(0.))
        .translate(&s.matrix)
        .color(Color::WHITE)
        .border_color(Color::rgb(118, 118, 118))
        .border_widths(&b.cell([view.multiple.dependency()], {
            let multiple = view.multiple.clone();
            move || {
                BorderWidths::all(if multiple.get_val() {
                    0.
                } else {
                    PICKER_BORDER
                })
            }
        }))
        .clip_children(true)
        .flex_direction(flex_column());
    s.inner.list.visible(
        &b.cell([view.multiple.dependency(), view.open.dependency()], {
            let v = view.clone();
            move || v.multiple.get_val() || v.open.get_val()
        }),
    );
    let tokens = theme.tokens.clone();
    s.inner.list.cursor.ring = b
        .cell([tokens.dependency()], move || {
            crate::theme::alpha(tokens.get_val().ring, 0.5)
        })
        .as_state()
        .clone();
    let style = theme.style.clone();
    let multiple = view.multiple.clone();
    let padding = b.cell([style.dependency(), multiple.dependency()], move || {
        gfx_ui::lib::taffy::LengthPercentage::length(if !multiple.get_val() {
            0.
        } else if style.get_val() == crate::style::Style::Nova && size == NativeSelectSize::Sm {
            2.
        } else {
            4.
        })
    });
    s.inner
        .list
        .content
        .width(pct(100.))
        .flex_shrink(0.)
        .flex_direction(flex_column())
        .pad_top(&padding)
        .pad_bottom(&padding)
        .translate(&s.model.scroll().matrix);
    s.rail.bind_side(
        b,
        &mut s.inner.list.rail_track,
        &mut s.inner.list.content,
        view.direction.clone(),
    );
    s.inner
        .list
        .body
        .width(pct(100.))
        .flex_direction(flex_column())
        .flex_shrink(0.)
        .gap(px(0.));
    let t = theme.tokens.clone();
    ctx.provide_default_text_style(
        s.id(),
        b.value([t.dependency()], move || TextStyle {
            family: Some(crate::theme::FONT_FAMILY),
            font_size: Some(14.),
            line_height: Some(20.0.into()),
            color: Some(Brush::Solid(t.get_val().foreground)),
            ..Default::default()
        }),
    )?;
    Ok(())
}
