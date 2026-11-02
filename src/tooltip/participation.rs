//! Root participation in the nearest logical provider, independent of mounted popup content.
use super::{
    TooltipChangeReason, TooltipState,
    provider::{Group, GroupReading, Member},
};
use crate::{bindings::Bindings, dialog::DialogContext};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};
pub(super) struct Participation<P: Clone + 'static> {
    pub(super) state: RefCell<TooltipState<P>>,
    reading: GroupReading,
    group: RefCell<Weak<Group>>,
    pub(super) member: Rc<Member>,
    pub(super) disabled: StateCell<bool>,
    pub(super) delays: StateCell<Option<super::TooltipProviderProps>>,
    bindings: Bindings,
    group_bindings: Bindings,
    seen: Cell<Option<Option<ElementId>>>,
    generation: Cell<u64>,
    alive: Cell<bool>,
}
impl<P: Clone + 'static> Participation<P> {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        context: DialogContext<P>,
    ) -> gfx_ui::errors::Result<Rc<Self>> {
        let reading = GroupReading::new(ctx, root)?;
        let id = root.id();
        let value = Rc::new_cyclic(|weak: &Weak<Self>| {
            let input = weak.clone();
            let member = Member::new(
                id,
                move || {
                    input.upgrade().is_some_and(|p| {
                        let state = p.state.borrow();
                        state.open.get_val() && state.trigger.get_val().is_some()
                    })
                },
                move || {
                    context
                        .request_open(false, TooltipChangeReason::None, None)
                        .map(|_| ())
                },
            );
            Self {
                state: RefCell::new(TooltipState::default()),
                reading,
                group: RefCell::default(),
                member,
                disabled: StateCell::new(false),
                delays: StateCell::new(None),
                bindings: Bindings::default(),
                group_bindings: Bindings::default(),
                seen: Cell::new(None),
                generation: Cell::new(0),
                alive: Cell::new(true),
            }
        });
        let cleanup = Retirement(Rc::downgrade(&value));
        ctx.on_unmount(root.id(), move |_| {
            drop(cleanup);
            Ok(())
        })?;
        Ok(value)
    }
    pub(super) fn bind(self: &Rc<Self>, ctx: &BuildContext, state: &TooltipState<P>) {
        self.bindings.clear();
        self.state.replace(state.clone());
        self.seen.set(None);
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        let weak = Rc::downgrade(self);
        let reporter = ctx.error_reporter();
        self.bindings.watch(&state.open, move |_| {
            if let Some(p) = weak.upgrade()
                && let Err(error) = p.observe()
            {
                reporter.report(error);
            }
        });
        if generation != self.generation.get() {
            return;
        }
        let weak = Rc::downgrade(self);
        let reporter = ctx.error_reporter();
        self.bindings.watch(&state.trigger, move |_| {
            if let Some(p) = weak.upgrade()
                && let Err(error) = p.observe()
            {
                reporter.report(error);
            }
        });
        if generation != self.generation.get() {
            return;
        }
        let disabled = self.disabled.clone();
        self.bindings
            .watch(&state.disabled, move |v| disabled.set_if_changed(v));
    }
    pub(super) fn prepare(self: &Rc<Self>, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.reading.prepare(ctx)?;
        let next = self.reading.get();
        let same = match (self.group.borrow().upgrade(), &next) {
            (None, None) => true,
            (Some(a), Some(b)) => Rc::ptr_eq(&a, b),
            _ => false,
        };
        if !same {
            if let Some(previous) = self.group.borrow().upgrade() {
                previous.left(&self.member);
            }
            self.group_bindings.clear();
            self.group
                .replace(next.as_ref().map_or_else(Weak::new, Rc::downgrade));
            self.seen.set(None);
            if let Some(next) = next {
                let output = self.delays.clone();
                self.group_bindings
                    .watch(&next.delays, move |v| output.set_if_changed(Some(v)));
            } else {
                self.delays.set_if_changed(None);
                self.member.instant.set_if_changed(false);
            }
        }
        self.observe()?;
        Ok(())
    }
    fn observe(&self) -> anyhow::Result<()> {
        if !self.alive.get() {
            return Ok(());
        }
        // The source group observes isOpenedByTrigger. Clearing an already closed trigger
        // does not change that value and must not restart its grace deadline after unmount.
        let active = {
            let state = self.state.borrow();
            state
                .open
                .get_val()
                .then(|| state.trigger.get_val())
                .flatten()
        };
        if self.seen.replace(Some(active)) == Some(active) {
            return Ok(());
        }
        let group = self.group.borrow().upgrade();
        if let Some(group) = group {
            if active.is_some() {
                group.opened(&self.member)?;
            } else {
                group.closed(&self.member)?;
            }
        }
        Ok(())
    }
    fn retire(&self) {
        if self.alive.replace(false) {
            self.bindings.clear();
            self.group_bindings.clear();
            if let Some(group) = self.group.borrow().upgrade() {
                group.left(&self.member);
            }
            *self.group.borrow_mut() = Weak::new();
        }
    }
}
struct Retirement<P: Clone + 'static>(Weak<Participation<P>>);
impl<P: Clone + 'static> Drop for Retirement<P> {
    fn drop(&mut self) {
        if let Some(p) = self.0.upgrade() {
            p.retire();
        }
    }
}
impl<P: Clone + 'static> Drop for Participation<P> {
    fn drop(&mut self) {
        self.retire();
    }
}
