//! Owner-scoped debounce and validation tasks use the renderer's deadline and resource facilities.
use crate::form::FormFieldValues;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    ids::ElementId,
    resource::{AsyncResource, CancellationToken, ResourceCompletion, ResourceState},
    utils::async_executor::AsyncExecutor,
};
use std::{
    borrow::Borrow,
    cell::{Cell, RefCell},
    future::Future,
    pin::Pin,
    rc::Rc,
    time::{Duration, Instant},
};

type Outcome = Option<Vec<String>>;
type ValidationFuture = Pin<Box<dyn Future<Output = anyhow::Result<Outcome>> + Send>>;
type Validator<T> = Rc<dyn Fn(&T, &FormFieldValues, CancellationToken) -> ValidationFuture>;

/// Payload of checkbox field validation on the native application bus.
pub struct CheckboxValidationOutcome(pub(super) Outcome);

/// Route this typed application message to the matching live checkbox field context.
pub type CheckboxValidationCompletion = ResourceCompletion<CheckboxValidationOutcome>;

/// Starts a validation future from UI-owned data. Copy any values the future needs
/// before returning it. Replacing the validation or retiring the field cancels the token.
pub struct CheckboxFieldAsyncValidator<T: ?Sized> {
    executor: AsyncExecutor,
    validate: Validator<T>,
}

impl<T: ?Sized> Clone for CheckboxFieldAsyncValidator<T> {
    fn clone(&self) -> Self {
        Self {
            executor: self.executor.clone(),
            validate: self.validate.clone(),
        }
    }
}

impl<T: ?Sized> CheckboxFieldAsyncValidator<T> {
    pub fn new<F>(
        executor: &AsyncExecutor,
        validate: impl Fn(&T, &FormFieldValues, CancellationToken) -> F + 'static,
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
                .has_type::<CheckboxValidationCompletion>(),
            "Register CheckboxValidationCompletion with AppRunner::on_message"
        );
        anyhow::ensure!(
            !self.executor.global_cancel_token().is_cancelled(),
            "Checkbox field validation executor has retired"
        );
        Ok(())
    }
}

pub struct CheckboxFieldValidationPolicy<T: ?Sized> {
    /// Trailing delay for change validation. Explicit validation, blur and submit commit directly.
    pub debounce: Duration,
    /// Validate asynchronously using the application message bus.
    pub asynchronous: Option<CheckboxFieldAsyncValidator<T>>,
}

impl<T: ?Sized> Clone for CheckboxFieldValidationPolicy<T> {
    fn clone(&self) -> Self {
        Self {
            debounce: self.debounce,
            asynchronous: self.asynchronous.clone(),
        }
    }
}

impl<T: ?Sized> Default for CheckboxFieldValidationPolicy<T> {
    fn default() -> Self {
        Self {
            debounce: Duration::ZERO,
            asynchronous: None,
        }
    }
}

impl<T: ?Sized> CheckboxFieldValidationPolicy<T> {
    pub(super) fn check(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            Instant::now().checked_add(self.debounce).is_some(),
            "Checkbox field validation delay exceeds the native clock range"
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
    resource: AsyncResource<CheckboxValidationOutcome>,
}

impl Task {
    pub fn install_timer(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        on_deadline: impl Fn() + 'static,
    ) -> anyhow::Result<()> {
        if self.timer.borrow().is_none() {
            let timer = ctx.frame_callback(owner, move || {
                on_deadline();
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
            "Checkbox field validation deadline could not be scheduled"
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

    pub fn start<V: Borrow<T> + 'static, T: ?Sized + 'static>(
        &self,
        validator: &CheckboxFieldAsyncValidator<T>,
        selection: V,
        fields: FormFieldValues,
        commit: Commit,
    ) -> anyhow::Result<()> {
        let callback = validator.validate.clone();
        // The UI-thread factory can reconfigure or retire the field synchronously. Publish
        // its ownership before AsyncResource invokes it so that reentrant cancellation wins.
        self.active.set(Some(commit));
        let result = self.resource.load(&validator.executor, move |cancel| {
            let result = callback(selection.borrow(), &fields, cancel);
            async move { result.await.map(CheckboxValidationOutcome) }
        });
        if result.is_err() {
            self.cancel();
        }
        result
    }

    pub fn owns(&self, completion: &CheckboxValidationCompletion) -> bool {
        completion.belongs_to(&self.resource)
    }

    pub fn apply(&self, completion: CheckboxValidationCompletion) -> bool {
        self.resource.apply(completion)
    }

    pub fn take_result(&self) -> anyhow::Result<Option<(Commit, Rc<CheckboxValidationOutcome>)>> {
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
                "Checkbox field validation failed: {error:#}"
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
