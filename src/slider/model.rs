//! Window-local owner and proposal transactions; callbacks never run under model borrows.
mod gesture;
#[cfg(test)]
mod tests;
use super::{
    SliderChange, SliderChangeReason, SliderEvents, SliderKey, SliderSnapshot, SliderState,
    SliderValue,
};
use crate::{
    bindings::Bindings,
    checkable::ChangeDecision,
    direction::Direction,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    layout::LayoutTreeScope,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
#[derive(Clone, Copy, Debug)]
pub(super) struct ThumbReading {
    pub value: f64,
    pub scale: super::SliderScale,
    pub disabled: bool,
    pub orientation: super::SliderOrientation,
}
impl PartialEq for ThumbReading {
    fn eq(&self, other: &Self) -> bool {
        super::state::same_number(self.value, other.value)
            && self.scale.same_property(other.scale)
            && self.disabled == other.disabled
            && self.orientation == other.orientation
    }
}
#[derive(Clone)]
struct Configuration {
    state: SliderState,
    events: SliderEvents,
}
struct Inner {
    alive: Cell<bool>,
    owner: ElementId,
    scope: LayoutTreeScope,
    generation: Cell<u64>,
    epoch: Cell<u64>,
    dirty: Cell<bool>,
    configuration: RefCell<Option<Configuration>>,
    view: State<Option<SliderSnapshot>>,
    value_text: RefCell<super::value_text::Reading>,
    format: RefCell<Option<super::NumberFormatOptions>>,
    gesture: RefCell<Option<gesture::Gesture>>,
    dragging: Cell<bool>,
    captured: StateCell<bool>,
    control_direction: StateCell<Direction>,
    fieldset: crate::fieldset::Reading,
    inline_direction: LayoutDirectionReading,
    bindings: Bindings,
    redraw: Rc<Cell<bool>>,
}
#[derive(Clone)]
pub(super) struct Model(Rc<Inner>);
#[derive(Clone)]
pub struct SliderContext(Weak<Inner>);
struct Lease(Model);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
impl SliderContext {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Slider has retired"))
    }
    pub fn snapshot(&self) -> anyhow::Result<SliderSnapshot> {
        self.model()?.snapshot()
    }
    /// Ends an outstanding pointer gesture without firing a commit or changing its value.
    /// Composite session resets use this instead of reconfiguring styled native parts.
    pub fn cancel_interaction(&self) -> anyhow::Result<()> {
        let model = self.model()?;
        model.configuration()?;
        model.release(true)
    }
    pub fn state(&self) -> anyhow::Result<SliderState> {
        Ok(self.model()?.configuration()?.state)
    }
}
impl Model {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        control_direction: StateCell<Direction>,
    ) -> gfx_ui::errors::Result<Self> {
        let fieldset = crate::fieldset::Reading::new(ctx, root)?;
        let inline_direction = use_layout_direction(ctx, root)?;
        let model = Self(Rc::new(Inner {
            alive: Cell::new(true),
            owner: root.id(),
            scope: ctx.tree.scope().clone(),
            generation: Cell::new(0),
            epoch: Cell::new(0),
            dirty: Cell::new(true),
            configuration: RefCell::default(),
            view: State::new(None),
            value_text: RefCell::default(),
            format: RefCell::default(),
            gesture: RefCell::default(),
            dragging: Cell::new(false),
            captured: StateCell::new(false),
            control_direction,
            fieldset,
            inline_direction,
            bindings: Bindings::default(),
            redraw: root.get_base().get_redraw_signal(),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn control_direction(&self) -> Direction {
        self.0.control_direction.get_val()
    }
    pub fn captured(&self) -> StateCell<bool> {
        self.0.captured.clone()
    }
    pub fn context(&self) -> SliderContext {
        SliderContext(Rc::downgrade(&self.0))
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.scope == *ctx.tree.scope(),
            "Slider belongs to another window"
        );
        anyhow::ensure!(
            self.0.alive.get() && ctx.tree.has_node(self.0.owner),
            "Slider has retired"
        );
        // A dynamic candidate may only configure its own subtree. Checking window/liveness
        // alone let a rejected factory replace a committed Slider's state and callbacks.
        ctx.validate_owner(self.0.owner)?;
        Ok(())
    }
    fn configuration(&self) -> anyhow::Result<Configuration> {
        self.0
            .configuration
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Slider is not configured"))
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &SliderState,
        events: SliderEvents,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        let scale = state.scale.get_val();
        let raw = state.value().unwrap_or(SliderValue::Scalar(scale.min));
        let values = raw.values(scale)?;
        let mut value_text = super::value_text::Reading::default();
        value_text.prepare(
            &state.locale.get_ref(),
            state.format.get_ref().as_ref(),
            &values,
            state.thumb_count(&raw),
        )?;
        self.0.bindings.clear();
        self.stop();
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.value_text.borrow_mut().replace(value_text);
        self.0.format.replace(state.format.get_ref().clone());
        self.0.configuration.replace(Some(Configuration {
            state: state.clone(),
            events,
        }));
        self.0
            .fieldset
            .bind_control_disabled(&self.0.bindings, &state.disabled);
        if state.value().is_none() {
            state.set_value(raw);
        }
        let weak = self.context();
        state.watch(
            &self.0.bindings,
            Rc::new(move || {
                if let Ok(model) = weak.model() {
                    model.invalidate();
                    if model
                        .configuration()
                        .is_ok_and(|c| c.state.disabled.get_val())
                    {
                        model.stop();
                    }
                }
            }),
        );
        // Native input inheritance changes focus/form participation, not the enabled div's gesture.
        let weak = self.context();
        self.0.bindings.watch(&self.0.fieldset.source(), move |_| {
            if let Ok(model) = weak.model() {
                model.invalidate();
            }
        });
        let weak = self.context();
        self.0
            .bindings
            .watch(&self.0.inline_direction.source(), move |_| {
                if let Ok(model) = weak.model()
                    && model
                        .configuration()
                        .is_ok_and(|config| config.state.css_direction.get_val().is_none())
                {
                    model.invalidate();
                }
            });
        self.invalidate();
        self.prepare()
    }
    pub fn prepare_ancestry(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.0.fieldset.prepare(ctx)?;
        self.0.inline_direction.prepare(ctx)
    }
    fn invalidate(&self) {
        self.0.dirty.set(true);
        self.0.redraw.set(true);
    }
    pub fn prepare(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "Slider has retired");
        if !self.0.dirty.get() {
            return Ok(());
        }
        let state = self.configuration()?.state;
        let scale = state.scale.get_val();
        let value = state.value().unwrap_or(SliderValue::Scalar(scale.min));
        let values = value.values(scale)?;
        let thumb_count = state.thumb_count(&value);
        // Base's useValueAsRef effect commits after a successful thumb reading. Read it
        // once per transaction; neither per-thumb retries nor failed frames advance it.
        {
            let mut format = self.0.format.borrow_mut();
            self.0.value_text.borrow_mut().prepare(
                &state.locale.get_ref(),
                format.as_ref(),
                &values,
                thumb_count,
            )?;
            let requested = state.format.get_ref();
            if *format != *requested {
                *format = requested.clone();
            }
        }
        let snapshot = SliderSnapshot {
            thumb_count,
            value,
            values,
            scale,
            disabled: state.disabled.get_val(),
            input_disabled: state.disabled.get_val() || self.0.fieldset.is_disabled(),
            orientation: state.orientation.get_val(),
            thumb_alignment: state.thumb_alignment.get_val(),
            css_direction: state.css_direction.get_val().unwrap_or_else(|| {
                match self
                    .0
                    .inline_direction
                    .source()
                    .get_val()
                    .unwrap_or_default()
                {
                    LayoutDirection::Ltr => Direction::Ltr,
                    LayoutDirection::Rtl => Direction::Rtl,
                }
            }),
            dragging: self.0.dragging.get(),
        };
        self.0.dirty.set(false);
        // Native view caches must not turn a committed +0/-0 property change into a no-op.
        let changed = self
            .0
            .view
            .get_ref()
            .as_ref()
            .is_none_or(|old| !old.same_view(&snapshot));
        if changed {
            self.0.view.set(Some(snapshot));
        }
        Ok(())
    }
    pub fn snapshot(&self) -> anyhow::Result<SliderSnapshot> {
        self.prepare()?;
        self.0
            .view
            .get_ref()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Slider is not configured"))
    }
    fn propose(&self, change: &SliderChange) -> anyhow::Result<bool> {
        let config = self.configuration()?;
        if !self.0.alive.get()
            || config.state.disabled.get_val()
            || config.state.value().as_ref() == Some(&change.value)
        {
            return Ok(false);
        }
        let generation = self.0.generation.get();
        let decision = config
            .events
            .on_value_change
            .as_ref()
            .map_or(Ok(ChangeDecision::Accept), |f| f(change))?;
        // Unlike generic checkable controls, source Slider does not re-check disabled after
        // the callback. Disabling cancels capture, but an accepted uncontrolled value still applies.
        if decision == ChangeDecision::Cancel
            || !self.0.alive.get()
            || self.0.generation.get() != generation
        {
            return Ok(false);
        }
        if !config.state.is_controlled() {
            config.state.set_value(change.value.clone());
        }
        self.invalidate();
        self.prepare()?;
        Ok(true)
    }
    fn commit(&self, change: &SliderChange) -> anyhow::Result<()> {
        if let Some(f) = self.configuration()?.events.on_value_committed {
            f(change)?;
        }
        Ok(())
    }
    pub fn key(
        &self,
        ordinal: usize,
        key: SliderKey,
        shift: bool,
        direction: Direction,
    ) -> anyhow::Result<bool> {
        let s = self.snapshot()?;
        if s.disabled || ordinal >= s.thumb_count || s.values.is_empty() {
            return Ok(false);
        }
        let index = s.thumb_index(ordinal);
        let Some(value) = s.scale.keyboard(&s.value, index, key, direction, shift)? else {
            return Ok(false);
        };
        let change = SliderChange {
            value,
            reason: SliderChangeReason::Keyboard,
            active_thumb_index: index,
        };
        let applied = self.propose(&change)?;
        if applied {
            self.commit(&change)?;
        }
        Ok(applied)
    }
    pub fn value_text_revision(&self) -> u64 {
        self.0.value_text.borrow().revision()
    }
    pub fn value_text(&self, ordinal: usize) -> Option<String> {
        self.0.value_text.borrow().text(ordinal)
    }
    pub fn thumb_reading(&self, ordinal: usize) -> anyhow::Result<Option<ThumbReading>> {
        self.prepare()?;
        let view = self.0.view.get_ref();
        let Some(s) = view.as_ref() else {
            return Ok(None);
        };
        let index = s.thumb_index(ordinal);
        Ok(s.values.get(index).map(|value| ThumbReading {
            value: *value,
            scale: s.scale,
            disabled: s.input_disabled,
            orientation: s.orientation,
        }))
    }
    pub fn input(&self, ordinal: usize, value: f64) -> anyhow::Result<bool> {
        let s = self.snapshot()?;
        if s.disabled || ordinal >= s.thumb_count || s.values.is_empty() {
            return Ok(false);
        }
        let range = matches!(s.value, SliderValue::Array(_));
        let index = s.thumb_index(ordinal);
        let value = s.scale.input_value(value, index, range, &s.values)?;
        if !s.scale.valid_distance(&value) {
            return Ok(false);
        }
        let change = SliderChange {
            value,
            reason: SliderChangeReason::InputChange,
            active_thumb_index: index,
        };
        let applied = self.propose(&change)?;
        if applied {
            self.commit(&change)?;
        }
        Ok(applied)
    }
    pub fn retire(&self) {
        if !self.0.alive.replace(false) {
            return;
        }
        self.stop();
        self.0.bindings.clear();
        self.0.configuration.borrow_mut().take();
        self.0.format.borrow_mut().take();
        self.0.value_text.borrow_mut().replace(Default::default());
    }
}
