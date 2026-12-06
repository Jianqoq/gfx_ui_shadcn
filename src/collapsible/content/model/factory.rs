//! Factory/configuration ownership is separate from the physical per-frame panel lifecycle.
use super::{Config, Factory, Panel};
use crate::collapsible::{
    CollapsibleContentProps, CollapsibleContentStatus, CollapsibleContext, content::scope::Body,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::DynMutationOutcome,
    layout::StyleExt,
    var::StateCell,
};
use std::{any::TypeId, rc::Rc};
impl Panel {
    pub fn configure<C, F>(
        &self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleContentProps<'_>,
        factory: F,
    ) -> anyhow::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.configure_factory(ctx, root, props, factory, false)
    }

    pub(in crate::collapsible::content) fn configure_factory<C, F>(
        &self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleContentProps<'_>,
        factory: F,
        staged: bool,
    ) -> anyhow::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.validate(ctx)?;
        root.validate(ctx)?;
        let replace_type = self
            .0
            .config
            .borrow()
            .as_ref()
            .is_some_and(|c| c.body_type != TypeId::of::<C>());
        self.0.bindings.clear();
        if self.0.pending.get() || replace_type {
            self.clear()?;
            // The exit belongs to the body being retired. Reusing its lease can mount the
            // replacement while the logical Panel is already closed.
            self.0.keyframes.reset(ctx);
            for transition in self.transitions() {
                transition.reset();
            }
        }
        let old = self.0.config.replace(Some(Config {
            root: root.clone(),
            registration: None,
            staged,
            keep: props
                .keep_mounted_source
                .cloned()
                .unwrap_or_else(|| StateCell::new(props.keep_mounted)),
            found: props
                .hidden_until_found_source
                .cloned()
                .unwrap_or_else(|| StateCell::new(props.hidden_until_found)),
            body_type: TypeId::of::<C>(),
        }));
        let setup = Rc::new(factory);
        let next: Factory = Rc::new(move |slot, weak, serial| {
            let setup = setup.clone();
            let current = weak.clone();
            let (_, ticket) = slot.set_with::<Body<C>, _>(move |body, ctx| {
                let Ok(panel) = current.panel() else {
                    body.shown.set(false);
                    return Ok(());
                };
                if panel.0.serial.get() != serial || !panel.required() {
                    body.shown.set(false);
                    return Ok(());
                }
                body.shown = panel.0.shown.clone();
                panel.0.candidate.set(Some(body.id()));
                setup(&mut body.inner, ctx)?;
                body.panel = Some((current.clone(), serial));
                Ok(())
            })?;
            ticket.on_complete(move |outcome| {
                if let Ok(panel) = weak.panel() {
                    if panel.0.serial.get() != serial {
                        return;
                    }
                    panel.0.pending.set(false);
                    match outcome {
                        DynMutationOutcome::Committed { .. } => {
                            panel.0.body.set(panel.0.candidate.take());
                            panel.0.status.set(panel.body_status(panel.reading()));
                        }
                        DynMutationOutcome::Rejected { .. } => {
                            panel.0.candidate.set(None);
                            panel.0.status.set(CollapsibleContentStatus::Failed);
                            panel.0.visible.set(false);
                        }
                        DynMutationOutcome::Pending => {}
                    }
                    panel.invalidate();
                }
            });
            Ok(ticket)
        });
        let previous = self.0.factory.replace(Some(next));
        let sources = {
            let c = self.0.config.borrow();
            let c = c.as_ref().unwrap();
            [c.keep.clone(), c.found.clone()]
        };
        for source in &sources {
            let weak = self.context();
            self.0.bindings.watch(source, move |_| {
                if let Ok(panel) = weak.panel() {
                    panel.invalidate();
                }
            });
        }
        let weak = self.context();
        self.0.bindings.watch(&root.changes()?, move |_| {
            if let Ok(panel) = weak.panel() {
                panel.invalidate();
            }
        });
        if self.0.status.get() == CollapsibleContentStatus::Failed {
            self.0.status.set(CollapsibleContentStatus::Unmounted);
        }
        if staged {
            self.invalidate();
        } else {
            self.commit_registration(false)?;
        }
        drop(previous);
        drop(old);
        Ok(())
    }

    pub(in crate::collapsible::content) fn commit_registration(
        &self,
        entering: bool,
    ) -> anyhow::Result<bool> {
        let root = {
            let config = self.0.config.borrow();
            let Some(config) = config.as_ref().filter(|c| c.registration.is_none()) else {
                return Ok(false);
            };
            config.root.model()?
        };
        // A candidate may fail after setup. Publish aria-controls only after the native
        // host commits its actual Panel, and install the lease before notifying observers.
        let registration = root.register_panel(self.0.owner);
        {
            let mut config = self.0.config.borrow_mut();
            let config = config.as_mut().unwrap();
            config.registration = Some(registration.serial());
            config.staged = false;
        }
        self.0.bindings.on_retire(move || drop(registration));
        if entering {
            // The disclosure already crossed its closed state before this fresh surface
            // committed. Recreate that side of the animation cycle before opening it.
            self.0.keyframes.observe(
                super::Reading {
                    active: true,
                    ..Default::default()
                },
                false,
            );
            for transition in self.transitions() {
                transition.sync(false);
            }
        }
        root.publish();
        self.invalidate();
        Ok(true)
    }
}
