//! Native ancestry selects the root on topology changes; data updates use owned subscriptions.
use super::{ProgressDisplay, ProgressProps, ProgressReading, ProgressStatus};
use crate::{bindings::Bindings, scoped, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    semantics::{SemanticNumericRange, SemanticsHandle},
    var::{State, StateCell, batch},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Key(Option<ElementId>);
#[derive(Default)]
struct Models(RefCell<HashMap<ElementId, Weak<Model>>>);
pub(super) struct Model {
    pub display: State<Rc<ProgressDisplay>>,
    pub status: StateCell<ProgressStatus>,
    pub label: StateCell<Option<ElementId>>,
    pub theme: Theme,
    pub bindings: Bindings,
    alive: Cell<bool>,
    revision: Cell<u64>,
    semantics: SemanticsHandle,
    failure: RefCell<Option<String>>,
    redraw: Rc<Cell<bool>>,
}
impl Model {
    fn publish(
        &self,
        value: Option<f64>,
        domain: (f64, f64),
        format: &super::format::Formatter,
        aria: Option<&super::ProgressAriaFormatter>,
        override_text: Option<&str>,
    ) {
        if !self.alive.get() {
            return;
        }
        let ticket = self.revision.get().wrapping_add(1);
        self.revision.set(ticket);
        let reading = ProgressReading::new(value, domain.0, domain.1);
        let formatted = format.format(reading);
        if !self.alive.get() || self.revision.get() != ticket {
            return;
        }
        let formatted = match formatted {
            Ok(value) => value,
            Err(error) => {
                // A locale may first become used after a null root receives a value.
                // Report that real render error through preparation; never panic in an observer.
                self.failure.replace(Some(error.to_string()));
                self.redraw.set(true);
                return;
            }
        };
        self.failure.borrow_mut().take();
        // Base computes getAriaValueText before merging authored attributes. An override
        // replaces its result but must still allow the callback to publish a newer value.
        let computed = aria.map(|formatter| formatter(&formatted, value));
        if !self.alive.get() || self.revision.get() != ticket {
            return;
        }
        let value_text = override_text
            .map(str::to_owned)
            .or(computed)
            .unwrap_or_else(|| reading.aria_value_text(&formatted));
        batch(|| {
            self.status.set_if_changed(reading.status);
            self.display.set_if_changed(Rc::new(ProgressDisplay {
                reading,
                formatted_value: formatted,
                value_text,
            }));
        });
        // A renderer/formatter can synchronously update the controlled input. The outer
        // delivery must not overwrite the newer publication after those observers run.
        if !self.alive.get() || self.revision.get() != ticket {
            return;
        }
        match value.filter(|v| v.is_finite()) {
            Some(v) => self.semantics.set_value(v),
            None => self.semantics.clear_value(),
        }
    }
    fn retire(&self) {
        if self.alive.replace(false) {
            self.revision.set(self.revision.get().wrapping_add(1));
            self.bindings.clear();
            self.label.set_if_changed(None);
        }
    }
}
struct RootLease {
    model: Weak<Model>,
    models: Weak<Models>,
    id: ElementId,
}
impl Drop for RootLease {
    fn drop(&mut self) {
        if let Some(model) = self.model.upgrade() {
            model.retire();
        }
        if let Some(models) = self.models.upgrade() {
            let mut map = models.0.borrow_mut();
            if map.get(&self.id).is_some_and(|m| m.ptr_eq(&self.model)) {
                map.remove(&self.id);
            }
        }
    }
}
pub(super) struct Root {
    _lease: RootLease,
    pub model: Rc<Model>,
    provider: scoped::Provider<Key>,
    owner: ElementId,
    pub flow: crate::layout_direction::LayoutDirectionReading,
}
impl Root {
    pub fn new(ctx: &mut BuildContext, owner: &mut impl Widget) -> gfx_ui::errors::Result<Self> {
        let id = owner.id();
        let models = ctx.window_shared(Models::default);
        let provider = scoped::Provider::new(ctx, owner)?;
        let flow = crate::layout_direction::use_layout_direction(ctx, owner)?;
        let model = Rc::new(Model {
            display: State::new(Rc::new(ProgressDisplay::default())),
            status: StateCell::new(ProgressStatus::Indeterminate),
            label: StateCell::new(None),
            theme: Theme::default(),
            bindings: Bindings::default(),
            alive: Cell::new(true),
            revision: Cell::new(0),
            semantics: owner.semantics_handle(),
            failure: RefCell::new(None),
            redraw: owner.get_base().get_redraw_signal(),
        });
        model.bindings.attach(ctx, id)?;
        models
            .upgrade()
            .unwrap()
            .0
            .borrow_mut()
            .insert(id, Rc::downgrade(&model));
        let lease = || RootLease {
            model: Rc::downgrade(&model),
            models: models.clone(),
            id,
        };
        let cleanup = lease();
        ctx.on_unmount(id, move |_| {
            drop(cleanup);
            Ok(())
        })?;
        let result = Self {
            _lease: lease(),
            model,
            provider,
            owner: id,
            flow,
        };
        result.provider.value().set(Key(Some(id)));
        Ok(result)
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.provider.validate(ctx)?;
        ctx.validate_owner(self.owner)?;
        anyhow::ensure!(self.model.alive.get(), "Progress root has retired");
        Ok(())
    }
    pub fn bind(
        &self,
        ctx: &BuildContext,
        theme: &Theme,
        value: &StateCell<Option<f64>>,
        props: ProgressProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        let domain = (props.min, props.max);
        let formatter = super::format::Formatter::new(
            props.locale.clone(),
            props.format.clone(),
            props.formatter.clone(),
        );
        // Reject an already-used bad locale before replacing the accepted subscriptions.
        formatter.prepare(value.get_val())?;
        self.model.bindings.clear();
        let colors = self.model.theme.tokens.clone();
        self.model
            .bindings
            .watch(&theme.tokens, move |v| colors.set_if_changed(v));
        let motion = self.model.theme.motion.clone();
        self.model
            .bindings
            .watch(&theme.motion, move |value| motion.set_if_changed(value));
        let style = self.model.theme.style.clone();
        self.model
            .bindings
            .watch(&theme.style, move |v| style.set_if_changed(v));
        // Base keeps raw bounds for rendering. Native automation can represent only finite,
        // ordered ranges; omit that optional property without rejecting or rewriting the source.
        if let Ok(range) = SemanticNumericRange::new(domain.0, domain.1) {
            self.model.semantics.set_numeric_range(range);
        } else {
            self.model.semantics.clear_numeric_range();
        }
        match props.accessible_name {
            Some(name) => self.model.semantics.set_name(name.to_owned()),
            None => self.model.semantics.clear_name(),
        }
        let display = self.model.display.clone();
        let text = self.model.bindings.value([display.dependency()], move || {
            display.get_ref().value_text.clone()
        });
        self.model.semantics.set_value_text(&text);
        let model = Rc::downgrade(&self.model);
        let override_text = props.value_text.map(str::to_owned);
        self.model.bindings.watch(value, move |v| {
            if let Some(model) = model.upgrade() {
                model.publish(
                    v,
                    domain,
                    &formatter,
                    props.aria_formatter.as_ref(),
                    override_text.as_deref(),
                );
            }
        });
        Ok(())
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(error) = self.model.failure.borrow().as_ref() {
            return Err(anyhow::anyhow!(error.clone()).into());
        }
        self.flow.prepare(ctx)?;
        self.provider.prepare(ctx)
    }
}
struct Label {
    id: ElementId,
    model: RefCell<Weak<Model>>,
    pending: Cell<bool>,
}
pub(super) struct Reading {
    scope: scoped::Reading<Key>,
    pub display: State<Rc<ProgressDisplay>>,
    pub status: StateCell<ProgressStatus>,
    pub connected: Rc<Cell<bool>>,
    link: Bindings,
    connections: Bindings,
    label: Option<Rc<Label>>,
}
impl Reading {
    pub fn new(
        ctx: &mut BuildContext,
        owner: &impl Widget,
        is_label: bool,
    ) -> gfx_ui::errors::Result<Self> {
        let scope: scoped::Reading<Key> = scoped::Reading::new(ctx, owner)?;
        let models = ctx.window_shared(Models::default);
        let display = State::new(Rc::new(ProgressDisplay::default()));
        let status = StateCell::new(ProgressStatus::Indeterminate);
        let link = Bindings::default();
        link.attach(ctx, owner.id())?;
        let connections = Bindings::default();
        connections.attach(ctx, owner.id())?;
        let connected = Rc::new(Cell::new(false));
        let ready = connected.clone();
        let binding = connections.clone();
        link.on_retire(move || binding.clear());
        let output = display.clone();
        let output_status = status.clone();
        let label = is_label.then(|| {
            Rc::new(Label {
                id: owner.id(),
                model: RefCell::new(Weak::new()),
                pending: Cell::new(false),
            })
        });
        let pending_label = label.clone();
        let reconnect = connections.clone();
        link.watch(&scope.value(), move |key| {
            reconnect.clear();
            ready.set(false);
            let model = key
                .0
                .and_then(|id| models.upgrade()?.0.borrow().get(&id)?.upgrade())
                .filter(|m| m.alive.get());
            if let Some(label) = &pending_label {
                *label.model.borrow_mut() = model.as_ref().map_or_else(Weak::new, Rc::downgrade);
                label.pending.set(model.is_some());
            }
            let Some(model) = model else {
                batch(|| {
                    output_status.set_if_changed(ProgressStatus::Indeterminate);
                    output.set_if_changed(Rc::new(ProgressDisplay::default()));
                });
                return;
            };
            let source = model.display.clone();
            let input = source.clone();
            let output = output.clone();
            let output_status = output_status.clone();
            let ready = ready.clone();
            let active = Rc::new(Cell::new(true));
            let live = active.clone();
            let deliver = Rc::new(move || {
                if active.get() {
                    let next = input.get_ref().clone();
                    let first = !ready.replace(true);
                    batch(|| {
                        output_status.set_if_changed(next.reading.status);
                        // A real null root can equal the disconnected placeholder. Its first
                        // delivery must still mount dependent renderers exactly once.
                        if first {
                            output.set(next);
                        } else {
                            output.set_if_changed(next);
                        }
                    });
                }
            });
            let next = deliver.clone();
            let watch = source.watch(move || next());
            reconnect.on_retire(move || {
                live.set(false);
                drop(watch);
            });
            deliver();
        });
        Ok(Self {
            scope,
            display,
            status,
            connected,
            link,
            connections,
            label,
        })
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.scope.validate(ctx)
    }
    pub fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.scope.prepare(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.refresh(ctx)?;
        if self.scope.value().get_val().0.is_none() {
            return Err(anyhow::anyhow!("Progress parts must be nested in a Progress root").into());
        }
        // Registration follows native child preparation, not HashMap notification order.
        // Root value changes and keyed sibling reorders do not rerun the mount effect.
        if let Some(label) = &self.label
            && label.pending.replace(false)
            && let Some(model) = label.model.borrow().upgrade().filter(|m| m.alive.get())
        {
            model.label.set(Some(label.id));
            let model = Rc::downgrade(&model);
            self.connections.on_retire(move || {
                if let Some(model) = model.upgrade().filter(|m| m.alive.get()) {
                    // Base clears the registered id when any mounted Label's effect retires.
                    model.label.set(None);
                }
            });
        }
        Ok(())
    }
}
impl Drop for Reading {
    fn drop(&mut self) {
        self.link.clear();
    }
}
