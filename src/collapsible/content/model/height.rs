//! Opt-in height transition for source recipes that animate a Collapsible Panel.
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
    var::StateCell,
};
use std::{cell::Cell, time::Duration};

pub(super) struct Height {
    bindings: Bindings,
    policy_binding: Bindings,
    policy: StateCell<MotionPolicy>,
    timing: Cell<(Duration, Ease)>,
    target: StateCell<(f32, MotionPolicy, Ease)>,
    pixels: StateCell<f32>,
    binding: BindingId,
    animating: Cell<bool>,
    dimension: StateCell<Dimension>,
    open: Cell<Option<bool>>,
    natural: Cell<Option<Measurement>>,
    instant_open: Cell<bool>,
    pub skip_next_open: Cell<bool>,
}
impl Height {
    pub fn new(
        ctx: &mut BuildContext,
        slot: &mut DynSlot,
        panel: &Panel,
    ) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, slot.id())?;
        let target = StateCell::new((0.0, MotionPolicy::Instant, motion::STANDARD));
        let (pixels, binding) = motion::bind_target_with_id(ctx, slot.id(), &bindings, &target);
        let dimension = StateCell::new(Dimension::length(0.0));
        slot.height(&dimension).clip_children(true);
        let weak = panel.context();
        bindings.watch(&pixels, move |_| {
            if let Ok(panel) = weak.panel() {
                panel.height_frame();
            }
        });
        Ok(Self {
            bindings,
            policy_binding: Bindings::default(),
            policy: StateCell::new(MotionPolicy::Instant),
            timing: Cell::new((Duration::ZERO, motion::STANDARD)),
            target,
            pixels,
            binding,
            animating: Cell::new(false),
            dimension,
            open: Cell::new(None),
            natural: Cell::new(None),
            instant_open: Cell::new(false),
            skip_next_open: Cell::new(false),
        })
    }

    pub fn configure(
        &self,
        panel: &Panel,
        policy: &StateCell<MotionPolicy>,
        duration: Duration,
        easing: Ease,
    ) {
        self.policy_binding.clear();
        self.timing.set((duration, easing));
        self.policy.set_if_changed(policy.get_val());
        let weak = panel.context();
        let state = self.policy.clone();
        self.policy_binding.watch(policy, move |policy| {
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
        self.skip_next_open.set(false);
        self.retarget(0.0, true);
        self.update_layout();
    }

    pub fn retire(&self) {
        self.policy_binding.clear();
        self.bindings.clear();
    }

    fn retarget(&self, height: f32, instant: bool) {
        let (duration, easing) = self.timing.get();
        let policy = if instant || self.instant() {
            MotionPolicy::Instant
        } else {
            MotionPolicy::Animated(duration)
        };
        if policy == MotionPolicy::Instant || self.target.get_val().0 != height {
            self.animating
                .set(policy != MotionPolicy::Instant && self.pixels.get_val() != height);
        }
        self.target.set_if_changed((height, policy, easing));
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
            if open {
                if let Some(measured) = self.natural.get() {
                    self.retarget(measured.target, self.instant_open.get());
                }
            } else {
                // The actual displayed height is the reversal origin. Cancelling a still
                // zero-height entry can retire immediately, with no ghost exit or flash.
                self.retarget(0.0, instant || self.pixels.get_val() <= 0.0);
            }
        } else if instant {
            self.instant_open.set(open);
            self.retarget(self.target.get_val().0, true);
        }
        self.update_layout();
    }

    pub fn measured(&self, measured: Measurement) -> bool {
        if self.open.get() != Some(true) || self.natural.get() == Some(measured) {
            return false;
        }
        // Once fully open the panel returns to auto height. Content edits and reflow at idle
        // must not cause a new open transition. An interrupted transition uses the new target.
        let previous = self.natural.replace(Some(measured)).map(|size| size.target);
        if previous != Some(measured.target) {
            let settled = previous.is_some() && !self.animating.get();
            self.retarget(measured.target, settled || self.instant_open.get());
            self.update_layout();
        }
        true
    }

    pub fn exiting(&self) -> bool {
        self.open.get() == Some(false) && self.animating.get()
    }

    pub fn starting(&self) -> bool {
        self.open.get() == Some(true) && !self.instant_open.get() && self.natural.get().is_none()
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
            self.update_layout();
        }
    }

    pub fn update_layout(&self) {
        let pixels = self.pixels.get_val().max(0.0);
        let open = self.open.get() == Some(true);
        if !open && !self.animating.get() {
            self.natural.set(None);
        }
        let auto = open
            && (self.instant_open.get() || (self.natural.get().is_some() && !self.animating.get()));
        self.dimension.set_if_changed(if auto {
            Dimension::auto()
        } else {
            Dimension::length(pixels)
        });
    }
}
