//! Retained native Root/Control/Track/Indicator/Thumb parts; layout never rebuilds value state.
mod layers;
mod layout;
mod pointer;
mod thumb;
use super::{
    SliderContext, SliderEvents, SliderOrientation, SliderSnapshot, SliderState, model::Model,
};
use crate::{
    bindings::Bindings,
    direction::{Direction, DirectionReading, DirectionTarget, use_direction},
    label::LabelLink,
    native_alias::native_alias,
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildId, DynChildren, Rect},
    layout::StyleExt,
    macros::{WidgetTrace, component},
    prelude::*,
    props::BorderRadius,
    scene::scene_ctx::SceneCtx,
    semantics::{SemanticRole, SemanticTargets},
    var::StateCell,
};
use std::{cell::RefCell, rc::Rc};
#[derive(Clone, Default)]
pub struct SliderProps<'a> {
    /// Root aria-label names the group, not its nested range inputs.
    pub accessible_name: &'a str,
    /// Root aria-labelledby is shared by the group and every physical input.
    pub labelled_by: Option<SemanticTargets>,
    /// Root aria-describedby remains on the group only.
    pub described_by: Option<SemanticTargets>,
}
#[component(hierarchy:root {control {track {indicator} thumbs}})]
struct Surface {
    #[child]
    root: Rect,
    #[child]
    #[opacity]
    control: Rect,
    #[child]
    track: Rect,
    #[child]
    #[opacity]
    indicator: Rect,
    #[child]
    thumbs: DynChildren,
}
#[derive(WidgetTrace)]
pub struct Slider {
    #[widget_trace]
    inner: Box<Surface>,
    model: Model,
    direction: DirectionReading,
    bindings: Bindings,
    pointer: Rc<pointer::Pointer>,
    parts: Rc<RefCell<Vec<Rc<thumb::Part>>>>,
    children: Vec<DynChildId>,
    layers: layers::Layers,
    theme: Option<Theme>,
    labelled_by: Option<SemanticTargets>,
    configured: Option<SliderSnapshot>,
    control_committed: bool,
    styled: Option<Style>,
    indicator_position: (Option<f64>, Option<f64>),
    indicator_visible: StateCell<bool>,
    indicator_start: StateCell<f32>,
    indicator_length: StateCell<f32>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Slider>> {
    let mut inner = Surface::build(ctx)?;
    let layers = layers::Layers::default();
    inner.thumbs.foreground_children(&layers.order);
    let bindings = Bindings::default();
    bindings.attach(ctx, inner.id())?;
    let direction = use_direction(ctx, inner.control.as_ref())?;
    let model = Model::new(ctx, inner.root.as_ref(), direction.source())?;
    LabelLink::use_native_reference(ctx, inner.root.as_mut(), false, false)?;
    let parts = Rc::new(RefCell::new(Vec::new()));
    let pointer = pointer::Pointer::new(parts.clone(), inner.root.get_base().get_redraw_signal());
    Ok(Box::new(Slider {
        inner,
        model,
        direction,
        bindings,
        pointer,
        parts,
        children: Vec::new(),
        layers,
        theme: None,
        labelled_by: None,
        configured: None,
        control_committed: false,
        styled: None,
        indicator_position: (None, None),
        indicator_visible: StateCell::new(false),
        indicator_start: StateCell::new(0.),
        indicator_length: StateCell::new(0.),
    }))
}
impl Slider {
    pub fn context(&self) -> SliderContext {
        self.model.context()
    }
    pub fn control_mut(&mut self) -> &mut Rect {
        self.inner.control.as_mut()
    }
    /// Returns the retained direction root of a mounted physical thumb.
    /// Call after the Slider's initial layout or the value-shape change has committed.
    pub fn thumb_direction_target(&self, ordinal: usize) -> Option<DirectionTarget> {
        self.parts
            .borrow()
            .get(ordinal)?
            .direction
            .get()
            .map(|scope| scope.target.clone())
    }
    pub fn track_mut(&mut self) -> &mut Rect {
        self.inner.track.as_mut()
    }
    pub fn indicator_mut(&mut self) -> &mut Rect {
        self.inner.indicator.as_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &SliderState,
        props: SliderProps<'_>,
        events: SliderEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.model.configure(ctx, state, events)?;
        self.bindings.clear();
        self.inner.control.drop_events(ctx)?;
        self.pointer
            .install(ctx, self.inner.control.as_mut(), self.model.context())?;
        let pointer = Rc::downgrade(&self.pointer);
        self.bindings.watch(&self.model.captured(), move |active| {
            if let Some(pointer) = pointer.upgrade() {
                pointer.observe(active);
            }
        });
        let redraw = self.inner.root.get_base().get_redraw_signal();
        self.bindings.watch(&theme.style, move |_| redraw.set(true));
        // Existing thumbs retain this component-owned theme. Replace host subscriptions,
        // not the theme identity, so reconfiguration updates their paint without remounting.
        let skin = self.theme.get_or_insert_with(Theme::default).clone();
        let output = skin.tokens.clone();
        self.bindings
            .watch(&theme.tokens, move |v| output.set_if_changed(v));
        let output = skin.style.clone();
        self.bindings
            .watch(&theme.style, move |v| output.set_if_changed(v));
        let output = skin.motion.clone();
        self.bindings
            .watch(&theme.motion, move |v| output.set_if_changed(v));
        let theme = &skin;
        // Base forwards Root aria-label/describedby only to its group; only labelledby
        // is context for the private thumbs. Copying one name to all inputs changes the API.
        self.inner.root.accessible_name(props.accessible_name);
        let semantics = self.inner.root.semantics_handle();
        match &props.labelled_by {
            Some(labels) => semantics.set_labelled_by(labels.clone()),
            None => semantics.clear_labelled_by(),
        }
        match props.described_by {
            Some(descriptions) => semantics.set_described_by(descriptions),
            None => semantics.clear_described_by(),
        }
        self.labelled_by = props.labelled_by;
        for part in self.parts.borrow().iter() {
            part.set_labelled_by(self.labelled_by.clone());
        }
        self.configured = None;
        // Base UI Root is a group distinct from its nested, focusable range inputs.
        // Leaving it generic loses the source's composite accessibility boundary.
        self.inner
            .root
            .semantic_role(SemanticRole::Group)
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .color(Color::TRANSPARENT);
        self.inner
            .control
            .color(Color::TRANSPARENT)
            .align_items(align_center())
            .position(relative());
        self.inner
            .thumbs
            .position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.))
            .width(pct(100.))
            .height(pct(100.));
        self.inner
            .track
            .position(relative())
            .border_radius(BorderRadius::all(9999.))
            .clip_children(true);
        let tokens = theme.tokens.clone();
        self.inner
            .track
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().muted)
            }));
        let tokens = theme.tokens.clone();
        self.inner.indicator.position(absolute()).color(
            self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().primary)
            }),
        );
        let visible = self.indicator_visible.clone();
        self.inner
            .indicator
            .opacity(&self.bindings.cell([visible.dependency()], move || {
                if visible.get_val() { 1. } else { 0. }
            }));
        self.refresh(ctx)
    }
    fn refresh(&mut self, _ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(theme) = self.theme.as_ref() else {
            return Ok(());
        };
        let s = self.model.snapshot()?;
        let style = theme.style.get_val();
        if self
            .configured
            .as_ref()
            .is_some_and(|old| old.same_view(&s))
            && self.styled == Some(style)
        {
            return Ok(());
        }
        let orientation_changed = self
            .configured
            .as_ref()
            .is_none_or(|old| old.orientation != s.orientation);
        let skin_changed = orientation_changed || self.styled != Some(style);
        let disabled_changed = self
            .configured
            .as_ref()
            .is_none_or(|old| old.disabled != s.disabled);
        self.styled = Some(style);
        let vertical = s.orientation == SliderOrientation::Vertical;
        let thickness = if style == Style::Nova { 4. } else { 6. };
        // Value publications change projection and semantics, not recipe ownership. Re-applying
        // dimensions here overwrote custom track styling and dirtied layout on every input step.
        if skin_changed {
            self.inner
                .control
                .width(pct(100.))
                .height(if vertical {
                    gfx_ui::lib::taffy::Dimension::percent(1.)
                } else {
                    gfx_ui::lib::taffy::Dimension::length(thickness)
                })
                .min_height(px(if vertical { 160. } else { 0. }))
                .flex_direction(if vertical { flex_column() } else { flex_row() });
            self.inner
                .track
                .width(if vertical {
                    gfx_ui::lib::taffy::Dimension::length(thickness)
                } else {
                    gfx_ui::lib::taffy::Dimension::percent(1.)
                })
                .height(if vertical {
                    gfx_ui::lib::taffy::Dimension::percent(1.)
                } else {
                    gfx_ui::lib::taffy::Dimension::length(thickness)
                });
        }
        if disabled_changed {
            self.inner
                .control
                .opacity(if s.disabled { 0.5 } else { 1. });
        }
        if self
            .configured
            .as_ref()
            .is_none_or(|old| old.orientation != s.orientation)
        {
            let start = self.indicator_start.clone();
            let length = self.indicator_length.clone();
            self.inner
                .indicator
                .inset_left(px(0.))
                .inset_top(px(0.))
                .width(pct(100.))
                .height(pct(100.));
            if vertical {
                self.inner.indicator.inset_top(
                    &self.bindings.cell([start.dependency()], move || {
                        gfx_ui::lib::taffy::LengthPercentageAuto::length(start.get_val())
                    }),
                );
                self.inner.indicator.height(
                    &self.bindings.cell([length.dependency()], move || {
                        gfx_ui::lib::taffy::Dimension::length(length.get_val())
                    }),
                );
            } else {
                self.inner.indicator.inset_left(
                    &self.bindings.cell([start.dependency()], move || {
                        gfx_ui::lib::taffy::LengthPercentageAuto::length(start.get_val())
                    }),
                );
                self.inner
                    .indicator
                    .width(&self.bindings.cell([length.dependency()], move || {
                        gfx_ui::lib::taffy::Dimension::length(length.get_val())
                    }));
            }
        }
        let handle = self.inner.thumbs.handle();
        // Stable physical ordinals survive value changes, sorting, swaps and controlled shape edits.
        while self.children.len() > s.thumb_count {
            handle
                .remove(self.children.pop().unwrap())
                .map_err(anyhow::Error::new)?;
            self.parts.borrow_mut().pop();
        }
        while self.children.len() < s.thumb_count {
            let ordinal = self.children.len();
            let part = Rc::new(thumb::Part::new(ordinal, self.control_committed));
            part.set_labelled_by(self.labelled_by.clone());
            self.parts.borrow_mut().push(part.clone());
            let model = self.model.context();
            let pointer = self.pointer.clone();
            let layers = self.layers.clone();
            let theme = theme.clone();
            let (id, _) = handle
                .push_with::<thumb::Thumb, _>(move |thumb, ctx| {
                    thumb.configure(ctx, &theme, model, pointer, part, layers)
                })
                .map_err(anyhow::Error::new)?;
            self.children.push(id);
        }
        self.layers
            .update(&self.children, s.values.len(), s.disabled);
        self.configured = Some(s);
        Ok(())
    }
}
fn before(v: &mut Slider, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
    v.direction.prepare(ctx)?;
    v.model.prepare_ancestry(ctx)?;
    if v.theme.is_some() {
        v.refresh(ctx)?;
    }
    v.inner.before_compute_layout(ctx, visible)
}

fn hit(
    v: &Slider,
    r: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    c: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(r, p, c)
}
native_alias!([] Slider => Surface, build:build, before:before, hit:hit, after:layout::after);
impl Drop for Slider {
    fn drop(&mut self) {
        self.model.retire();
    }
}

#[cfg(test)]
mod tests;

impl crate::form::FormControl for Slider {
    fn form_control(&self, ctx: &BuildContext) -> anyhow::Result<crate::form::Control> {
        self.model.validate(ctx)?;
        self.model.snapshot()?;
        let owner = self.context();
        let parts = Rc::downgrade(&self.parts);
        Ok(crate::form::Control::new(ctx, move |name| {
            let snapshot = owner.form_snapshot(name)?;
            let focus_target = snapshot
                .invalid_thumb
                .and_then(|ordinal| parts.upgrade()?.borrow().get(ordinal)?.id.get());
            Ok(crate::form::FieldSnapshot {
                entries: snapshot.entries,
                error: snapshot.error,
                focus_target,
            })
        }))
        // Range does not block implicit text submission. Its controlled nested input tracks
        // the current thumb value as defaultValue, so native reset must not restore initial state.
    }
}
