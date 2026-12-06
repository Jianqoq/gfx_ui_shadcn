//! Authored tracks run on the real Panel's Motion owner and govern its mounted lifetime.
use super::{CollapsibleContentContext, CollapsibleContentDimensions, Panel, Phase, Reading};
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
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};

/// Reusable, stopped Motion bindings on the Panel element, in declaration order.
#[derive(Clone, Copy, Default)]
pub struct CollapsiblePanelKeyframes<'a> {
    pub enter: &'a [BindingId],
    pub exit: &'a [BindingId],
}

struct Recipe {
    enter: Rc<[BindingId]>,
    exit: Rc<[BindingId]>,
    policy: StateCell<MotionPolicy>,
    restore: Rc<dyn Fn(bool)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Enter,
    Exit,
}

impl Recipe {
    fn tracks(&self, direction: Direction) -> &Rc<[BindingId]> {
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
    dimensions: Option<CollapsibleContentDimensions>,
}

#[derive(Default)]
pub(super) struct Keyframes {
    recipe: RefCell<Option<Recipe>>,
    cycle: Cell<Cycle>,
    policy_watch: Bindings,
    skip_next_open: Cell<bool>,
    dimensions_source: OnceCell<StateCell<Option<CollapsibleContentDimensions>>>,
}

impl Keyframes {
    pub(super) fn observe(&self, state: Reading, has_body: bool) {
        let Some((animated, enter, exit)) = self.recipe.borrow().as_ref().map(|recipe| {
            (
                recipe.policy.get_val().duration().is_some(),
                !recipe.enter.is_empty(),
                !recipe.exit.is_empty(),
            )
        }) else {
            return;
        };
        let mut cycle = self.cycle.get();
        let current = state.active.then_some(state.open);
        let previous = std::mem::replace(&mut cycle.open, current);
        if previous != current {
            let skip_open = state.open && self.skip_next_open.replace(false);
            cycle.waiting = match (previous, current) {
                (Some(false), Some(true)) if animated && !skip_open && enter => {
                    Some(Direction::Enter)
                }
                (Some(true), Some(false)) if animated && has_body && exit => Some(Direction::Exit),
                _ => None,
            };
            cycle.stop = cycle.playing.is_some();
            cycle.restore = cycle.waiting.is_none() && current.is_some();
            cycle.dimensions = None;
        } else if !animated && (cycle.waiting.take().is_some() || cycle.playing.is_some()) {
            cycle.stop = cycle.playing.is_some();
            cycle.restore = current.is_some();
            cycle.dimensions = None;
        }
        self.cycle.set(cycle);
    }

    pub(super) fn awaiting_measurement(&self) -> bool {
        let cycle = self.cycle.get();
        cycle.waiting.is_some() && cycle.dimensions.is_none()
    }

    pub(super) fn needs_measurement(&self, state: Reading) -> bool {
        let cycle = self.cycle.get();
        cycle.dimensions.is_none()
            && match cycle.waiting {
                Some(Direction::Enter) => state.open,
                Some(Direction::Exit) => !state.open && state.phase == Phase::Ending,
                None => false,
            }
    }

    pub(super) fn measure(&self, dimensions: CollapsibleContentDimensions) {
        let mut cycle = self.cycle.get();
        cycle.dimensions = Some(dimensions);
        self.cycle.set(cycle);
        self.publish_dimensions();
    }

    pub(super) fn dimensions(&self) -> Option<CollapsibleContentDimensions> {
        self.cycle.get().dimensions
    }

    fn publish_dimensions(&self) {
        if let Some(source) = self.dimensions_source.get() {
            source.set_if_changed(self.dimensions());
        }
    }

    pub(super) fn prepare(
        &self,
        ctx: &mut BuildContext,
        panel: &Panel,
        state: Reading,
    ) -> anyhow::Result<()> {
        let has_body = panel.0.body.get().is_some();
        self.observe(state, has_body);
        let (restore, started) = {
            let recipe = self.recipe.borrow();
            let Some(recipe) = recipe.as_ref() else {
                return Ok(());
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
                && !tracks_active(ctx, panel.0.owner, recipe.tracks(direction))
            {
                cycle.playing = None;
                cycle.restore = true;
                cycle.dimensions = None;
            }
            let mut started = None;
            if let Some(direction) = cycle.waiting
                && has_body
                && let Some(dimensions) = cycle.dimensions
            {
                cycle.waiting = None;
                let displayable = direction == Direction::Enter
                    || dimensions.width > 0.0
                    || dimensions.height > 0.0;
                if displayable && start(ctx, panel.0.owner, recipe.tracks(direction)) {
                    cycle.playing = Some(direction);
                    started = Some((direction, recipe.tracks(direction).clone()));
                } else {
                    cycle.restore = true;
                    cycle.dimensions = None;
                }
            }
            let apply = cycle.restore.then(|| recipe.restore.clone());
            cycle.restore = false;
            self.cycle.set(cycle);
            (apply, started)
        };
        if let Some(apply) = restore {
            apply(state.open);
        }
        self.publish_dimensions();
        if let Some((direction, ids)) = started {
            // Only the new tracks are sampled. The renderer does not advance the clock on
            // layout retries, so deferring this first update would expose the expanded probe.
            for id in ids.iter().copied() {
                if !self.active(direction) {
                    break;
                }
                if let Some(mut track) = ctx.motion_manager.get_mut(id)
                    && track.node_id == panel.0.owner
                {
                    track.update()?;
                }
            }
            let mut cycle = self.cycle.get();
            if cycle.playing == Some(direction)
                && !cycle.stop
                && !tracks_active(ctx, panel.0.owner, &ids)
            {
                // A zero-duration binding can finish in its first update, leaving no future
                // animation frame to release the measurement and the mounted exit.
                cycle.playing = None;
                cycle.dimensions = None;
                self.cycle.set(cycle);
                let restore = self
                    .recipe
                    .borrow()
                    .as_ref()
                    .map(|recipe| recipe.restore.clone());
                if let Some(apply) = restore {
                    apply(state.open);
                }
                self.publish_dimensions();
            }
        }
        Ok(())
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
        self.publish_dimensions();
    }
}

fn cancel(ctx: &mut BuildContext, ids: &[BindingId]) {
    for &id in ids {
        ctx.motion_manager.cancel_animation(id);
    }
}

fn tracks_active(ctx: &BuildContext, owner: ElementId, ids: &[BindingId]) -> bool {
    ids.iter().any(|id| {
        ctx.motion_manager.get(*id).is_some_and(|track| {
            track.node_id == owner
                && matches!(track.state(), BindingState::Running | BindingState::Paused)
        })
    })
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
    /// The measured scroll box supplied to authored keyframes.
    ///
    /// A new snapshot is published before each playback. Both dimensions remain fixed during
    /// that playback. `None` represents the settled or unmeasured `auto` value.
    pub fn keyframe_dimensions_source(
        &self,
    ) -> anyhow::Result<StateCell<Option<CollapsibleContentDimensions>>> {
        let panel = self.panel()?;
        let authored = &panel.0.keyframes;
        Ok(authored
            .dimensions_source
            .get_or_init(|| StateCell::new(authored.dimensions()))
            .clone())
    }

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
        authored.publish_dimensions();
        Ok(())
    }
}
