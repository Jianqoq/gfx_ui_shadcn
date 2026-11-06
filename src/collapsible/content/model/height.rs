//! Opt-in height transition for source recipes that animate a Collapsible Panel.
use super::Panel;
use crate::{bindings::Bindings, motion};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynSlot,
    layout::StyleExt,
    lib::taffy::Dimension,
    motion::{Ease, MotionPolicy},
    var::StateCell,
};
use std::{cell::Cell, time::Duration};

pub(super) struct Height {
    bindings: Bindings,
    policy_binding: Bindings,
    policy: StateCell<MotionPolicy>,
    duration: Duration,
    target: StateCell<(f32, MotionPolicy, Ease)>,
    pixels: StateCell<f32>,
    dimension: StateCell<Dimension>,
    open: Cell<Option<bool>>,
    natural: Cell<Option<f32>>,
    instant_open: Cell<bool>,
    pub skip_next_open: Cell<bool>,
}
impl Height {
    pub fn new(
        ctx: &mut BuildContext,
        slot: &mut DynSlot,
        panel: &Panel,
        duration: Duration,
    ) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, slot.id())?;
        let target = StateCell::new((0.0, MotionPolicy::Instant, motion::STANDARD));
        let pixels = motion::bind_target(ctx, slot.id(), &bindings, &target);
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
            duration,
            target,
            pixels,
            dimension,
            open: Cell::new(None),
            natural: Cell::new(None),
            instant_open: Cell::new(false),
            skip_next_open: Cell::new(false),
        })
    }

    pub fn bind_policy(&self, panel: &Panel, policy: &StateCell<MotionPolicy>) {
        self.policy_binding.clear();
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
        let policy = if instant || self.policy.get_val().duration().is_none() {
            MotionPolicy::Instant
        } else {
            MotionPolicy::Animated(self.duration)
        };
        self.target
            .set_if_changed((height, policy, motion::STANDARD));
    }

    pub fn sync(&self, open: bool) {
        let previous = self.open.replace(Some(open));
        let instant = self.policy.get_val().duration().is_none();
        if previous != Some(open) {
            let skip = open && self.skip_next_open.replace(false);
            self.instant_open
                .set(open && (previous.is_none() || skip || instant));
            if open {
                if let Some(height) = self.natural.get() {
                    self.retarget(height, self.instant_open.get());
                }
            } else {
                // The actual displayed height is the reversal origin. Cancelling a still
                // zero-height entry can retire immediately, with no ghost exit or flash.
                self.retarget(0.0, instant || self.pixels.get_val() == 0.0);
            }
        } else if instant {
            self.instant_open.set(open);
            self.retarget(self.target.get_val().0, true);
        }
        self.update_layout();
    }

    pub fn measured(&self, height: f32) -> bool {
        if self.open.get() != Some(true) || self.natural.get() == Some(height) {
            return false;
        }
        // Once fully open the panel returns to auto height. Content edits and reflow at idle
        // must not cause a new open transition. An interrupted transition uses the new target.
        let old = self.natural.replace(Some(height));
        let settled = old == Some(self.pixels.get_val());
        self.retarget(height, settled || self.instant_open.get());
        self.update_layout();
        true
    }

    pub fn exiting(&self) -> bool {
        self.open.get() == Some(false) && self.pixels.get_val() > 0.0
    }

    pub fn update_layout(&self) {
        let pixels = self.pixels.get_val();
        let open = self.open.get() == Some(true);
        if !open && pixels == 0.0 {
            self.natural.set(None);
        }
        let auto = open && (self.instant_open.get() || self.natural.get() == Some(pixels));
        self.dimension.set_if_changed(if auto {
            Dimension::auto()
        } else {
            Dimension::length(pixels)
        });
    }
}
