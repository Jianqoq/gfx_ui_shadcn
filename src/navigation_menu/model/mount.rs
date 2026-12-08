//! Keep a live panel until its replacement is committed and its exit has settled.
use super::{Model, NavigationMenuContext};
use crate::navigation_menu::keyboard_scope::KeyboardScope;
use gfx_ui::{
    build::BuildContext,
    elements::{DynChildId, DynMutationOutcome, DynMutationTicket},
};
use std::{cell::Cell, rc::Rc};

pub(in crate::navigation_menu) type Factory =
    Rc<dyn Fn() -> anyhow::Result<(DynChildId, DynMutationTicket)>>;

#[derive(Clone, Copy, Default)]
enum Status {
    #[default]
    Idle,
    Mounting,
    Mounted(DynChildId),
    Removing,
    Rejected,
    RetainedAfterRejection(DynChildId),
}

pub(super) struct Source<T> {
    value: T,
    keep_mounted: bool,
    factory: Factory,
    remove: Rc<dyn Fn(DynChildId) -> anyhow::Result<DynMutationTicket>>,
    status: Cell<Status>,
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    pub(in crate::navigation_menu) fn register_source(
        &self,
        value: T,
        keep_mounted: bool,
        factory: Factory,
        remove: Rc<dyn Fn(DynChildId) -> anyhow::Result<DynMutationTicket>>,
    ) -> anyhow::Result<()> {
        let mut sources = self.sources.borrow_mut();
        anyhow::ensure!(
            !sources.iter().any(|source| source.value == value)
                && !self
                    .entries
                    .borrow()
                    .panels
                    .values()
                    .any(|key| *key == value),
            "a navigation menu value can own only one content source",
        );
        sources.push(Rc::new(Source {
            value,
            keep_mounted,
            factory,
            remove,
            status: Cell::default(),
        }));
        self.invalidate();
        Ok(())
    }

    /// True while the current requested panel has a queued structural transaction.
    pub(super) fn sync_sources(
        self: &Rc<Self>,
        ctx: &BuildContext,
        value: Option<&T>,
    ) -> anyhow::Result<bool> {
        let sources = self.sources.borrow().clone();
        if sources.is_empty() {
            return Ok(false);
        }
        let hierarchy = self.hierarchy.upgrade().expect("live menu has a hierarchy");
        // The ancestor's native removal already owns this subtree. A child mutation queued
        // in the same layout pass would be rejected when the ancestor destroys its host.
        if hierarchy.retiring_ancestor(ctx, self.root) {
            return Ok(false);
        }
        let pose = self.presentation.panels.get_val();
        let context = self.context();
        let mut waiting = false;
        for source in sources {
            let selected = value == Some(&source.value);
            let panel = self
                .entries
                .borrow()
                .panels
                .iter()
                .find_map(|(&id, value)| (*value == source.value).then_some(id));
            let visible =
                panel.is_some_and(|id| pose.active == Some(id) || pose.outgoing == Some(id));
            let desired = source.keep_mounted || selected || visible;
            let retiring = if desired {
                None
            } else {
                panel.and_then(|id| hierarchy.panel(id))
            };
            if source.sync(desired, &context, retiring)? && selected {
                waiting = true;
            }
        }
        Ok(waiting)
    }
}

impl<T: Clone + PartialEq + 'static> Source<T> {
    fn sync(
        self: &Rc<Self>,
        desired: bool,
        menu: &NavigationMenuContext<T>,
        retiring: Option<Rc<KeyboardScope>>,
    ) -> anyhow::Result<bool> {
        match self.status.get() {
            Status::Idle if desired => {
                let (child, ticket) = (self.factory)()?;
                self.status.set(Status::Mounting);
                let source = Rc::downgrade(self);
                let menu = menu.clone();
                ticket.on_complete(move |outcome| {
                    if let Some(source) = source.upgrade() {
                        source.status.set(
                            if matches!(outcome, DynMutationOutcome::Committed { .. }) {
                                Status::Mounted(child)
                            } else {
                                Status::Rejected
                            },
                        );
                    }
                    if let Ok(model) = menu.model() {
                        model.invalidate();
                    }
                });
                Ok(true)
            }
            Status::Mounted(child) if !desired => {
                let ticket = (self.remove)(child)?;
                self.status.set(Status::Removing);
                if let Some(panel) = &retiring {
                    panel.retiring.set(true);
                }
                let source = Rc::downgrade(self);
                let menu = menu.clone();
                ticket.on_complete(move |outcome| {
                    if let Some(panel) = retiring {
                        panel.retiring.set(false);
                    }
                    if let Some(source) = source.upgrade() {
                        source.status.set(
                            if matches!(outcome, DynMutationOutcome::Committed { .. }) {
                                Status::Idle
                            } else {
                                Status::RetainedAfterRejection(child)
                            },
                        );
                    }
                    if let Ok(model) = menu.model() {
                        model.invalidate();
                    }
                });
                Ok(false)
            }
            Status::Mounting | Status::Removing => Ok(true),
            // A rejected removal leaves the prior native subtree live. Keep its identity
            // across reopen and let the next exit schedule a fresh removal.
            Status::RetainedAfterRejection(child) if desired => {
                self.status.set(Status::Mounted(child));
                Ok(false)
            }
            Status::Rejected if !desired => {
                self.status.set(Status::Idle);
                Ok(false)
            }
            _ => Ok(false),
        }
    }
}
