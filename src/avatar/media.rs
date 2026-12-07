//! Image effects and fallback deadlines are owner-scoped and independent of paint/resize.
use super::{
    AvatarContext, AvatarImageEvents, AvatarImageSource, AvatarImageState, ImageLoadingStatus,
};
use crate::{bindings::Bindings, owner::Owner};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, FrameCallbackTrigger, Widget},
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::{Duration, Instant},
};
#[derive(Clone)]
pub(super) struct Image(Rc<ImageInner>);
struct ImageInner {
    owner: Owner,
    bindings: Bindings,
    context: RefCell<Option<AvatarContext>>,
    input: RefCell<Option<State<AvatarImageSource>>>,
    events: RefCell<AvatarImageEvents>,
    generation: Cell<u64>,
    seen: Cell<Option<u64>>,
    provider_needs_status: Cell<bool>,
    pub status: StateCell<ImageLoadingStatus>,
    pub brush: State<Brush>,
    pub dimensions: StateCell<(u32, u32)>,
    redraw: Rc<Cell<bool>>,
}
// Whole-window destruction drops hooks without invoking them. Release application-owned
// captures and inputs through the same scope lease as an ordinary node unmount.
struct ImageLease(Weak<ImageInner>);
impl Drop for ImageLease {
    fn drop(&mut self) {
        if let Some(inner) = self.0.upgrade() {
            inner.generation.set(inner.generation.get().wrapping_add(1));
            let input = inner.input.borrow_mut().take();
            let events = inner.events.borrow_mut().on_loading_status_change.take();
            let context = inner.context.borrow_mut().take();
            drop(input);
            drop(events);
            inner.brush.set(Brush::Solid(Color::TRANSPARENT));
            inner.status.set_if_changed(ImageLoadingStatus::Idle);
            if let Some(context) = context {
                context.publish(ImageLoadingStatus::Idle);
            }
        }
    }
}
impl Image {
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.0.owner.validate(ctx)
    }

    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, owner.id())?;
        let value = Self(Rc::new(ImageInner {
            owner: Owner::new(ctx, owner, "AvatarImage")?,
            bindings,
            context: RefCell::new(None),
            input: RefCell::new(None),
            events: RefCell::new(AvatarImageEvents::default()),
            generation: Cell::new(0),
            seen: Cell::new(None),
            provider_needs_status: Cell::new(false),
            status: StateCell::new(ImageLoadingStatus::Idle),
            brush: State::new(Brush::Solid(Color::TRANSPARENT)),
            dimensions: StateCell::new((1, 1)),
            redraw: owner.get_base().get_redraw_signal(),
        }));
        let lease = ImageLease(Rc::downgrade(&value.0));
        ctx.on_unmount(owner.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(value)
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        context: &AvatarContext,
        state: &AvatarImageState,
        events: AvatarImageEvents,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        context.validate(ctx)?;
        self.0.bindings.clear();
        self.0
            .generation
            .set(self.0.generation.get().wrapping_add(1));
        self.0.seen.set(None);
        let old = self.0.context.replace(Some(context.clone()));
        self.0.input.replace(Some(state.source.clone()));
        self.0.events.replace(events);
        let redraw = self.0.redraw.clone();
        let watch = state.source.watch(move || redraw.set(true));
        self.0.bindings.on_retire(move || drop(watch));
        self.0.redraw.set(true);
        if old.as_ref().is_none_or(|old| !old.same(context)) {
            self.0.provider_needs_status.set(true);
            if let Some(old) = old {
                old.publish(ImageLoadingStatus::Idle);
            }
        }
        Ok(())
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        let Some(input) = self.0.input.borrow().clone() else {
            return Ok(());
        };
        let revision = input.revision();
        if self.0.seen.get() == Some(revision) {
            return Ok(());
        }
        self.0.seen.set(Some(revision));
        let generation = self.0.generation.get();
        let context = self
            .0
            .context
            .borrow()
            .clone()
            .expect("configured image context");
        let (status, brush, dimensions) = match input.get_ref().clone() {
            AvatarImageSource::Missing | AvatarImageSource::Error => {
                (ImageLoadingStatus::Error, None, None)
            }
            AvatarImageSource::Loading => (ImageLoadingStatus::Loading, None, None),
            AvatarImageSource::Ready(brush) => match brush.dimensions() {
                Ok(size) => (ImageLoadingStatus::Loaded, Some(brush), Some(size)),
                Err(_) => (ImageLoadingStatus::Error, None, None),
            },
        };
        self.0
            .brush
            .set(brush.map_or(Brush::Solid(Color::TRANSPARENT), Brush::Image));
        if let Some(size) = dimensions {
            self.0.dimensions.set_if_changed(size);
        }
        let changed = self.0.status.get_val() != status;
        self.0.status.set_if_changed(status);
        if changed {
            let callback = self.0.events.borrow().on_loading_status_change.clone();
            if let Some(callback) = callback {
                callback(status)?;
            }
        }
        // A callback may replace the configuration or retire the owner. The initial status
        // of a replacement provider is independent of the retained image's callback history.
        if self.0.generation.get() == generation
            && (self.0.provider_needs_status.replace(false) || changed)
        {
            context.publish(status);
        }
        Ok(())
    }
    pub fn status(&self) -> ImageLoadingStatus {
        self.0.status.get_val()
    }
    pub fn brush(&self) -> State<Brush> {
        self.0.brush.clone()
    }
    pub fn dimensions(&self) -> StateCell<(u32, u32)> {
        self.0.dimensions.clone()
    }
}
pub(super) struct Delay {
    timer: FrameCallbackTrigger,
    passed: StateCell<bool>,
    value: Cell<Option<Option<Duration>>>,
}
impl Delay {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let passed = StateCell::new(false);
        let state = passed.clone();
        let redraw = owner.get_base().get_redraw_signal();
        let timer = ctx.frame_callback(owner.id(), move || {
            state.set_if_changed(true);
            redraw.set(true);
            Ok(())
        })?;
        Ok(Self {
            timer,
            passed,
            value: Cell::new(None),
        })
    }
    pub fn validate(value: Option<Duration>) -> anyhow::Result<()> {
        anyhow::ensure!(
            value.is_none_or(|value| Instant::now().checked_add(value).is_some()),
            "Avatar fallback delay exceeds the native clock range"
        );
        Ok(())
    }
    pub fn configure(&self, value: Option<Duration>) -> anyhow::Result<()> {
        Self::validate(value)?;
        if self.value.get() == Some(value) {
            return Ok(());
        }
        self.timer.cancel();
        self.value.set(Some(value));
        if let Some(delay) = value {
            if !self.passed.get_val() {
                anyhow::ensure!(
                    self.timer.request_after(delay),
                    "Avatar fallback deadline has retired"
                );
            }
        } else {
            self.passed.set_if_changed(true);
        }
        Ok(())
    }
    pub fn cancel_superseded(&self, value: Option<Duration>) {
        // Frame callbacks can run before preparation reads the updated delay. Invalidate
        // the reservation at publication, including one copied into the current frame.
        if self.value.get().is_some_and(|applied| applied != value)
            && Self::validate(value).is_ok()
            && self.timer.cancel()
        {
            self.value.set(None);
        }
    }
    pub fn ready(&self) -> bool {
        self.passed.get_val()
    }
}
