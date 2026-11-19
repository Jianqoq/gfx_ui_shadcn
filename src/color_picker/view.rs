//! Composes retained native controls; the host owns Popup, Apply and persistence.
use super::{
    ColorArea, ColorPickerContext, ColorPickerEvents, ColorPickerSnapshot, ColorPickerState,
    model::Model, paint,
};
use crate::{
    bindings::Bindings,
    checkable::ChangeDecision,
    direction::DirectionProvider,
    input::{Input, InputEvents, InputProps, InputState},
    slider::{Slider, SliderEvents, SliderProps, SliderScale, SliderState, SliderValue},
    style::Style,
    theme::{Theme, Tokens},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{CanvasView, Rect},
    interaction::PointerEvents,
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
};
use std::{cell::Cell, rc::Rc};

#[derive(Clone, Copy)]
pub struct ColorPickerProps<'a> {
    pub accessible_name: &'a str,
}
impl Default for ColorPickerProps<'_> {
    fn default() -> Self {
        Self {
            accessible_name: "RGBA color",
        }
    }
}
#[derive(Clone)]
struct Appearance {
    preview: Color,
    tokens: Tokens,
    enabled: bool,
    disabled: bool,
    border: Color,
}
#[component(
    hierarchy:root {
        axes {
            area
            hue
            alpha_surface {alpha_clip {alpha_checker} alpha}
        }
        footer {swatch_clip {swatch_checker swatch} hex}
    },
    initialize:initialize,
    prepare:prepare
)]
pub struct ColorPicker {
    #[child]
    pub root: Rect,
    #[child]
    axes: DirectionProvider<Rect>,
    #[child]
    pub area: ColorArea,
    #[child]
    pub hue: Slider,
    #[child]
    alpha_surface: Rect,
    #[child]
    alpha_clip: Rect,
    #[child]
    alpha_checker: CanvasView,
    #[child]
    pub alpha: Slider,
    #[child]
    pub footer: Rect,
    #[child]
    swatch_clip: Rect,
    #[child]
    swatch_checker: CanvasView,
    #[child]
    pub swatch: Rect,
    #[child]
    pub hex: Input,
    #[default(None)]
    model: Option<Model>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(SliderState::new(SliderValue::Array(vec![0.])))]
    hue_state: SliderState,
    #[default(SliderState::new(SliderValue::Array(vec![255.])))]
    alpha_state: SliderState,
    #[default(InputState::default())]
    hex_state: InputState,
    #[default(None)]
    theme: Option<Theme>,
    #[default(None)]
    styled: Option<Style>,
    #[default(None)]
    appearance: Option<Appearance>,
}
impl ColorPicker {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())?;
        Ok(())
    }
    pub fn context(&self) -> ColorPickerContext {
        self.model.as_ref().unwrap().context()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ColorPickerState,
        props: ColorPickerProps<'_>,
        events: ColorPickerEvents,
    ) -> gfx_ui::errors::Result<()> {
        if !self.model.as_ref().unwrap().configure(ctx, state, events)? {
            return Ok(());
        }
        self.bindings.clear();
        self.theme = Some(theme.clone());
        self.styled = None;
        self.appearance = None;
        self.root
            .width(px(256.))
            .flex_direction(flex_column())
            .gap(px(12.))
            .color(Color::TRANSPARENT)
            .semantic_role(SemanticRole::Group)
            .accessible_name(props.accessible_name);
        // Color axes are geometric, not logical inline direction. Their visual gradients
        // and keyboard/pointer values must agree even under a host RTL provider.
        self.axes.configure(ctx, None)?;
        self.axes
            .root
            .width(pct(100.))
            .flex_direction(flex_column())
            .gap(px(12.))
            .color(Color::TRANSPARENT);
        self.area.configure(ctx, theme, &self.context())?;
        self.hue_state.scale.set(SliderScale {
            max: 360.,
            large_step: 30.,
            ..Default::default()
        });
        self.alpha_state.scale.set(SliderScale {
            max: 255.,
            large_step: 16.,
            ..Default::default()
        });
        self.alpha_surface
            .position(relative())
            .width(pct(100.))
            .height(px(12.))
            .color(Color::TRANSPARENT);
        self.alpha_clip
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(pct(100.))
            .border_radius(BorderRadius::all(999.))
            .clip_children(true)
            .exclude_from_semantics();
        self.alpha_clip.set_pointer_events(PointerEvents::None);
        decorative(&mut self.alpha_checker);
        self.footer
            .width(pct(100.))
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.))
            .color(Color::TRANSPARENT);
        self.swatch_clip
            .position(relative())
            .width(px(32.))
            .height(px(32.))
            .flex_shrink(0.)
            .border_radius(BorderRadius::all(6.))
            .border_widths(BorderWidths::all(1.))
            .clip_children(true)
            .exclude_from_semantics();
        self.swatch_clip.set_pointer_events(PointerEvents::None);
        decorative(&mut self.swatch_checker);
        self.swatch
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(pct(100.))
            .exclude_from_semantics();
        self.swatch.set_pointer_events(PointerEvents::None);
        let current = self.context();
        self.hex.configure(
            ctx,
            theme,
            &self.hex_state,
            InputProps {
                accessible_name: "RGBA HEX",
                placeholder: "#RRGGBB or #RRGGBBAA",
            },
            InputEvents::new(move |change| {
                let accepted = current.set_hex(change.value)?;
                if !accepted && current.snapshot()?.hex != change.value {
                    change.cancel();
                }
                Ok(())
            }),
        )?;
        self.hex.flex_grow(1.).min_width(px(0.));
        self.hex_state.value.set(self.context().snapshot()?.hex);
        let redraw = self.root.get_base().get_redraw_signal();
        let current = self.context();
        let hue = self.hue.context();
        let alpha = self.alpha.context();
        let reset = Cell::new(self.model.as_ref().unwrap().reset_version());
        let hue_source = self.hue_state.clone();
        let alpha_source = self.alpha_state.clone();
        let hex_source = self.hex_state.value.clone();
        self.bindings
            .watch(self.model.as_ref().unwrap().revision(), move |_| {
                if let Ok(model) = current.model() {
                    let version = model.reset_version();
                    if reset.replace(version) != version {
                        // A source may publish inside an atomic native drag, before any
                        // next-frame prepare. Retire capture synchronously so later moves
                        // from that old gesture cannot overwrite the replacement preview.
                        // Unconfigured/retired channels have no outstanding capture.
                        let _ = hue.cancel_interaction();
                        let _ = alpha.cancel_interaction();
                        if let Ok(snapshot) = model.snapshot() {
                            // A following native key can arrive in this same transaction.
                            // Reset backing editor sources now, not only their next-frame paint.
                            hue_source.set_value(SliderValue::Array(vec![snapshot.hue]));
                            alpha_source
                                .set_value(SliderValue::Array(vec![f64::from(snapshot.alpha)]));
                            hex_source.set(snapshot.hex);
                        }
                    }
                }
                redraw.set(true)
            });
        let redraw = self.root.get_base().get_redraw_signal();
        self.bindings
            .watch(&theme.tokens, move |_| redraw.set(true));
        let redraw = self.root.get_base().get_redraw_signal();
        self.bindings.watch(&theme.style, move |_| redraw.set(true));
        self.refresh(ctx)
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if self.theme.is_some() {
            self.refresh(ctx)?;
        }
        Ok(())
    }
    fn configure_channels(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        for (slider, state, name, alpha) in [
            (&mut self.hue, &self.hue_state, "Hue (degrees)", false),
            (&mut self.alpha, &self.alpha_state, "Alpha (0–255)", true),
        ] {
            let current = self.model.as_ref().unwrap().context();
            // The official Slider forwards Root labelled_by to its numeric inputs.
            // Name the channel group and use that group as the range's real label.
            let channel_label = slider.id();
            slider.configure(
                ctx,
                theme,
                state,
                SliderProps {
                    accessible_name: name,
                    labelled_by: Some([channel_label].into()),
                    ..Default::default()
                },
                SliderEvents {
                    on_value_change: Some(Rc::new(move |change| {
                        // A one-element source template keeps one physical thumb. Base Slider
                        // pointer proposals are scalar while keyboard proposals retain the array.
                        let value = match &change.value {
                            SliderValue::Scalar(value) => *value,
                            SliderValue::Array(values) if values.len() == 1 => values[0],
                            _ => anyhow::bail!("A color channel requires one value"),
                        };
                        let accepted = if alpha {
                            current.set_alpha(value.round().clamp(0., 255.) as u8)?
                        } else {
                            current.set_hue(value)?
                        };
                        Ok(if accepted {
                            ChangeDecision::Accept
                        } else {
                            ChangeDecision::Cancel
                        })
                    })),
                    ..Default::default()
                },
            )?;
            slider.height(px(12.));
            slider.control_mut().height(px(12.));
            slider.track_mut().height(px(12.));
            slider.indicator_mut().color(Color::TRANSPARENT);
        }
        self.hue.track_mut().color(paint::hue());
        Ok(())
    }
    fn refresh(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let model = self.model.as_ref().unwrap().clone();
        let snapshot = model.snapshot()?;
        let theme = self.theme.as_ref().unwrap().clone();
        let tokens = theme.tokens.get_val();
        let style = theme.style.get_val();
        if self.styled != Some(style) {
            self.configure_channels(ctx, &theme)?;
            self.styled = Some(style);
            // configure replaces the track's theme binding; publish the alpha brush again.
            self.appearance = None;
        }
        self.hue_state
            .set_value(SliderValue::Array(vec![snapshot.hue]));
        self.alpha_state
            .set_value(SliderValue::Array(vec![f64::from(snapshot.alpha)]));
        self.hue_state.disabled.set_if_changed(snapshot.disabled);
        self.alpha_state.disabled.set_if_changed(snapshot.disabled);
        self.hex_state.disabled.set_if_changed(snapshot.disabled);
        self.hex_state.read_only.set_if_changed(!snapshot.active);
        self.hex_state.invalid.set_if_changed(!snapshot.valid);
        // Source resets already synchronously clear IME/history through the owned subscription.
        // Ordinary preview changes mirror HEX without publishing an extra native reset.
        self.hex_state.value.set_if_changed(snapshot.hex.clone());
        self.refresh_paint(&snapshot, tokens);
        Ok(())
    }
    fn refresh_paint(&mut self, snapshot: &ColorPickerSnapshot, tokens: Tokens) {
        let next = Appearance {
            preview: snapshot.preview,
            tokens,
            enabled: snapshot.active && !snapshot.disabled,
            disabled: snapshot.disabled,
            border: if snapshot.valid {
                tokens.input
            } else {
                tokens.destructive
            },
        };
        let old = self.appearance.as_ref();
        if old.is_none_or(|v| v.enabled != next.enabled) {
            self.root.interaction_handle().set_enabled(next.enabled);
            self.root.semantic_disabled(!next.enabled);
        }
        if old.is_none_or(|v| v.preview != next.preview) {
            self.swatch.color(next.preview);
        }
        if old.is_none_or(|v| {
            (v.preview.r, v.preview.g, v.preview.b)
                != (next.preview.r, next.preview.g, next.preview.b)
        }) {
            self.alpha.track_mut().color(paint::alpha(next.preview));
        }
        if old.is_none_or(|v| v.tokens.mode != tokens.mode) {
            let scene = paint::checker(tokens);
            self.alpha_checker.scene(scene.clone());
            self.swatch_checker.scene(scene);
        }
        if old.is_none_or(|v| v.border != next.border) {
            self.swatch_clip.border_color(next.border);
        }
        if old.is_none_or(|v| v.disabled != next.disabled) {
            self.swatch_clip
                .opacity(if next.disabled { 0.5 } else { 1. });
        }
        self.appearance = Some(next);
    }
}
fn decorative(view: &mut CanvasView) {
    view.position(absolute())
        .inset_left(px(0.))
        .inset_top(px(0.))
        .width(pct(100.))
        .height(pct(100.))
        .exclude_from_semantics();
    view.set_pointer_events(PointerEvents::None);
}
#[cfg(test)]
mod tests;
