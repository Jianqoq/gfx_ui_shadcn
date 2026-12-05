//! One live binding per physical native control, including explicit external form owners.
pub(super) mod button;
mod implicit;
use super::*;
use gfx_ui::layout::LayoutTreeScope;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Weak,
};
#[derive(Default)]
struct Registry {
    controls: RefCell<HashMap<ElementId, Weak<Entry>>>,
    forms: RefCell<HashMap<ElementId, Weak<Model>>>,
    implicit_inputs: RefCell<HashMap<ElementId, Weak<implicit::Input>>>,
    buttons: RefCell<HashMap<ElementId, Weak<button::FormButton>>>,
}

impl Registry {
    fn source_form(
        &self,
        ctx: &BuildContext,
        ancestry: &crate::data::Reading,
        id: ElementId,
    ) -> anyhow::Result<Option<FormContext>> {
        let forms = self.forms.borrow();
        Ok(ancestry
            .source_ancestors(ctx, id)?
            .find_map(|id| forms.get(&id).cloned())
            .map(FormContext))
    }

    fn control(&self, id: ElementId) -> Option<Rc<Entry>> {
        self.controls
            .borrow()
            .get(&id)
            .and_then(Weak::upgrade)
            .filter(|entry| entry.alive.get())
    }
}
struct Entry {
    alive: Cell<bool>,
    id: ElementId,
    name: Option<String>,
    form: Weak<Model>,
    registry: Weak<Registry>,
    control: RefCell<Option<Control>>,
}
impl Entry {
    fn retire(&self) {
        if !self.alive.replace(false) {
            return;
        }
        self.control.borrow_mut().take();
        if let Some(form) = self.form.upgrade() {
            let same = form
                .fields
                .borrow()
                .get(&self.id)
                .is_some_and(|e| std::ptr::eq(e.as_ref(), self));
            if same {
                form.fields.borrow_mut().remove(&self.id);
                form.changed();
            }
        }
        if let Some(registry) = self.registry.upgrade() {
            let same = registry
                .controls
                .borrow()
                .get(&self.id)
                .and_then(Weak::upgrade)
                .is_some_and(|e| std::ptr::eq(e.as_ref(), self));
            if same {
                registry.controls.borrow_mut().remove(&self.id);
            }
        }
    }
}
struct Lease(Rc<Entry>);
impl Drop for Lease {
    fn drop(&mut self) {
        self.0.retire();
    }
}
pub(super) enum Implicit {
    Activate(ElementId),
    ActivateSubmitter(ElementId),
    Submit,
    None,
}
#[derive(Clone, Copy)]
pub(super) struct InvalidField {
    pub focus: Option<ElementId>,
    pub logical: bool,
}

