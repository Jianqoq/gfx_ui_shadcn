//! Color tracks remain owned by the Item while its configuration changes.
use crate::{
    bindings::Bindings,
    motion::{self, STANDARD},
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    motion::{Ease, MotionPolicy},
    var::StateCell,
};
use std::cell::Cell;

pub(super) struct Paint {
    bindings: Bindings,
    pub(super) fill: ColorTrack,
    pub(super) border: ColorTrack,
}

impl Paint {
    pub(super) fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        let id = root.id();
        bindings.attach(ctx, id)?;
        Ok(Self {
            fill: ColorTrack::new(ctx, id, &bindings),
            border: ColorTrack::new(ctx, id, &bindings),
            bindings,
        })
    }
}

impl Drop for Paint {
    fn drop(&mut self) {
        self.bindings.clear();
    }
}

pub(super) struct ColorTrack {
    target: StateCell<(Color, MotionPolicy, Ease)>,
    pub(super) output: StateCell<Color>,
}

impl ColorTrack {
    fn new(ctx: &mut BuildContext, id: gfx_ui::ids::ElementId, bindings: &Bindings) -> Self {
        let target = StateCell::new((Color::TRANSPARENT, MotionPolicy::Instant, STANDARD));
        let output = motion::bind_target(ctx, id, bindings, &target);
        Self { target, output }
    }

    pub(super) fn bind(
        &self,
        bindings: &Bindings,
        color: &StateCell<Color>,
        policy: &StateCell<MotionPolicy>,
    ) {
        let color = color.clone();
        let policy = policy.clone();
        let source = bindings.cell([color.dependency(), policy.dependency()], move || {
            (color.get_val(), policy.get_val())
        });
        let target = self.target.clone();
        let first = Cell::new(true);
        bindings.watch(source.as_state(), move |(color, policy)| {
            let policy = if first.replace(false) {
                MotionPolicy::Instant
            } else {
                policy
            };
            target.set_if_changed((color, policy, STANDARD));
        });
    }
}
