//! Authored properties and cancelable proposals are independent of the native view.
use super::{SliderCollisionBehavior, SliderScale, SliderValue};
use crate::{bindings::Bindings, checkable::ChangeDecision, direction::Direction};
use gfx_ui::var::{State, StateCell};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderOrientation {
    #[default]
    Horizontal,
    Vertical,
}
/// Position of each thumb relative to the control's endpoints.
/// The wrapper defaults to Edge; EdgeClientOnly shares its hydrated native behavior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderThumbAlignment {
    Center,
    #[default]
    Edge,
    EdgeClientOnly,
}
impl SliderThumbAlignment {
    pub(super) fn inset(self) -> bool {
        self != Self::Center
    }
}
#[derive(Clone)]
enum Source {
    Uncontrolled(State<Option<SliderValue>>),
    Controlled(State<SliderValue>),
}
#[derive(Clone)]
pub struct SliderState {
    source: Source,
    pub(super) default_value: Option<SliderValue>,
    pub scale: StateCell<SliderScale>,
    pub disabled: StateCell<bool>,
    pub orientation: StateCell<SliderOrientation>,
    pub thumb_alignment: StateCell<SliderThumbAlignment>,
    pub collision: StateCell<SliderCollisionBehavior>,
    /// Inline direction declared on the Slider. None inherits the closest layout declaration.
    /// Pointer and keyboard directions come from the independent DirectionProvider context.
    pub css_direction: StateCell<Option<Direction>>,
    /// Language preferences for readable numeric values; raw values and form entries stay numeric.
    pub locale: State<super::NumberLocale>,
    /// Optional native ECMA-402 options; None differs from an explicit empty decimal format.
    pub format: State<Option<super::NumberFormatOptions>>,
}
impl Default for SliderState {
    fn default() -> Self {
        Self {
            source: Source::Uncontrolled(State::new(None)),
            default_value: None,
            scale: StateCell::new(SliderScale::default()),
            disabled: StateCell::default(),
            orientation: StateCell::default(),
            thumb_alignment: StateCell::default(),
            collision: StateCell::default(),
            css_direction: StateCell::default(),
            locale: State::default(),
            format: State::default(),
        }
    }
}
impl SliderState {
    pub fn new(default_value: SliderValue) -> Self {
        Self {
            source: Source::Uncontrolled(State::new(Some(default_value.clone()))),
            default_value: Some(default_value),
            ..Self::default()
        }
    }
    pub fn controlled(value: State<SliderValue>) -> Self {
        Self {
            source: Source::Controlled(value),
            ..Self::default()
        }
    }
    pub fn value(&self) -> Option<SliderValue> {
        match &self.source {
            Source::Uncontrolled(s) => s.get_ref().clone(),
            Source::Controlled(s) => Some(s.get_ref().clone()),
        }
    }
    /// Explicit host publication. Interactions publish only for an uncontrolled source.
    pub fn set_value(&self, value: SliderValue) {
        // Properties/effect dependencies use number identity, while user proposals use
        // numeric equality. Filtering both through PartialEq discarded signed-zero updates.
        let changed = match &self.source {
            Source::Uncontrolled(s) => s
                .get_ref()
                .as_ref()
                .is_none_or(|old| !old.same_property(&value)),
            Source::Controlled(s) => !s.get_ref().same_property(&value),
        };
        if changed {
            match &self.source {
                Source::Uncontrolled(s) => s.set(Some(value)),
                Source::Controlled(s) => s.set(value),
            }
        }
    }
    pub(super) fn is_controlled(&self) -> bool {
        matches!(self.source, Source::Controlled(_))
    }
    pub(super) fn thumb_count(&self, raw: &SliderValue) -> usize {
        let template = if self.is_controlled() {
            Some(raw)
        } else {
            self.default_value.as_ref()
        };
        match template {
            Some(SliderValue::Array(v)) => v.len(),
            _ => 2,
        }
    }
    pub(super) fn watch(&self, bindings: &Bindings, changed: Rc<dyn Fn()>) {
        match &self.source {
            Source::Uncontrolled(s) => {
                let callback = changed.clone();
                let watch = s.watch(move || callback());
                bindings.on_retire(move || drop(watch));
            }
            Source::Controlled(s) => {
                let callback = changed.clone();
                let watch = s.watch(move || callback());
                bindings.on_retire(move || drop(watch));
            }
        }
        let format_changed = changed.clone();
        let format_watch = self.format.watch(move || format_changed());
        bindings.on_retire(move || drop(format_watch));
        let locale_changed = changed.clone();
        let locale_watch = self.locale.watch(move || locale_changed());
        bindings.on_retire(move || drop(locale_watch));
        macro_rules! watch {
            ($source:expr) => {{
                let callback = changed.clone();
                bindings.watch($source, move |_| callback());
            }};
        }
        watch!(&self.scale);
        watch!(&self.disabled);
        watch!(&self.orientation);
        watch!(&self.thumb_alignment);
        watch!(&self.collision);
        watch!(&self.css_direction);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliderChangeReason {
    Keyboard,
    InputChange,
    TrackPress,
    Drag,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SliderChange {
    pub value: SliderValue,
    pub reason: SliderChangeReason,
    pub active_thumb_index: usize,
}
pub type SliderChangeHandler = Rc<dyn Fn(&SliderChange) -> anyhow::Result<ChangeDecision>>;
pub type SliderCommitHandler = Rc<dyn Fn(&SliderChange) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct SliderEvents {
    pub on_value_change: Option<SliderChangeHandler>,
    pub on_value_committed: Option<SliderCommitHandler>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SliderSnapshot {
    pub value: SliderValue,
    pub values: Vec<f64>,
    pub thumb_count: usize,
    pub scale: SliderScale,
    pub disabled: bool,
    /// Effective native range disablement; fieldset inheritance does not disable the div Control.
    pub input_disabled: bool,
    pub orientation: SliderOrientation,
    pub thumb_alignment: SliderThumbAlignment,
    pub css_direction: Direction,
    pub dragging: bool,
}

// React dependency identity differs from arithmetic/proposal equality for signed zeros.
// Keep this at the property boundary rather than changing SliderValue's numeric PartialEq.
pub(super) fn same_number(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
fn same_numbers(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(&a, &b)| same_number(a, b))
}
impl SliderValue {
    pub(super) fn same_property(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Scalar(a), Self::Scalar(b)) => same_number(*a, *b),
            (Self::Array(a), Self::Array(b)) => same_numbers(a, b),
            _ => false,
        }
    }
}
impl SliderScale {
    pub(super) fn same_property(self, other: Self) -> bool {
        [
            (self.min, other.min),
            (self.max, other.max),
            (self.step, other.step),
            (self.large_step, other.large_step),
            (
                self.min_steps_between_values,
                other.min_steps_between_values,
            ),
        ]
        .into_iter()
        .all(|(a, b)| same_number(a, b))
    }
}
impl SliderSnapshot {
    /// Base Thumb indexes live values; Root's raw array shape independently controls proposals.
    pub(super) fn thumb_index(&self, ordinal: usize) -> usize {
        if self.values.len() > 1 { ordinal } else { 0 }
    }
    pub(super) fn same_view(&self, other: &Self) -> bool {
        self.value.same_property(&other.value)
            && same_numbers(&self.values, &other.values)
            && self.scale.same_property(other.scale)
            && self.thumb_count == other.thumb_count
            && self.disabled == other.disabled
            && self.input_disabled == other.input_disabled
            && self.orientation == other.orientation
            && self.thumb_alignment == other.thumb_alignment
            && self.css_direction == other.css_direction
            && self.dragging == other.dragging
    }
}