type Order = Vec<Weak<Entry>>;
pub(super) struct Model {
    alive: Cell<bool>,
    owner: ElementId,
    scope: LayoutTreeScope,
    registry: Weak<Registry>,
    fields: RefCell<HashMap<ElementId, Rc<Entry>>>,
    revision: Cell<u64>,
    order: RefCell<Order>,
    prepared: Cell<Option<(u64, u64)>>,
    configuration: RefCell<(FormProps, FormEvents)>,
    pub(super) submit_attempted: Cell<bool>,
    pub(super) submitted: Cell<bool>,
}
impl Model {
    pub fn new(ctx: &mut BuildContext, owner: ElementId) -> Rc<Self> {
        let registry = ctx.window_shared(Registry::default);
        let this = Rc::new(Self {
            alive: Cell::new(true),
            owner,
            scope: ctx.tree.scope().clone(),
            registry: registry.clone(),
            fields: RefCell::default(),
            revision: Cell::new(0),
            order: RefCell::default(),
            prepared: Cell::new(None),
            configuration: RefCell::new((FormProps::default(), FormEvents::default())),
            submit_attempted: Cell::default(),
            submitted: Cell::default(),
        });
        registry
            .upgrade()
            .unwrap()
            .forms
            .borrow_mut()
            .insert(owner, Rc::downgrade(&this));
        this
    }
    pub fn alive(&self) -> bool {
        self.alive.get()
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.alive() && ctx.tree.has_node(self.owner),
            "Form has retired"
        );
        anyhow::ensure!(
            &self.scope == ctx.tree.scope(),
            "Form belongs to another window"
        );
        Ok(())
    }
    fn changed(&self) {
        self.revision.set(self.revision.get().wrapping_add(1));
        self.prepared.set(None);
    }
    pub fn configure(&self, props: FormProps, events: FormEvents) {
        self.configuration.replace((props, events));
    }
    pub fn configuration(&self) -> (FormProps, FormEvents) {
        self.configuration.borrow().clone()
    }
    pub fn bind(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        id: ElementId,
        props: FieldProps<'_>,
        control: Control,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        anyhow::ensure!(
            &control.scope == ctx.tree.scope(),
            "Form control belongs to another window"
        );
        let entry = Rc::new(Entry {
            alive: Cell::new(true),
            id,
            name: props.name.map(str::to_owned),
            form: Rc::downgrade(self),
            registry: self.registry.clone(),
            control: RefCell::new(Some(control)),
        });
        // Authorize candidate ownership before changing any committed binding. A failed candidate
        // cannot attach cleanup to, or steal a binding from, a committed control.
        let lease = Lease(entry.clone());
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        let registry = self
            .registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Form window has retired"))?;
        let previous = registry.controls.borrow().get(&id).and_then(Weak::upgrade);
        if let Some(previous) = previous {
            previous.retire();
        }
        registry
            .controls
            .borrow_mut()
            .insert(id, Rc::downgrade(&entry));
        self.fields.borrow_mut().insert(id, entry);
        self.changed();
        Ok(())
    }
    fn visit_order<B>(
        &self,
        ctx: &BuildContext,
        mut visit: impl FnMut(ElementId) -> std::ops::ControlFlow<B>,
    ) -> anyhow::Result<Option<B>> {
        let root = ctx.tree.node(self.owner)?.ancestors().last().unwrap().id();
        let mut stack = vec![root];
        while let Some(id) = stack.pop() {
            if let std::ops::ControlFlow::Break(value) = visit(id) {
                return Ok(Some(value));
            }
            stack.extend(ctx.tree.children(id)?.into_iter().rev());
        }
        Ok(None)
    }

    fn ordered(&self, ctx: &BuildContext) -> anyhow::Result<Vec<Rc<Entry>>> {
        self.validate(ctx)?;
        let key = (ctx.tree.structure_generation(), self.revision.get());
        if self.prepared.get() != Some(key) {
            let fields = self.fields.borrow();
            let mut order = Vec::new();
            self.visit_order(ctx, |id| {
                if let Some(entry) = fields.get(&id).filter(|entry| entry.alive.get()) {
                    order.push(Rc::downgrade(entry));
                }
                std::ops::ControlFlow::<()>::Continue(())
            })?;
            drop(fields);
            self.order.replace(order);
            self.prepared.set(Some(key));
        }
        Ok(self
            .order
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|e| e.alive.get())
            .collect())
    }
    fn validators(
        &self,
        ctx: &BuildContext,
    ) -> anyhow::Result<Vec<(Rc<Entry>, validation::Registration)>> {
        Ok(self
            .ordered(ctx)?
            .into_iter()
            .filter_map(|field| {
                let control = field.control.borrow();
                let registration = control.as_ref()?.validation.clone()?;
                Some((field.clone(), registration))
            })
            .collect())
    }

    pub fn field_values(&self, ctx: &BuildContext) -> anyhow::Result<FormFieldValues> {
        let mut values = FormFieldValues::default();
        for (field, registration) in self.validators(ctx)? {
            if let Some((Some(name), value)) = (registration.value)(field.name.as_deref())
                && !name.is_empty()
            {
                values.insert(name, value);
            }
        }
        Ok(values)
    }

    pub fn commit_validation(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.submit_attempted.set(true);
        let registrations = self.validators(ctx)?;
        let values = self.field_values(ctx)?;
        for (owner, registration) in registrations {
            if owner.alive.get() && (registration.value)(owner.name.as_deref()).is_some() {
                (registration.commit)(ctx, &values)?;
            }
            anyhow::ensure!(self.alive(), "Form retired while validating fields");
        }
        Ok(())
    }

    pub fn collect(&self, ctx: &BuildContext) -> anyhow::Result<(FormData, Option<InvalidField>)> {
        self.collect_constraints(ctx, None, false)
    }

    pub(super) fn collect_with(
        &self,
        ctx: &BuildContext,
        submitter: Option<&button::Submitter>,
    ) -> anyhow::Result<(FormData, Option<InvalidField>)> {
        self.collect_constraints(ctx, submitter, true)
    }

    fn collect_constraints(
        &self,
        ctx: &BuildContext,
        submitter: Option<&button::Submitter>,
        submitting: bool,
    ) -> anyhow::Result<(FormData, Option<InvalidField>)> {
        let extra =
            submitter.and_then(|button| button.entry.as_ref().map(|entry| (button.id, entry)));
        for _ in 0..64 {
            let order = self.ordered(ctx)?;
            let revision = self.revision.get();
            let mut entries = Vec::new();
            let mut invalid = None;
            let mut extra_index = None;
            let mut preceding_fields = 0;
            if let Some((id, _)) = extra {
                self.visit_order(ctx, |node| {
                    if node == id {
                        return std::ops::ControlFlow::Break(());
                    }
                    if order
                        .get(preceding_fields)
                        .is_some_and(|field| field.id == node)
                    {
                        preceding_fields += 1;
                    }
                    std::ops::ControlFlow::Continue(())
                })?;
            }
            for (index, field) in order.into_iter().enumerate() {
                if extra.is_some() && index == preceding_fields {
                    extra_index = Some(entries.len());
                }
                if !field.alive.get() {
                    continue;
                }
                let control = field.control.borrow().clone();
                let Some(control) = control else {
                    continue;
                };
                let snapshot = (control.read)(field.name.as_deref())?;
                if !self.alive() {
                    anyhow::bail!("Form retired while reading controls");
                }
                if revision != self.revision.get() {
                    break;
                }
                // Base Form consults its last logical field validity during submit. While
                // a Promise is pending, raw checkbox constraints still exist but must not
                // independently block the logical field. Physical checks still see them.
                if invalid.is_none() {
                    let submission = control
                        .validation
                        .as_ref()
                        .and_then(|v| v.submission.as_ref());
                    let settled = if submitting {
                        submission.and_then(|read| read())
                    } else {
                        None
                    };
                    let (failed, logical) = if let Some(error) = settled {
                        (error.is_some(), true)
                    } else {
                        (
                            snapshot.error.is_some()
                                && !(submitting && self.owns_logical_validation(&control)),
                            control.validation.is_some() && submission.is_none(),
                        )
                    };
                    if failed {
                        invalid = Some(InvalidField {
                            focus: snapshot.focus_target,
                            logical,
                        });
                    }
                }
                entries.extend(snapshot.entries);
            }
            if revision == self.revision.get() {
                if let Some((_, entry)) = extra {
                    entries.insert(extra_index.unwrap_or(entries.len()), entry.clone());
                }
                return Ok((FormData { entries }, invalid));
            }
        }
        anyhow::bail!("Form controls did not stabilize")
    }
    fn owns_logical_validation(&self, control: &Control) -> bool {
        let Some(owner) = control.logical_owner.as_ref().and_then(|get| get()) else {
            return false;
        };
        self.fields.borrow().get(&owner).is_some_and(|field| {
            field.alive.get()
                && field
                    .control
                    .borrow()
                    .as_ref()
                    .is_some_and(|control| control.validation.is_some())
        })
    }

    pub fn default_submitter(&self, ctx: &BuildContext) -> anyhow::Result<Implicit> {
        let configuration = self.configuration();
        if let Some(id) = configuration.0.default_submitter
            && ctx.tree.has_node(id)
        {
            // A disabled default button suppresses implicit submission; do not fall through.
            return Ok(Implicit::Activate(id));
        }
        if let Some(id) = button::first_submitter(self, ctx)? {
            return Ok(Implicit::ActivateSubmitter(id));
        }
        Ok(Implicit::None)
    }

    pub fn implicit_action(&self, ctx: &BuildContext) -> anyhow::Result<Implicit> {
        let default = self.default_submitter(ctx)?;
        if !matches!(default, Implicit::None) {
            return Ok(default);
        }
        Ok(if self.implicit_blockers(ctx)? > 1 {
            Implicit::None
        } else {
            Implicit::Submit
        })
    }

    pub(super) fn implicit_blockers(&self, ctx: &BuildContext) -> anyhow::Result<usize> {
        let registered = self
            .ordered(ctx)?
            .into_iter()
            .filter(|entry| {
                entry
                    .control
                    .borrow()
                    .as_ref()
                    .is_some_and(|control| control.blocker)
            })
            .count();
        Ok(registered + implicit::additional_blockers(self, ctx)?)
    }
    pub fn reset(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        for field in self.ordered(ctx)? {
            if !field.alive.get() {
                continue;
            }
            let control = field.control.borrow().clone();
            if let Some(reset) = control.and_then(|c| c.reset) {
                reset()?;
            }
            anyhow::ensure!(self.alive(), "Form retired while resetting controls");
        }
        Ok(())
    }
    pub fn retire(&self) {
        if !self.alive.replace(false) {
            return;
        }
        let fields = self.fields.borrow().values().cloned().collect::<Vec<_>>();
        for field in fields {
            field.retire();
        }
        if let Some(registry) = self.registry.upgrade() {
            registry.forms.borrow_mut().remove(&self.owner);
        }
        self.order.borrow_mut().clear();
        self.configuration
            .replace((FormProps::default(), FormEvents::default()));
    }
}
/// A live control may be rebound to a different form while keeping its native identity.
pub(crate) struct ControlOwner {
    registry: Weak<Registry>,
    id: ElementId,
}

