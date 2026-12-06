//! The same Motion lifecycle runs each opted-in panel size property.
use super::{Panel, measurement::Measurement};
use crate::{bindings::Bindings, collapsible::CollapsibleContentDimensions, motion};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynSlot,
    layout::StyleExt,
    lib::taffy::Dimension,
    motion::{
        Ease, MotionPolicy,
        binding::{BindingId, BindingState},
    },
    var::{StateCell, VarCellArg},
};
use std::{cell::Cell, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Axis {
    Width,
    Height,
}

pub(crate) struct SizeRecipe<'a> {
    pub axis: Axis,
    pub expanded: VarCellArg<'a, Dimension>,
    pub duration: Duration,
    pub easing: Ease,
}

pub(super) struct SizeTransition {
    axis: Axis,
    bindings: Bindings,
    recipe_bindings: Bindings,
    policy: StateCell<MotionPolicy>,
    expanded: StateCell<Dimension>,
    timing: Cell<(Duration, Ease)>,
    target: StateCell<(f32, MotionPolicy, Ease)>,
    pixels: StateCell<f32>,
    binding: BindingId,
    animating: Cell<bool>,
    dimension: StateCell<Dimension>,
    open: Cell<Option<bool>>,
    natural: Cell<Option<Measurement>>,
    instant_open: Cell<bool>,
    measuring_open_width: Cell<bool>,
    pub skip_next_open: Cell<bool>,
}
impl SizeTransition {
    pub fn new(
        ctx: &mut BuildContext,
        slot: &mut DynSlot,
        panel: &Panel,
        axis: Axis,
    ) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, slot.id())?;
        let target = StateCell::new((0.0, MotionPolicy::Instant, motion::STANDARD));
        let (pixels, binding) = motion::bind_target_with_id(ctx, slot.id(), &bindings, &target);
        let dimension = StateCell::new(Dimension::length(0.0));
        match axis {
            Axis::Width => slot.width(&dimension),
            Axis::Height => slot.height(&dimension),
        }
        .clip_children(true);
        let weak = panel.context();
        bindings.watch(&pixels, move |_| {
            if let Ok(panel) = weak.panel() {
                panel.size_frame();
            }
        });
        Ok(Self {
            axis,
            bindings,
            recipe_bindings: Bindings::default(),
            policy: StateCell::new(MotionPolicy::Instant),
            expanded: StateCell::new(Dimension::auto()),
            timing: Cell::new((Duration::ZERO, motion::STANDARD)),
            target,
            pixels,
            binding,
            animating: Cell::new(false),
            dimension,
            open: Cell::new(None),
            natural: Cell::new(None),
            instant_open: Cell::new(false),
            measuring_open_width: Cell::new(false),
            skip_next_open: Cell::new(false),
        })
    }

    pub fn configure(
        &self,
        panel: &Panel,
        policy: &StateCell<MotionPolicy>,
        recipe: SizeRecipe<'_>,
    ) {
        self.recipe_bindings.clear();
        self.timing.set((recipe.duration, recipe.easing));
        self.policy.set_if_changed(policy.get_val());
        match recipe.expanded {
            VarCellArg::Value(value) => self.expanded.set_if_changed(value),
            VarCellArg::State(source) => {
                let destination = self.expanded.clone();
                destination.set_if_changed(source.get_val());
                let weak = panel.context();
                self.recipe_bindings.watch(source, move |value| {
                    if destination.get_val() != value {
                        destination.set(value);
                        if let Ok(panel) = weak.panel() {
                            panel.size_frame();
                        }
                    }
                });
            }
        }
        let weak = panel.context();
        let state = self.policy.clone();
        self.recipe_bindings.watch(policy, move |policy| {
            if state.get_val() != policy {
                state.set(policy);
                if let Ok(panel) = weak.panel() {
                    panel.invalidate();
                }
            }
        });
        panel.invalidate();
    }

    pub fn reset(&self) {
        self.open.set(None);
        self.natural.set(None);
        self.instant_open.set(false);
        self.measuring_open_width.set(false);
        self.skip_next_open.set(false);
        self.retarget(0.0, true);
    }

    pub fn retire(&self) {
        self.recipe_bindings.clear();
        self.bindings.clear();
    }

    fn retarget(&self, extent: f32, instant: bool) {
        let (duration, easing) = self.timing.get();
        let policy = if instant || self.instant() {
            MotionPolicy::Instant
        } else {
            MotionPolicy::Animated(duration)
        };
        if policy == MotionPolicy::Instant || self.target.get_val().0 != extent {
            self.animating
                .set(policy != MotionPolicy::Instant && self.pixels.get_val() != extent);
        }
        self.target.set_if_changed((extent, policy, easing));
    }

    fn instant(&self) -> bool {
        self.timing.get().0.is_zero() || self.policy.get_val().duration().is_none()
    }

    pub fn sync(&self, open: bool) {
        let previous = self.open.replace(Some(open));
        let instant = self.instant();
        if previous != Some(open) {
            let skip = open && self.skip_next_open.replace(false);
            self.instant_open
                .set(open && (previous.is_none() || skip || instant));
            self.measuring_open_width
                .set(open && self.axis == Axis::Width && !self.instant_open.get());
            if open {
                if !self.measuring_open_width.get()
                    && let Some(measured) = self.natural.get()
                {
                    self.retarget(measured.target(self.axis), self.instant_open.get());
                }
            } else {
                // The displayed sample is the reversal origin. A still-zero entry can
                // retire immediately because there is no visible size left to animate.
                self.retarget(0.0, instant || self.pixels.get_val() <= 0.0);
            }
        } else if instant {
            self.instant_open.set(open);
            self.measuring_open_width.set(false);
            self.retarget(self.target.get_val().0, true);
        }
    }

    pub fn measured(&self, measured: Measurement) -> bool {
        if self.open.get() != Some(true) {
            return false;
        }
        let probed = self.measuring_open_width.replace(false);
        if !probed && self.natural.get() == Some(measured) {
            return false;
        }
        // Idle reflow changes the next exit's origin immediately. Width entry always
        // measures under the expanded constraint, including when it reverses an exit.
        let previous = self
            .natural
            .replace(Some(measured))
            .map(|size| size.target(self.axis));
        let target = measured.target(self.axis);
        if probed || previous != Some(target) {
            let settled = !probed && previous.is_some() && !self.animating.get();
            self.retarget(target, settled || self.instant_open.get());
        }
        true
    }

    pub fn exiting(&self) -> bool {
        self.open.get() == Some(false) && self.animating.get()
    }

    pub fn owns_binding(&self, id: BindingId) -> bool {
        self.binding == id
    }

    pub fn animating(&self) -> bool {
        self.animating.get()
    }

    pub fn measuring_open_width(&self) -> bool {
        self.measuring_open_width.get()
    }

    pub fn is_open_width_constrained(&self, transition_active: bool) -> bool {
        transition_active && !self.instant_open.get() && !self.measuring_open_width()
    }

    pub fn uses_open_transition(&self) -> bool {
        self.open.get() == Some(true) && !self.instant_open.get()
    }

    pub fn dimensions(&self) -> Option<CollapsibleContentDimensions> {
        self.natural
            .get()
            .filter(|_| self.animating.get())
            .map(|size| size.dimensions)
    }

    pub fn settle_finished_track(&self, ctx: &BuildContext) {
        // An eased sample can reach or pass its target before the Motion playhead does.
        // Retain the body through the actual endpoint, including any rebound from zero.
        if self.animating.get()
            && self.pixels.get_val() == self.target.get_val().0
            && ctx.motion_manager.get(self.binding).is_some_and(|track| {
                track.state() == BindingState::Pending || track.progress() >= 1.0
            })
        {
            self.animating.set(false);
        }
    }

    pub fn update_layout(&self, transition_active: bool, measuring_open_width: bool) {
        let pixels = self.pixels.get_val().max(0.0);
        let open = self.open.get() == Some(true);
        if !open && !self.animating.get() {
            self.natural.set(None);
        }
        let expanded = open
            && (measuring_open_width
                || self.instant_open.get()
                || (self.natural.get().is_some() && !transition_active));
        self.dimension.set_if_changed(if expanded {
            self.expanded.get_val()
        } else {
            Dimension::length(pixels)
        });
    }
}
