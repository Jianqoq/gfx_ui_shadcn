//! Native equivalents of unnamed text inputs that take part in implicit submission.
use super::*;

pub(super) struct Input {
    id: ElementId,
    root: ElementId,
    ancestry: crate::data::Reading,
    present: Box<dyn Fn() -> bool>,
}

impl Input {
    pub(super) fn form(
        &self,
        ctx: &BuildContext,
        registry: &Registry,
    ) -> anyhow::Result<Option<FormContext>> {
        if !(self.present)() || !ctx.tree.has_node(self.id) {
            return Ok(None);
        }
        if let Some(binding) = registry.control(self.root)
            && binding
                .control
                .borrow()
                .as_ref()
                .is_some_and(|control| control.explicit_editor_owner)
        {
            return Ok(Some(FormContext(binding.form.clone())));
        }
        let forms = registry.forms.borrow();
        // A source Portal moves the editor outside its logical form. A real form
        // inside that portal can still own it when there is no explicit association.
        Ok(self
            .ancestry
            .source_ancestors(ctx, self.id)?
            .find_map(|id| forms.get(&id).cloned())
            .map(FormContext))
    }
}

pub(crate) struct InputLease {
    registry: Weak<Registry>,
    input: Rc<Input>,
}

impl Drop for InputLease {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            let mut inputs = registry.implicit_inputs.borrow_mut();
            if inputs
                .get(&self.input.id)
                .is_some_and(|input| input.ptr_eq(&Rc::downgrade(&self.input)))
            {
                inputs.remove(&self.input.id);
            }
        }
    }
}

impl ControlOwner {
    pub fn mount_implicit_input(
        &self,
        ctx: &mut BuildContext,
        id: ElementId,
        redraw: Weak<Cell<bool>>,
        present: impl Fn() -> bool + 'static,
    ) -> anyhow::Result<InputLease> {
        ctx.validate_owner(id)?;
        let registry = self
            .registry
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Form window has retired"))?;
        let input = Rc::new(Input {
            id,
            root: self.id,
            ancestry: crate::data::Reading::new(ctx, redraw),
            present: Box::new(present),
        });
        registry
            .implicit_inputs
            .borrow_mut()
            .insert(id, Rc::downgrade(&input));
        Ok(InputLease {
            registry: self.registry.clone(),
            input,
        })
    }
}

pub(super) fn additional_blockers(form: &Model, ctx: &BuildContext) -> anyhow::Result<usize> {
    let Some(registry) = form.registry.upgrade() else {
        return Ok(0);
    };
    let inputs = registry.implicit_inputs.borrow();
    let mut count = 0;
    for input in inputs.values().filter_map(Weak::upgrade) {
        if registry.control(input.id).is_none()
            && input
                .form(ctx, &registry)?
                .is_some_and(|owner| std::ptr::eq(owner.0.as_ptr(), form))
        {
            count += 1;
        }
    }
    Ok(count)
}
