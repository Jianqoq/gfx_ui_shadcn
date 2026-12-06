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
        self.validate(ctx)?;
        let root_model = root.validate(ctx)?;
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
        let registration = root_model.register_panel(self.0.owner);
        let old = self.0.config.replace(Some(Config {
            root: root.clone(),
            registration: registration.serial(),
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
        self.0.bindings.on_retire(move || drop(registration));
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
        self.invalidate();
        drop(previous);
        drop(old);
        Ok(())
    }
}
