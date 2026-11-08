//! One visible SV marker, with independent native range targets for both editing axes.
use super::{ColorPickerContext, ColorPickerSnapshot, color::Hsva};
use crate::{bindings::Bindings, native_alias::native_alias, owner::Owner, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Rect,
    ids::ElementId,
    input::{CursorIcon, ElementState, Key, NamedKey},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, Point},
    macros::{WidgetTrace, component},
    prelude::*,
    props::{BorderRadius, BorderWidths},
    scene::scene_ctx::SceneCtx,
    semantics::{AutomationValue, SemanticNumericRange, SemanticOrientation, SemanticRole},
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};
mod pointer;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    Saturation,
    Brightness,
}
impl Axis {
    fn index(self) -> usize {
        match self {
            Self::Saturation => 0,
            Self::Brightness => 1,
        }
    }
}
#[component(hierarchy:root {marker x_axis y_axis})]
struct Surface {
    #[child]
    root: Rect,
    #[child]
    marker: Rect,
    #[child]
    x_axis: Rect,
    #[child]
    y_axis: Rect,
}
#[derive(Clone, Copy, PartialEq)]
struct Appearance {
    hue: f64,
    saturation: f64,
    brightness: f64,
    color: Color,
    border: Color,
    disabled: bool,
    enabled: bool,
}
#[derive(WidgetTrace)]
pub struct ColorArea {
    #[widget_trace]
    inner: Box<Surface>,
    owner: Owner,
    bindings: Bindings,
    pointer: Rc<pointer::Pointer>,
    context: Option<ColorPickerContext>,
    theme: Option<Theme>,
    appearance: Option<Appearance>,
    last_reset: u64,
    marker: StateCell<Affine>,
    range: StateCell<Affine>,
    ready: StateCell<bool>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ColorArea>> {
    let inner = Surface::build(ctx)?;
    let owner = Owner::new(ctx, inner.as_ref(), "Color area")?;
    let pointer = pointer::Pointer::new(ctx, inner.id())?;
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    Ok(Box::new(ColorArea {
        inner,
        owner,
        bindings,
        pointer,
        context: None,
        theme: None,
        appearance: None,
        last_reset: 0,
        marker: StateCell::new(Affine::IDENTITY),
        range: StateCell::new(Affine::IDENTITY),
        ready: StateCell::new(false),
    }))
}
impl ColorArea {
    pub fn surface_mut(&mut self) -> &mut Rect {
        self.inner.root.as_mut()
    }
    pub fn marker_mut(&mut self) -> &mut Rect {
        self.inner.marker.as_mut()
    }
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ColorPickerContext,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        context.model()?.validate(ctx)?;
        self.bindings.clear();
        self.inner.root.drop_events(ctx)?;
        self.context = Some(context.clone());
        self.theme = Some(theme.clone());
        self.appearance = None;
        self.pointer.context.replace(Some(context.clone()));
        self.pointer.stop();
        self.inner
            .root
            .position(relative())
            .height(px(160.))
            .width(pct(100.))
            .border_radius(BorderRadius::all(8.))
            .semantic_role(SemanticRole::Group)
            .accessible_name("Saturation and brightness")
            .cursor_icon(CursorIcon::Crosshair);
        self.inner
            .marker
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(px(12.))
            .height(px(12.))
            .translate(&self.marker)
            .visible(&self.ready)
            .border_radius(BorderRadius::all(999.))
            .border_widths(BorderWidths::all(2.))
            .border_color(Color::WHITE)
            .exclude_from_semantics();
        self.inner.marker.set_pointer_events(PointerEvents::None);
        let targets = [self.inner.x_axis.id(), self.inner.y_axis.id()];
        for (target, axis) in [
            (&mut self.inner.x_axis, Axis::Saturation),
            (&mut self.inner.y_axis, Axis::Brightness),
        ] {
            target.drop_events(ctx)?;
            target
                .position(absolute())
                .inset_left(px(0.))
                .inset_top(px(0.))
                .width(px(1.))
                .height(px(1.))
                .translate(&self.range)
                .visible(&self.ready)
                .color(Color::TRANSPARENT)
                .semantic_role(SemanticRole::Slider)
                .semantic_numeric_range(
                    SemanticNumericRange::new(0., 100.).map_err(anyhow::Error::new)?,
                )
                .semantic_orientation(if axis == Axis::Saturation {
                    SemanticOrientation::Horizontal
                } else {
                    SemanticOrientation::Vertical
                })
                .accessible_name(if axis == Axis::Saturation {
                    "Saturation (%)"
                } else {
                    "Brightness (%)"
                });
            target.set_pointer_events(PointerEvents::None);
            let selected = self.pointer.axis.clone();
            target.on_focused(ctx, move |_| {
                selected.set_if_changed(axis);
                Ok(())
            });
            let current = context.clone();
            target.on_set_value_requested(ctx, move |event| {
                let AutomationValue::Number(value) = event.event.value else {
                    anyhow::bail!("Color axis needs a numeric value")
                };
                anyhow::ensure!(value.is_finite(), "Color axis must be finite");
                let snapshot = current.snapshot()?;
                let value = value.clamp(0., 100.) / 100.;
                current.set_saturation_value(
                    if axis == Axis::Saturation {
                        value
                    } else {
                        snapshot.saturation
                    },
                    if axis == Axis::Brightness {
                        value
                    } else {
                        snapshot.brightness
                    },
                )?;
                Ok(())
            });
            let current = context.clone();
            target.on_keyboard_input(ctx, move |event, mods| {
                if event.event.state != ElementState::Pressed {
                    return Ok(());
                }
                let snapshot = current.snapshot()?;
                if !snapshot.active || snapshot.disabled {
                    return Ok(());
                }
                let mut s = snapshot.saturation;
                let mut v = snapshot.brightness;
                let step = if mods.shift_key() { 0.1 } else { 0.01 };
                let focused = match event.event.logical_key {
                    Key::Named(NamedKey::ArrowLeft) => {
                        s -= step;
                        Axis::Saturation
                    }
                    Key::Named(NamedKey::ArrowRight) => {
                        s += step;
                        Axis::Saturation
                    }
                    Key::Named(NamedKey::ArrowUp) => {
                        v += step;
                        Axis::Brightness
                    }
                    Key::Named(NamedKey::ArrowDown) => {
                        v -= step;
                        Axis::Brightness
                    }
                    Key::Named(NamedKey::Home) => {
                        if axis == Axis::Saturation {
                            s = 0.
                        } else {
                            v = 0.
                        };
                        axis
                    }
                    Key::Named(NamedKey::End) => {
                        if axis == Axis::Saturation {
                            s = 1.
                        } else {
                            v = 1.
                        };
                        axis
                    }
                    Key::Named(NamedKey::PageUp) => {
                        if axis == Axis::Saturation {
                            s += 0.1
                        } else {
                            v += 0.1
                        };
                        axis
                    }
                    Key::Named(NamedKey::PageDown) => {
                        if axis == Axis::Saturation {
                            s -= 0.1
                        } else {
                            v -= 0.1
                        };
                        axis
                    }
                    _ => return Ok(()),
                };
                current.set_saturation_value(s.clamp(0., 1.), v.clamp(0., 1.))?;
                event.request_focus_with_visibility(targets[focused.index()], true);
                Ok(())
            });
        }
        self.pointer
            .install(ctx, self.inner.root.as_mut(), targets)?;
        let redraw = self.inner.root.get_base().get_redraw_signal();
        self.bindings
            .watch(context.model()?.revision(), move |_| redraw.set(true));
        self.last_reset = context.model()?.reset_version();
        self.update(ctx, &context.snapshot()?)?;
        Ok(())
    }
    fn update(
        &mut self,
        ctx: &BuildContext,
        snapshot: &ColorPickerSnapshot,
    ) -> gfx_ui::errors::Result<()> {
        let focused = ctx.focused_element();
        let has_focus =
            [Some(self.inner.x_axis.id()), Some(self.inner.y_axis.id())].contains(&focused);
        let next = Appearance {
            hue: snapshot.hue,
            saturation: snapshot.saturation,
            brightness: snapshot.brightness,
            color: Color {
                a: 255,
                ..snapshot.preview
            },
            border: if has_focus {
                self.theme.as_ref().unwrap().tokens.get_val().ring
            } else {
                Color::WHITE
            },
            disabled: snapshot.disabled,
            enabled: snapshot.active && !snapshot.disabled && self.ready.get_val(),
        };
        let previous = self.appearance;
        // SDK setters request a frame even for equal values. Publish only changed derived
        // attributes, so an idle area quiesces and authored unrelated styling stays intact.
        if previous.is_none_or(|old| old.hue != next.hue) {
            let [r, g, b, a] = Hsva::new(next.hue, 1., 1., 255)
                .ok_or_else(|| anyhow::anyhow!("Invalid color hue"))?
                .rgba();
            self.inner.root.color(Brush::FourCorner {
                top_left: Color::WHITE,
                top_right: Color { r, g, b, a },
                bottom_left: Color::BLACK,
                bottom_right: Color::BLACK,
            });
        }
        if previous.is_none_or(|old| old.disabled != next.disabled) {
            self.inner
                .root
                .opacity(if next.disabled { 0.5 } else { 1. });
        }
        if previous.is_none_or(|old| old.color != next.color) {
            self.inner.marker.color(next.color);
        }
        if previous.is_none_or(|old| old.border != next.border) {
            self.inner.marker.border_color(next.border);
        }
        for (target, value, old_value) in [
            (
                &mut self.inner.x_axis,
                next.saturation,
                previous.map(|old| old.saturation),
            ),
            (
                &mut self.inner.y_axis,
                next.brightness,
                previous.map(|old| old.brightness),
            ),
        ] {
            if old_value != Some(value) {
                target.semantic_value(value * 100.);
            }
            if previous.is_none_or(|old| old.enabled != next.enabled) {
                target.semantic_disabled(!next.enabled);
                target.interaction_handle().set_focus_target(next.enabled);
            }
        }
        self.appearance = Some(next);
        Ok(())
    }
}
fn before(
    area: &mut ColorArea,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    if let Some(context) = area.context.clone() {
        let model = context.model()?;
        let reset = model.reset_version();
        if reset != area.last_reset {
            area.pointer.stop();
            area.last_reset = reset;
        }
        area.update(ctx, &model.snapshot()?)?;
    }
    area.inner.before_compute_layout(ctx, visible)
}
fn after(area: &mut ColorArea, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let base = area.inner.root.get_base();
    let size = base.get_size();
    let marker_size = area.inner.marker.get_base().get_size();
    let half = (
        f64::from(marker_size.0) * 0.5,
        f64::from(marker_size.1) * 0.5,
    );
    let geometry = base
        .inverse_world_transform()
        .filter(|_| size.0 > 0. && size.1 > 0.)
        .map(|inverse| pointer::Geometry {
            inverse,
            size,
            half,
        });
    let ready = geometry.is_some();
    let readiness_changed = area.ready.get_val() != ready;
    area.ready.set_if_changed(ready);
    area.pointer.geometry.set(geometry);
    if !ready {
        area.pointer.stop();
    }
    let Some(context) = &area.context else {
        return Ok(false);
    };
    let snapshot = context.snapshot()?;
    area.update(&ctx.build_context(), &snapshot)?;
    let x = snapshot.saturation * f64::from(size.0);
    let y = (1. - snapshot.brightness) * f64::from(size.1);
    let marker = Affine::translate((x - half.0, y - half.1));
    let range = Affine::translate((x, y));
    let changed =
        readiness_changed || area.marker.get_val() != marker || area.range.get_val() != range;
    area.marker.set_if_changed(marker);
    area.range.set_if_changed(range);
    if (!ready || !snapshot.active || snapshot.disabled)
        && ctx
            .build_context()
            .focused_element()
            .is_some_and(|focused| {
                [area.inner.x_axis.id(), area.inner.y_axis.id()].contains(&focused)
            })
    {
        ctx.request_clear_focus();
    }
    Ok(changed)
}
fn hit(
    area: &ColorArea,
    result: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    area.inner.hit_test(result, point, clip)
}
native_alias!([] ColorArea=>Surface,build:build,before:before,hit:hit,after:after);
