//! Authored tracks run on the real Panel's Motion owner and govern its mounted lifetime.
use super::{CollapsibleContentContext, Panel, Phase, Reading};
use crate::bindings::Bindings;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::{
        MotionPolicy,
        binding::{BindingId, BindingState},
    },
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Reusable, stopped Motion bindings on the Panel element, in declaration order.
#[derive(Clone, Copy, Default)]
pub struct CollapsiblePanelKeyframes<'a> {
    pub enter: &'a [BindingId],
    pub exit: &'a [BindingId],
}

struct Recipe {
    enter: Box<[BindingId]>,
    exit: Box<[BindingId]>,
    policy: StateCell<MotionPolicy>,
    restore: Rc<dyn Fn(bool)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Enter,
    Exit,
}

impl Recipe {
    fn tracks(&self, direction: Direction) -> &[BindingId] {
        match direction {
            Direction::Enter => &self.enter,
            Direction::Exit => &self.exit,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Cycle {
    open: Option<bool>,
    waiting: Option<Direction>,
    playing: Option<Direction>,
    stop: bool,
    restore: bool,
}

#[derive(Default)]
pub(super) struct Keyframes {
    recipe: RefCell<Option<Recipe>>,
    cycle: Cell<Cycle>,
    policy_watch: Bindings,
    skip_next_open: Cell<bool>,
}

impl Keyframes {
    pub(super) fn observe(&self, state: Reading, has_body: bool) {
        let recipe = self.recipe.borrow();
        let Some(recipe) = recipe.as_ref() else {
            return;
        };
        let mut cycle = self.cycle.get();
        let current = state.active.then_some(state.open);
        let previous = std::mem::replace(&mut cycle.open, current);
        let animated = recipe.policy.get_val().duration().is_some();
        if previous != current {
            let skip_open = state.open && self.skip_next_open.replace(false);
            cycle.waiting = match (previous, current) {
                (Some(false), Some(true)) if animated && !skip_open && !recipe.enter.is_empty() => {
                    Some(Direction::Enter)
                }
                (Some(true), Some(false)) if animated && has_body && !recipe.exit.is_empty() => {
                    Some(Direction::Exit)
                }
                _ => None,
            };
            cycle.stop = cycle.playing.is_some();
            cycle.restore = cycle.waiting.is_none() && current.is_some();
        } else if !animated && (cycle.waiting.take().is_some() || cycle.playing.is_some()) {
            cycle.stop = cycle.playing.is_some();
            cycle.restore = current.is_some();
        }
        self.cycle.set(cycle);
    }

    pub(super) fn prepare(&self, ctx: &mut BuildContext, panel: &Panel, state: Reading) {
        let has_body = panel.0.body.get().is_some();
        self.observe(state, has_body);
        let restore = {
            let recipe = self.recipe.borrow();
            let Some(recipe) = recipe.as_ref() else {
                return;
            };
            let mut cycle = self.cycle.get();
            if cycle.stop {
                if let Some(direction) = cycle.playing.take() {
                    cancel(ctx, recipe.tracks(direction));
                    // Returning to the settled style also clears properties animated only by
                    // the retired direction, before the replacement starts publishing samples.
                    cycle.restore |= cycle.open.is_some();
                }
                cycle.stop = false;
            }
            if let Some(direction) = cycle.playing
                && !recipe.tracks(direction).iter().any(|id| {
                    ctx.motion_manager.get(*id).is_some_and(|track| {
                        track.node_id == panel.0.owner
                            && matches!(track.state(), BindingState::Running | BindingState::Paused)
                    })
                })
            {
                cycle.playing = None;
                cycle.restore = true;
            }
            if let Some(direction) = cycle.waiting
                && has_body
                && (direction == Direction::Enter || state.phase == Phase::Ending)
            {
                cycle.waiting = None;
                let displayable = direction == Direction::Enter
                    || ctx
                        .tree
                        .size(panel.0.owner)
                        .is_ok_and(|(w, h)| w > 0.0 || h > 0.0);
                if displayable && start(ctx, panel.0.owner, recipe.tracks(direction)) {
                    cycle.playing = Some(direction);
                } else {
                    cycle.restore = true;
                }
            }
            let apply = cycle.restore.then(|| recipe.restore.clone());
            cycle.restore = false;
            self.cycle.set(cycle);
            apply
        };
        if let Some(apply) = restore {
            apply(state.open);
        }
    }

    fn active(&self, direction: Direction) -> bool {
        let cycle = self.cycle.get();
        cycle.waiting == Some(direction) || (!cycle.stop && cycle.playing == Some(direction))
    }

    pub(super) fn exiting(&self) -> bool {
        self.active(Direction::Exit)
    }

    pub(super) fn opening(&self) -> bool {
        self.active(Direction::Enter)
    }

    pub(super) fn suppress_next_open(&self, suppress: bool) {
        // A reveal before installing keyframes belongs to that earlier lifecycle only.
        self.skip_next_open
            .set(suppress && self.recipe.borrow().is_some());
    }

    pub(super) fn reset(&self, ctx: &mut BuildContext) {
        let playing = self.cycle.replace(Cycle::default()).playing;
        if let Some(direction) = playing
            && let Some(recipe) = self.recipe.borrow().as_ref()
        {
            cancel(ctx, recipe.tracks(direction));
        }
    }

    pub(super) fn retire(&self) {
        self.policy_watch.clear();
        self.cycle.set(Cycle::default());
        drop(self.recipe.take());
    }
}

fn cancel(ctx: &mut BuildContext, ids: &[BindingId]) {
    for &id in ids {
        ctx.motion_manager.cancel_animation(id);
    }
}

fn start(ctx: &mut BuildContext, owner: ElementId, ids: &[BindingId]) -> bool {
    let mut started = false;
    for &id in ids {
        if let Some(mut track) = ctx.motion_manager.get_mut(id)
            && track.node_id == owner
        {
            // CSS keyframes restart from their authored endpoint when a direction reverses.
            track.start_over();
            track.start();
            started = true;
        }
    }
    started
}

impl CollapsibleContentContext {
    /// Play caller-built Motion bindings on the Panel. The last live exit track holds the body.
    ///
    /// Bindings belong to this window and the actual Panel element. Keep playback under this
    /// controller while configured. `restore` applies the nonanimated style for the current
    /// logical open state after playback, or when the state skips motion.
    pub fn configure_keyframes(
        &self,
        ctx: &mut BuildContext,
        policy: &StateCell<MotionPolicy>,
        tracks: CollapsiblePanelKeyframes<'_>,
        restore: impl Fn(bool) + 'static,
    ) -> anyhow::Result<()> {
        let panel = self.panel()?;
        panel.validate(ctx)?;
        for ids in [tracks.enter, tracks.exit] {
            for (index, id) in ids.iter().enumerate() {
                anyhow::ensure!(
                    !ids[..index].contains(id),
                    "Duplicate Panel keyframe binding"
                );
                anyhow::ensure!(
                    ctx.motion_manager
                        .get(*id)
                        .is_some_and(|track| track.node_id == panel.0.owner)
                        && !panel
                            .transitions()
                            .any(|transition| transition.owns_binding(*id)),
                    "Panel keyframe binding must belong to its own surface and playback"
                );
            }
        }
        let authored = &panel.0.keyframes;
        authored.reset(ctx);
        let old =
            authored
                .recipe
                .replace(
                    (!tracks.enter.is_empty() || !tracks.exit.is_empty()).then(|| Recipe {
                        enter: tracks.enter.into(),
                        exit: tracks.exit.into(),
                        policy: policy.clone(),
                        restore: Rc::new(restore),
                    }),
                );
        authored.policy_watch.clear();
        if authored.recipe.borrow().is_some() {
            let weak = self.clone();
            authored.policy_watch.watch(policy, move |_| {
                if let Ok(panel) = weak.panel() {
                    panel.invalidate();
                }
            });
        } else {
            authored.suppress_next_open(false);
            panel.invalidate();
        }
        if let Some(recipe) = old {
            (recipe.restore)(panel.reading().open);
        }
        Ok(())
    }
}
