//! The shadow clear affordance of a native single-line search input.
use super::{Editor, TextSubmitHandler, geometry::Geometry};
use crate::{bindings::Bindings, layout_direction::LayoutDirection};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg},
    input::{CursorIcon, MouseButton},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    var::{DerivedCell, StateCell},
};
use std::rc::Rc;

pub(super) fn notify(edit: &Editor, handler: Option<&TextSubmitHandler>) -> anyhow::Result<()> {
    if edit.active.get_val()
        && let Some(handler) = handler
    {
        let query = edit.display.get_ref().clone();
        handler(&query)?;
    }
    Ok(())
}

pub(super) fn install(
    ctx: &mut BuildContext,
    root: &mut Rect,
    clear: &mut Svg,
    scope: &Bindings,
    geometry: &Rc<Geometry>,
    (font, flow): (StateCell<f32>, DerivedCell<LayoutDirection>),
    on_search: Option<TextSubmitHandler>,
) -> gfx_ui::errors::Result<()> {
    let edit = &geometry.model;
    let id = root.id();
    let hovered = StateCell::new(ctx.scene.hovered_components().contains(&id));
    let hover = hovered.clone();
    root.on_hovered(ctx, move |_| {
        hover.set_if_changed(true);
        Ok(())
    });
    let hover = hovered.clone();
    root.on_hovered_out(ctx, move |_| {
        hover.set_if_changed(false);
        Ok(())
    });
    let available = {
        let disabled = edit.state.disabled.clone();
        let read_only = edit.state.read_only.clone();
        let focused = edit.focused.clone();
        let display = edit.display.clone();
        scope.cell(
            [
                disabled.dependency(),
                read_only.dependency(),
                focused.dependency(),
                hovered.dependency(),
                display.dependency(),
            ],
            move || {
                !disabled.get_val()
                    && !read_only.get_val()
                    && (focused.get_val() || hovered.get_val())
                    && !display.get_ref().is_empty()
            },
        )
    };
    let color = scope.cell([available.dependency()], {
        let available = available.clone();
        move || {
            if available.get_val() {
                Color {
                    r: 61,
                    g: 100,
                    b: 161,
                    a: 255,
                }
            } else {
                Color::TRANSPARENT
            }
        }
    });
    // The browser's decoration participates in layout even when transparent. Keep the
    // viewport stable as hover, focus, availability and value change.
    let extent = scope.cell([font.dependency()], move || {
        Dimension::length(if font.get_val() > 14.0 { 11.0 } else { 10.0 })
    });
    let direction = flow.clone();
    let left = scope.cell([direction.dependency()], move || {
        LengthPercentageAuto::length(if direction.get_val() == LayoutDirection::Rtl {
            3.0
        } else {
            0.0
        })
    });
    let right = scope.cell([flow.dependency()], move || {
        LengthPercentageAuto::length(if flow.get_val() == LayoutDirection::Ltr {
            3.0
        } else {
            0.0
        })
    });
    clear
        .width(&extent)
        .height(&extent)
        .flex_shrink(0.0)
        .margin_left(&left)
        .margin_right(&right)
        .current_color(&color)
        .cursor_icon(CursorIcon::Default);
    clear.data(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="2.2"><path d="M1.5 1.5l7 7m0-7l-7 7"/></svg>"#)?;
    let handle = clear.interaction_handle();
    scope.watch(available.as_state(), move |available| {
        handle.set_pointer_events(if available {
            PointerEvents::Auto
        } else {
            PointerEvents::None
        });
    });
    clear.on_mouse_down(ctx, MouseButton::Left, move |e| {
        // Focus the input, keeping the decoration out of Tab and text selection.
        if !e.is_focused(id) {
            e.request_focus_with_visibility(id, false);
        }
        Ok(())
    });
    let geometry = geometry.clone();
    clear.on_clicked(ctx, MouseButton::Left, move |e| {
        let edit = &geometry.model;
        if edit.clear_search()? {
            notify(edit, on_search.as_ref())?;
            if edit.active.get_val() {
                geometry.update(e)?;
            }
        }
        Ok(())
    });
    Ok(())
}
