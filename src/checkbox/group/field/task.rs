//! Owner-scoped debounce and validation tasks use the renderer's deadline and resource facilities.
use super::super::CheckboxGroupContext;
use crate::form::FormFieldValues;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    ids::ElementId,
    resource::{AsyncResource, CancellationToken, ResourceCompletion, ResourceState},
    utils::async_executor::AsyncExecutor,
};
use std::{
    cell::{Cell, RefCell},
    future::Future,
    pin::Pin,
    rc::Rc,
    time::{Duration, Instant},
};

type Outcome = Option<Vec<String>>;
type ValidationFuture = Pin<Box<dyn Future<Output = anyhow::Result<Outcome>> + Send>>;
type Validator = Rc<dyn Fn(&[String], &FormFieldValues, CancellationToken) -> ValidationFuture>;

/// Payload of the group-specific validation completion on the native application bus.
pub struct CheckboxGroupValidationOutcome(pub(super) Outcome);

/// Route this typed application message to the matching live checkbox field context.
pub type CheckboxGroupValidationCompletion = ResourceCompletion<CheckboxGroupValidationOutcome>;

/// Starts a validation future from UI-owned data. Copy any values the future needs
/// before returning it. Replacing the validation or retiring the group cancels the token.
#[derive(Clone)]
pub struct CheckboxGroupAsyncValidator {
    executor: AsyncExecutor,
    validate: Validator,
}

impl CheckboxGroupAsyncValidator {
    pub fn new<F>(
        executor: &AsyncExecutor,
        validate: impl Fn(&[String], &FormFieldValues, CancellationToken) -> F + 'static,
    ) -> Self
    where
        F: Future<Output = anyhow::Result<Outcome>> + Send + 'static,
    {
        Self {
            executor: executor.clone(),
            validate: Rc::new(move |selection, fields, cancel| {
                Box::pin(validate(selection, fields, cancel))
            }),
        }
    }

    fn check(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.executor
                .sender()
                .has_type::<CheckboxGroupValidationCompletion>(),
            "Register CheckboxGroupValidationCompletion with AppRunner::on_message"
        );
        anyhow::ensure!(
            !self.executor.global_cancel_token().is_cancelled(),
            "CheckboxGroup validation executor has retired"
        );
        Ok(())
    }
}

#[derive(Clone, Default)]
pub struct CheckboxGroupValidationPolicy {
    /// Trailing delay for change validation. Explicit validation, blur and submit commit directly.
    pub debounce: Duration,
    /// Validate asynchronously using the application message bus.
    pub asynchronous: Option<CheckboxGroupAsyncValidator>,
}

impl CheckboxGroupValidationPolicy {
    pub(super) fn check(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            Instant::now().checked_add(self.debounce).is_some(),
            "CheckboxGroup validation delay exceeds the native clock range"
        );
        if let Some(validator) = &self.asynchronous {
            validator.check()?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub(super) struct Commit {
    pub target: ElementId,
    pub revision: u64,
    pub valid: bool,
    pub on_change: bool,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Deadline {
    #[default]
    Idle,
    Waiting,
    Due,
}

#[derive(Default)]
pub(super) struct Task {
    timer: RefCell<Option<FrameCallbackTrigger>>,
    deadline: Cell<Deadline>,
    active: Cell<Option<Commit>>,
    resource: AsyncResource<CheckboxGroupValidationOutcome>,
}

impl Task {
    pub fn install_timer(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        group: CheckboxGroupContext,
    ) -> anyhow::Result<()> {
        if self.timer.borrow().is_none() {
            let timer = ctx.frame_callback(owner, move || {
                if let Some(model) = group.model() {
                    model.field().deadline_reached();
                }
                Ok(())
            })?;
            self.timer.replace(Some(timer));
        }
        Ok(())
    }

    pub fn defer(&self, duration: Duration) -> anyhow::Result<()> {
        // Invalidate an in-flight result on the edit itself, including the time before the
        // successor starts. The native deadline queue owns only the latest reservation.
        self.cancel();
        let armed = self
            .timer
            .borrow()
            .as_ref()
            .is_some_and(|timer| timer.request_after(duration));
        anyhow::ensure!(
            armed,
            "CheckboxGroup validation deadline could not be scheduled"
        );
        self.deadline.set(Deadline::Waiting);
        Ok(())
    }

    pub fn deadline_reached(&self) {
        if self.deadline.get() == Deadline::Waiting {
            self.deadline.set(Deadline::Due);
        }
    }

    pub fn due(&self) -> bool {
        self.deadline.get() == Deadline::Due
    }

    pub fn start(
        &self,
        validator: &CheckboxGroupAsyncValidator,
        selection: Vec<String>,
        fields: FormFieldValues,
        commit: Commit,
    ) -> anyhow::Result<()> {
        let callback = validator.validate.clone();
        // The UI-thread factory can reconfigure or retire the field synchronously. Publish
        // its ownership before AsyncResource invokes it so that reentrant cancellation wins.
        self.active.set(Some(commit));
        let result = self.resource.load(&validator.executor, move |cancel| {
            let result = callback(&selection, &fields, cancel);
            async move { result.await.map(CheckboxGroupValidationOutcome) }
        });
        if result.is_err() {
            self.cancel();
        }
        result
    }

    pub fn owns(&self, completion: &CheckboxGroupValidationCompletion) -> bool {
        completion.belongs_to(&self.resource)
    }

    pub fn apply(&self, completion: CheckboxGroupValidationCompletion) -> bool {
        self.resource.apply(completion)
    }

    pub fn take_result(
        &self,
    ) -> anyhow::Result<Option<(Commit, Rc<CheckboxGroupValidationOutcome>)>> {
        if self.active.get().is_none() {
            return Ok(None);
        }
        let state = self.resource.snapshot();
        if matches!(state, ResourceState::Loading { .. }) {
            return Ok(None);
        }
        let active = self.active.take();
        self.resource.clear();
        match state {
            ResourceState::Ready(value) => Ok(active.map(|active| (active, value))),
            ResourceState::Failed { error, .. } => Err(anyhow::anyhow!(
                "CheckboxGroup validation failed: {error:#}"
            )),
            ResourceState::Idle | ResourceState::Loading { .. } => Ok(None),
        }
    }

    pub fn cancel(&self) {
        if self.deadline.replace(Deadline::Idle) != Deadline::Idle
            && let Some(timer) = self.timer.borrow().as_ref()
        {
            timer.cancel();
        }
        if self.active.take().is_some() {
            self.resource.clear();
        }
    }
}

#[cfg(test)]
mod tests;
