//! Provider grouping is independent of Tooltip payload types and native rendering.
use super::{GroupId, TooltipProviderProps};
use crate::{owner, scoped};
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger, Widget},
    ids::ElementId,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};
#[derive(Default)]
struct Registry {
    next: Cell<u64>,
    groups: RefCell<HashMap<u64, Weak<Group>>>,
}
impl Registry {
    fn get(ctx: &mut BuildContext) -> Weak<Self> {
        ctx.window_shared(Self::default)
    }
}
pub(crate) struct Member {
    id: ElementId,
    pub instant: StateCell<bool>,
    open: Rc<dyn Fn() -> bool>,
    close: Rc<dyn Fn() -> anyhow::Result<()>>,
}
impl Member {
    pub fn new(
        id: ElementId,
        open: impl Fn() -> bool + 'static,
        close: impl Fn() -> anyhow::Result<()> + 'static,
    ) -> Rc<Self> {
        Rc::new(Self {
            id,
            instant: StateCell::new(false),
            open: Rc::new(open),
            close: Rc::new(close),
        })
    }
}
#[derive(Clone)]
struct Current {
    id: ElementId,
    member: Weak<Member>,
}
pub(crate) struct Group {
    id: GroupId,
    owner: owner::Owner,
    alive: Cell<bool>,
    props: Cell<TooltipProviderProps>,
    pub delays: StateCell<TooltipProviderProps>,
    current: RefCell<Option<Current>>,
    command: Cell<u64>,
    pending: Cell<Option<u64>>,
    timer: RefCell<Option<FrameCallbackTrigger>>,
    registry: Weak<Registry>,
}
impl Group {
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        anyhow::ensure!(self.alive.get(), "Tooltip provider has retired");
        Ok(())
    }
    fn next(&self) -> u64 {
        let n = self.command.get().wrapping_add(1);
        self.command.set(n);
        n
    }
    fn cancel(&self) {
        self.pending.set(None);
        if let Some(timer) = self.timer.borrow().as_ref() {
            timer.cancel();
        }
    }
    fn publish_delays(&self) {
        let mut props = self.props.get();
        if self.current.borrow().is_some() {
            props.delay = std::time::Duration::ZERO;
        }
        self.delays.set_if_changed(props);
    }
    pub fn configure(&self, props: TooltipProviderProps) -> anyhow::Result<()> {
        props.validate()?;
        anyhow::ensure!(self.alive.get(), "Tooltip provider has retired");
        let previous = self.props.get();
        if previous == props {
            return Ok(());
        }
        self.props.set(props);
        let command = self.command.get();
        self.publish_delays();
        if self.command.get() != command || previous.timeout == props.timeout {
            return Ok(());
        }
        let member = self
            .current
            .borrow()
            .as_ref()
            .and_then(|current| current.member.upgrade());
        if member.is_some_and(|member| !(member.open)()) && self.command.get() == command {
            let command = self.next();
            self.schedule_reset(command)?;
        }
        Ok(())
    }
    pub fn opened(&self, member: &Rc<Member>) -> anyhow::Result<()> {
        anyhow::ensure!(self.alive.get(), "Tooltip provider has retired");
        let command = self.next();
        self.cancel();
        let previous = self.current.replace(Some(Current {
            id: member.id,
            member: Rc::downgrade(member),
        }));
        let other = previous.as_ref().is_some_and(|p| p.id != member.id);
        self.publish_delays();
        if self.command.get() != command {
            return Ok(());
        }
        member.instant.set_if_changed(other);
        if self.command.get() != command {
            return Ok(());
        }
        if let Some(previous) = previous.and_then(|p| p.member.upgrade()) {
            previous.instant.set_if_changed(other);
            if other && self.command.get() == command {
                (previous.close)()?;
            }
        }
        Ok(())
    }
    pub fn closed(&self, member: &Rc<Member>) -> anyhow::Result<()> {
        if !self.alive.get() || !self.is_current(member) {
            return Ok(());
        }
        let command = self.next();
        member.instant.set_if_changed(false);
        if self.command.get() == command {
            self.schedule_reset(command)?;
        }
        Ok(())
    }
    pub fn left(&self, member: &Rc<Member>) {
        if !self.alive.get() || !self.is_current(member) {
            return;
        }
        if (member.open)() {
            self.reset();
        } else if self.is_current(member) {
            // Base clears currentContext on a closed trigger's unmount but keeps currentId
            // until grace expires. Retaining its native box must not retain a close callback.
            self.current.borrow_mut().as_mut().unwrap().member = Weak::new();
        }
    }
    fn is_current(&self, member: &Rc<Member>) -> bool {
        self.current
            .borrow()
            .as_ref()
            .is_some_and(|p| p.id == member.id && p.member.ptr_eq(&Rc::downgrade(member)))
    }
    fn schedule_reset(&self, command: u64) -> anyhow::Result<()> {
        self.cancel();
        let timeout = self.props.get().timeout;
        if timeout.is_zero() {
            self.reset();
            return Ok(());
        }
        anyhow::ensure!(
            self.timer
                .borrow()
                .as_ref()
                .is_some_and(|t| t.request_after(timeout)),
            "Tooltip provider deadline has retired"
        );
        self.pending.set(Some(command));
        Ok(())
    }
    fn fire(&self) {
        let Some(command) = self.pending.take() else {
            return;
        };
        if !self.alive.get() || command != self.command.get() {
            return;
        }
        let current = self.current.borrow().clone();
        let open = current
            .and_then(|p| p.member.upgrade())
            .is_some_and(|m| (m.open)());
        if !open && command == self.command.get() {
            self.reset();
        }
    }
    fn reset(&self) {
        let command = self.next();
        self.cancel();
        let previous = self
            .current
            .borrow_mut()
            .take()
            .and_then(|p| p.member.upgrade());
        self.publish_delays();
        if command == self.command.get()
            && let Some(previous) = previous
        {
            previous.instant.set_if_changed(false);
        }
    }
    fn retire(&self) {
        if self.alive.replace(false) {
            self.reset();
            if let Some(registry) = self.registry.upgrade() {
                registry.groups.borrow_mut().remove(&self.id.0);
            }
        }
    }
}
struct Retirement(Weak<Group>);
impl Drop for Retirement {
    fn drop(&mut self) {
        if let Some(group) = self.0.upgrade() {
            group.retire();
        }
    }
}
// Retirement must run before the strong owner is released, including during window teardown.
pub(super) struct Owner {
    _retirement: Retirement,
    group: Rc<Group>,
}
impl Owner {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let registry = Registry::get(ctx);
        let shared = registry
            .upgrade()
            .expect("window owns Tooltip provider registry");
        let id = shared
            .next
            .get()
            .checked_add(1)
            .expect("Tooltip provider ID space exhausted");
        shared.next.set(id);
        let group = Rc::new(Group {
            id: GroupId(id),
            owner: owner::Owner::new(ctx, root, "Tooltip provider")?,
            alive: Cell::new(true),
            props: Cell::new(TooltipProviderProps::default()),
            delays: StateCell::new(TooltipProviderProps::default()),
            current: RefCell::default(),
            command: Cell::new(0),
            pending: Cell::new(None),
            timer: RefCell::default(),
            registry: registry.clone(),
        });
        let weak = Rc::downgrade(&group);
        let timer = ctx.frame_callback(root.id(), move || {
            if let Some(g) = weak.upgrade() {
                g.fire();
            }
            Ok(())
        })?;
        group.timer.replace(Some(timer));
        shared.groups.borrow_mut().insert(id, Rc::downgrade(&group));
        let cleanup = Retirement(Rc::downgrade(&group));
        ctx.on_unmount(root.id(), move |_| {
            drop(cleanup);
            Ok(())
        })?;
        Ok(Self {
            _retirement: Retirement(Rc::downgrade(&group)),
            group,
        })
    }
    pub fn id(&self) -> GroupId {
        self.group.id
    }
    pub fn group(&self) -> Rc<Group> {
        self.group.clone()
    }
}
pub(crate) struct GroupReading {
    reading: scoped::Reading<GroupId>,
    registry: Weak<Registry>,
}
impl GroupReading {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        Ok(Self {
            reading: scoped::Reading::new(ctx, owner)?,
            registry: Registry::get(ctx),
        })
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.reading.prepare(ctx)
    }
    pub fn get(&self) -> Option<Rc<Group>> {
        let registry = self.registry.upgrade()?;
        registry
            .groups
            .borrow()
            .get(&self.reading.value().get_val().0)
            .and_then(Weak::upgrade)
            .filter(|g| g.alive.get())
    }
}
#[cfg(test)]
mod tests;