impl ControlOwner {
    pub fn new(ctx: &mut BuildContext, id: ElementId) -> Self {
        Self {
            registry: ctx.window_shared(Registry::default),
            id,
        }
    }

    pub(crate) fn form(&self) -> Option<FormContext> {
        let entry = self.registry.upgrade()?.control(self.id)?;
        Some(FormContext(entry.form.clone()))
    }

    /// An explicit request submits the associated form directly and returns any validation focus.
    pub fn request_submit(&self, ctx: &BuildContext) -> anyhow::Result<Option<ElementId>> {
        let Some(form) = self.form() else {
            return Ok(None);
        };
        form.submit_in(ctx).map(|(_, focus)| focus)
    }
}

pub(super) fn registered_owner(
    ctx: &mut BuildContext,
    id: ElementId,
) -> anyhow::Result<Option<FormContext>> {
    let owner = ControlOwner::new(ctx, id);
    if let Some(form) = owner.form() {
        return Ok(Some(form));
    }
    let Some(registry) = owner.registry.upgrade() else {
        return Ok(None);
    };
    let input = registry
        .implicit_inputs
        .borrow()
        .get(&id)
        .and_then(Weak::upgrade);
    Ok(match input {
        Some(input) => input.form(ctx, &registry)?,
        None => None,
    })
}

pub(super) fn checkable_owner(
    ctx: &mut BuildContext,
    id: ElementId,
) -> anyhow::Result<Option<FormContext>> {
    let owner = ControlOwner::new(ctx, id);
    if let Some(form) = owner.form() {
        return Ok(Some(form));
    }
    let Some(registry) = owner.registry.upgrade() else {
        return Ok(None);
    };
    let ancestry = crate::data::Reading::new(ctx, Weak::new());
    registry.source_form(ctx, &ancestry, id)
}
