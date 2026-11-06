//! One owner coordinates measured snaps, selectedness, plugins and native motion.
mod input;
mod motion;

use super::{
    CarouselBreakpoint, CarouselEvent, CarouselEvents, CarouselHandler, CarouselNodes,
    CarouselOptions, CarouselOrientation, CarouselProps, CarouselSnapshot, CarouselState,
    dynamics::{BASE_FRICTION, Drag, Response, Sample},
    geometry::{Geometry, Measurement},
};
use crate::{bindings::Bindings, direction::Direction, owner::Owner, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    errors::FrameErrorReporter,
    ids::ElementId,
    interaction::PointerObserver,
    lib::peniko::kurbo::Affine,
    motion::MotionPolicy,
    var::StateCell,
};
use motion::Playback;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

struct Config {
    state: CarouselState,
    props: CarouselProps,
    events: CarouselEvents,
    policy: StateCell<MotionPolicy>,
}

#[derive(Clone, Copy)]
pub(super) struct Content {
    pub viewport: ElementId,
    pub track: ElementId,
}

type Listener = (u64, CarouselEvent, CarouselHandler);

pub(super) struct Inner {
    owner: Owner,
    root: ElementId,
    live: Cell<bool>,
    config: RefCell<Option<Rc<Config>>>,
    options: Cell<CarouselOptions>,
    pub orientation: StateCell<CarouselOrientation>,
    pub direction: StateCell<Direction>,
    pub available: StateCell<(bool, bool)>,
    pub track: StateCell<Affine>,
    content: Cell<Option<Content>>,
    geometry: RefCell<Geometry>,
    remeasure: Cell<bool>,
    initialized: Cell<bool>,
    start_override: Cell<Option<isize>>,
    selected: Cell<usize>,
    previous: Cell<usize>,
    position: Cell<f64>,
    velocity: Cell<f64>,
    target: Cell<f64>,
    end: Cell<Option<f64>>,
    epoch: Cell<u64>,
    instant: Cell<bool>,
    item_transforms: RefCell<HashMap<ElementId, StateCell<Affine>>>,
    visible_slides: RefCell<Vec<usize>>,
    drag: Cell<Option<Drag>>,
    move_observer: RefCell<Option<PointerObserver>>,
    input_geometry: Cell<Option<(Affine, (f32, f32))>>,
    tab_from: Cell<Option<Option<ElementId>>>,
    playback: RefCell<Option<Playback>>,
    event_listeners: RefCell<Vec<Listener>>,
    next_listener: Cell<u64>,
    plugins: RefCell<Vec<Box<dyn FnOnce()>>>,
    error: FrameErrorReporter,
    redraw: Rc<Cell<bool>>,
}

#[derive(Clone)]
pub(super) struct Model(pub Rc<Inner>);

/// Weak native equivalent of the API delivered by setApi.
#[derive(Clone)]
pub struct CarouselApi(Weak<Inner>);

/// An event subscription retires when its handle is dropped or the carousel is destroyed.
pub struct CarouselSubscription {
    owner: Weak<Inner>,
    id: u64,
}
impl Drop for CarouselSubscription {
    fn drop(&mut self) {
        if let Some(owner) = self.owner.upgrade() {
            owner
                .event_listeners
                .borrow_mut()
                .retain(|(id, _, _)| *id != self.id);
        }
    }
}

impl CarouselApi {
    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|inner| inner.live.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Carousel has retired"))
    }
    pub fn snapshot(&self) -> anyhow::Result<CarouselSnapshot> {
        Ok(self.model()?.snapshot())
    }
    pub fn nodes(&self) -> anyhow::Result<CarouselNodes> {
        self.model()?.nodes()
    }
    pub fn scroll_previous(&self, jump: bool) -> anyhow::Result<bool> {
        self.model()?.step(false, jump)
    }
    pub fn scroll_next(&self, jump: bool) -> anyhow::Result<bool> {
        self.model()?.step(true, jump)
    }
    pub fn scroll_to(&self, index: isize, jump: bool) -> anyhow::Result<bool> {
        self.model()?.go(index, jump, 0)
    }
    pub fn re_init(&self) -> anyhow::Result<()> {
        self.model()?.request_measurement();
        Ok(())
    }
    pub fn destroy(&self) -> anyhow::Result<()> {
        if let Some(inner) = self.0.upgrade() {
            Model(inner).retire()?;
        }
        Ok(())
    }
    pub fn on(
        &self,
        event: CarouselEvent,
        handler: CarouselHandler,
    ) -> anyhow::Result<CarouselSubscription> {
        let model = self.model()?;
        let id = model.0.next_listener.get();
        model.0.next_listener.set(id.wrapping_add(1));
        model
            .0
            .event_listeners
            .borrow_mut()
            .push((id, event, handler));
        Ok(CarouselSubscription {
            owner: self.0.clone(),
            id,
        })
    }
}

struct Lease(Model);
impl Drop for Lease {
    fn drop(&mut self) {
        if let Err(error) = self.0.retire() {
            self.0.0.error.report(error);
        }
    }
}

impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let id = root.id();
        let model = Self(Rc::new(Inner {
            owner: Owner::new(ctx, root, "Carousel")?,
            root: id,
            live: Cell::new(true),
            config: RefCell::default(),
            options: Cell::default(),
            orientation: StateCell::default(),
            direction: StateCell::default(),
            available: StateCell::default(),
            track: StateCell::new(Affine::IDENTITY),
            content: Cell::default(),
            geometry: RefCell::default(),
            remeasure: Cell::new(true),
            initialized: Cell::default(),
            start_override: Cell::default(),
            selected: Cell::default(),
            previous: Cell::default(),
            position: Cell::default(),
            velocity: Cell::default(),
            target: Cell::default(),
            end: Cell::default(),
            epoch: Cell::default(),
            instant: Cell::default(),
            item_transforms: RefCell::default(),
            visible_slides: RefCell::default(),
            drag: Cell::default(),
            move_observer: RefCell::default(),
            input_geometry: Cell::default(),
            tab_from: Cell::default(),
            playback: RefCell::default(),
            event_listeners: RefCell::default(),
            next_listener: Cell::default(),
            plugins: RefCell::default(),
            error: ctx.error_reporter(),
            redraw: root.get_base().get_redraw_signal(),
        }));
        model
            .0
            .playback
            .replace(Some(Playback::new(ctx, id, model.api())));
        model.install_input(ctx)?;
        let lease = Lease(model.clone());
        ctx.on_unmount(id, move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }

    pub fn api(&self) -> CarouselApi {
        CarouselApi(Rc::downgrade(&self.0))
    }

    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.live.get(), "Carousel has retired");
        self.0.owner.validate(ctx)
    }

    pub fn configure(
        &self,
        ctx: &BuildContext,
        state: &CarouselState,
        theme: &Theme,
        props: CarouselProps,
        events: CarouselEvents,
        b: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        state.options.get_val().validate()?;
        for breakpoint in &props.breakpoints {
            breakpoint.options.validate()?;
            validate_breakpoint(*breakpoint)?;
        }
        b.clear();
        let config = Config {
            state: state.clone(),
            props,
            events,
            policy: theme.motion.clone(),
        };
        self.0.config.replace(Some(Rc::new(config)));
        let redraw = self.0.redraw.clone();
        b.watch(&state.orientation, move |_| redraw.set(true));
        let redraw = self.0.redraw.clone();
        b.watch(&state.options, move |_| redraw.set(true));
        let redraw = self.0.redraw.clone();
        b.watch(&theme.motion, move |_| redraw.set(true));
        self.request_measurement();
        self.prepare(ctx)?;
        Ok(())
    }

    pub fn prepare(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        if !self.0.live.get() {
            return Ok(());
        }
        let Some(config) = self.0.config.borrow().clone() else {
            return Ok(());
        };
        let instant = config
            .policy
            .get_val()
            .duration()
            .is_none_or(|duration| duration.is_zero());
        let mut options = config.state.options.get_val();
        if let Some((width, _)) = ctx.viewport_size() {
            for breakpoint in &config.props.breakpoints {
                if breakpoint.min_width.is_none_or(|min| width >= min)
                    && breakpoint.max_width.is_none_or(|max| width <= max)
                    && breakpoint
                        .reduced_motion
                        .is_none_or(|value| value == instant)
                {
                    options = breakpoint.options;
                }
            }
        }
        options.validate()?;
        let before = self.0.options.replace(options);
        let orientation = config.state.orientation.get_val();
        if before != options || self.0.orientation.get_val() != orientation {
            if before.start_index != options.start_index {
                self.0.start_override.set(Some(options.start_index));
            }
            self.0.orientation.set_if_changed(orientation);
            self.0.direction.set_if_changed(options.direction);
            self.0.remeasure.set(true);
        }
        if self.0.instant.replace(instant) != instant
            && instant
            && let Some(end) = self.0.end.get()
        {
            self.stop();
            self.publish_position(end, false)?;
            self.emit(CarouselEvent::Settle)?;
        }
        Ok(())
    }

    pub fn attach(&self, ctx: &BuildContext, content: Content, b: &Bindings) -> anyhow::Result<()> {
        self.validate(ctx)?;
        anyhow::ensure!(
            self.0
                .content
                .get()
                .is_none_or(|owner| owner.viewport == content.viewport
                    || !ctx.tree.has_node(owner.viewport)),
            "Carousel already owns a content viewport"
        );
        self.0.content.set(Some(content));
        self.request_measurement();
        let api = self.api();
        b.on_retire(move || {
            if let Ok(model) = api.model()
                && model
                    .0
                    .content
                    .get()
                    .is_some_and(|current| current.viewport == content.viewport)
            {
                model.0.content.set(None);
                model.stop();
                model.end_pointer();
                model.0.input_geometry.set(None);
                model.0.available.set_if_changed((false, false));
                model.0.geometry.take();
                model.0.remeasure.set(true);
            }
        });
        Ok(())
    }

    pub fn register_item(
        &self,
        ctx: &BuildContext,
        id: ElementId,
        matrix: StateCell<Affine>,
        b: &Bindings,
    ) -> anyhow::Result<()> {
        self.validate(ctx)?;
        self.0.item_transforms.borrow_mut().insert(id, matrix);
        let api = self.api();
        b.on_retire(move || {
            if let Ok(model) = api.model() {
                model.0.item_transforms.borrow_mut().remove(&id);
            }
        });
        Ok(())
    }

    pub fn request_measurement(&self) {
        self.0.remeasure.set(true);
        self.0.redraw.set(true);
    }

    pub fn is_initialized(&self) -> bool {
        self.0.initialized.get()
    }

    pub fn measure(&self, measurement: &Measurement) -> anyhow::Result<bool> {
        if !self.0.live.get() || self.0.config.borrow().is_none() {
            return Ok(false);
        }
        let options = self.0.options.get();
        let (changed_slides, resized, differs) = {
            let geometry = self.0.geometry.borrow();
            let old = &geometry.measurement;
            let changed_slides = old
                .slides
                .iter()
                .map(|slide| slide.id)
                .ne(measurement.slides.iter().map(|slide| slide.id));
            let resized = (old.track - measurement.track).abs() >= 0.5
                || (old.viewport_size - measurement.viewport_size).abs() >= 0.5
                || old
                    .slides
                    .iter()
                    .zip(&measurement.slides)
                    .any(|(a, b)| (a.size - b.size).abs() >= 0.5);
            (changed_slides, resized, old != measurement)
        };
        let forced = self.0.remeasure.replace(false);
        if !forced
            && (!differs
                || !(changed_slides && options.watch_slides || resized && options.watch_resize))
        {
            return Ok(false);
        }
        let first = !self.0.initialized.replace(true);
        let geometry = Geometry::new(measurement.clone(), options);
        let start = self.0.start_override.take().unwrap_or_else(|| {
            if first {
                options.start_index
            } else {
                self.0.selected.get() as isize
            }
        });
        let index = geometry.index(start);
        let position = if options.active {
            geometry.position(index)
        } else {
            0.0
        };
        self.stop();
        self.end_pointer();
        for transform in self.0.item_transforms.borrow().values() {
            transform.set_if_changed(Affine::IDENTITY);
        }
        self.0.geometry.replace(geometry);
        self.0.target.set(position);
        self.0.selected.set(index);
        self.0.previous.set(index);
        self.publish_available();
        self.publish_position(position, false)?;
        self.reload_plugins()?;
        if first {
            let callback = self
                .0
                .config
                .borrow()
                .as_ref()
                .and_then(|config| config.events.on_api.clone());
            if let Some(callback) = callback {
                callback(&self.api())?;
            }
            self.emit(CarouselEvent::Init)?;
        } else {
            self.emit(CarouselEvent::ReInit)?;
            if changed_slides && options.watch_slides {
                self.emit(CarouselEvent::SlidesChanged)?;
            }
            if resized && options.watch_resize {
                self.emit(CarouselEvent::Resize)?;
            }
        }
        Ok(true)
    }

    fn reload_plugins(&self) -> anyhow::Result<()> {
        self.clear_plugins();
        if !self.0.options.get().active {
            return Ok(());
        }
        let plugins = self
            .0
            .config
            .borrow()
            .as_ref()
            .map_or_else(Vec::new, |config| config.props.plugins.clone());
        let mut mounted: Vec<Box<dyn FnOnce()>> = Vec::with_capacity(plugins.len());
        let api = self.api();
        for plugin in plugins {
            match plugin.mount(&api) {
                Ok(cleanup) if self.0.live.get() => mounted.push(cleanup),
                Ok(cleanup) => {
                    cleanup();
                    break;
                }
                Err(error) => {
                    for cleanup in mounted.into_iter().rev() {
                        cleanup();
                    }
                    return Err(error);
                }
            }
        }
        if self.0.live.get() {
            self.0.plugins.replace(mounted);
        } else {
            for cleanup in mounted.into_iter().rev() {
                cleanup();
            }
        }
        Ok(())
    }

    fn clear_plugins(&self) {
        for cleanup in self.0.plugins.take().into_iter().rev() {
            cleanup();
        }
    }

    fn retire(&self) -> anyhow::Result<()> {
        if !self.0.live.replace(false) {
            return Ok(());
        }
        self.stop();
        self.end_pointer();
        self.clear_plugins();
        self.0.track.set_if_changed(Affine::IDENTITY);
        for transform in self.0.item_transforms.take().into_values() {
            transform.set_if_changed(Affine::IDENTITY);
        }
        self.0.available.set_if_changed((false, false));
        let result = self.emit(CarouselEvent::Destroy);
        self.0.event_listeners.take();
        self.0.config.take();
        result
    }

    pub fn selected(&self) -> usize {
        self.0.selected.get()
    }

    pub fn step(&self, next: bool, jump: bool) -> anyhow::Result<bool> {
        let direction = if next { -1 } else { 1 };
        let index = self.selected() as isize - direction;
        self.go(index, jump, direction as i8)
    }

    fn go(&self, index: isize, jump: bool, direction: i8) -> anyhow::Result<bool> {
        let options = self.0.options.get();
        if !self.0.live.get() || !options.active {
            return Ok(false);
        }
        let (index, target) = {
            let geometry = self.0.geometry.borrow();
            if geometry.snaps.is_empty() {
                return Ok(false);
            }
            let index = geometry.index(index);
            let current = self.0.target.get();
            let dir = if index == self.selected() {
                0
            } else {
                direction
            };
            (index, geometry.target(index, current, dir))
        };
        self.commit_target(
            index,
            Response {
                target,
                duration: if jump { 0.0 } else { options.duration },
                friction: BASE_FRICTION,
                dragging: false,
            },
        )
    }

    fn commit_target(&self, index: usize, response: Response) -> anyhow::Result<bool> {
        let previous = self.0.selected.replace(index);
        let changed = previous != index;
        if changed {
            self.0.previous.set(previous);
        }
        self.publish_available();
        let moved = self.drive(response)?;
        if changed && self.0.live.get() {
            self.emit(CarouselEvent::Select)?;
        }
        Ok(changed || moved)
    }

    fn publish_available(&self) {
        let index = self.selected() as isize;
        let bounds = self.0.geometry.borrow();
        let (prev, next) = (bounds.index(index - 1), bounds.index(index + 1));
        let active = self.0.options.get().active;
        self.0.available.set_if_changed((
            active && prev != index as usize,
            active && next != index as usize,
        ));
    }

    pub fn input_geometry(&self, inverse: Option<Affine>, size: (f32, f32)) {
        self.0
            .input_geometry
            .set(inverse.map(|inverse| (inverse, size)));
        if inverse.is_none() {
            self.end_pointer();
        }
    }

    fn publish_position(&self, value: f64, emit_scroll: bool) -> anyhow::Result<()> {
        let previous = self.0.position.replace(value);
        let options = self.0.options.get();
        let geometry = self.0.geometry.borrow();
        let wrapped = geometry.wrap(value);
        let transform = |offset: f64| {
            let offset = (offset * 100.0).round() / 100.0;
            match self.0.orientation.get_val() {
                CarouselOrientation::Horizontal => Affine::translate((offset * self.sign(), 0.0)),
                CarouselOrientation::Vertical => Affine::translate((0.0, offset)),
            }
        };
        self.0.track.set_if_changed(transform(wrapped));
        let items = self.0.item_transforms.borrow();
        for (index, offset) in geometry.offsets(wrapped) {
            let id = geometry.measurement.slides[index].id;
            if let Some(matrix) = items.get(&id) {
                matrix.set_if_changed(transform(offset));
            }
        }
        let visible = geometry.slides_in_view(value, options.in_view_threshold);
        drop(items);
        drop(geometry);
        let changed = *self.0.visible_slides.borrow() != visible;
        if changed {
            self.0.visible_slides.replace(visible);
        }
        self.0.redraw.set(true);
        if emit_scroll && value != previous {
            self.emit(CarouselEvent::Scroll)?;
        }
        if changed && self.0.live.get() {
            self.emit(CarouselEvent::SlidesInView)?;
        }
        Ok(())
    }

    fn emit(&self, event: CarouselEvent) -> anyhow::Result<()> {
        if !self.0.live.get() && event != CarouselEvent::Destroy {
            return Ok(());
        }
        let api = self.api();
        let callback = self
            .0
            .config
            .borrow()
            .as_ref()
            .and_then(|config| config.events.on_event.clone());
        if let Some(callback) = callback {
            callback(&api, event)?;
        }
        let listeners: Vec<_> = self
            .0
            .event_listeners
            .borrow()
            .iter()
            .filter_map(|(id, ty, handler)| (*ty == event).then_some((*id, handler.clone())))
            .collect();
        for (id, listener) in listeners {
            if self
                .0
                .event_listeners
                .borrow()
                .iter()
                .any(|(candidate, _, _)| *candidate == id)
            {
                listener(&api, event)?;
            }
        }
        Ok(())
    }

    fn snapshot(&self) -> CarouselSnapshot {
        let geometry = self.0.geometry.borrow();
        let value = self.0.position.get();
        let (prev, next) = self.0.available.get_val();
        CarouselSnapshot {
            selected: self.selected(),
            previous: self.0.previous.get(),
            can_scroll_previous: prev,
            can_scroll_next: next,
            snaps: geometry
                .snaps
                .iter()
                .map(|snap| geometry.progress(*snap))
                .collect(),
            progress: geometry.progress(value),
            offset: geometry.wrap(value),
            slides_in_view: self.0.visible_slides.borrow().clone(),
            loop_active: geometry.looping,
            pointer_down: self.0.drag.get().is_some(),
            moving: self.0.end.get().is_some(),
        }
    }

    fn nodes(&self) -> anyhow::Result<CarouselNodes> {
        let content = self
            .0
            .content
            .get()
            .ok_or_else(|| anyhow::anyhow!("Carousel has no mounted content"))?;
        Ok(CarouselNodes {
            root: self.0.root,
            viewport: content.viewport,
            track: content.track,
            slides: self
                .0
                .geometry
                .borrow()
                .measurement
                .slides
                .iter()
                .map(|slide| slide.id)
                .collect(),
        })
    }

    fn sign(&self) -> f64 {
        if self.0.orientation.get_val() == CarouselOrientation::Horizontal
            && self.0.direction.get_val() == Direction::Rtl
        {
            -1.0
        } else {
            1.0
        }
    }
}

fn validate_breakpoint(rule: CarouselBreakpoint) -> anyhow::Result<()> {
    anyhow::ensure!(
        rule.min_width
            .into_iter()
            .chain(rule.max_width)
            .all(|n| n.is_finite() && n >= 0.0)
            && rule
                .min_width
                .zip(rule.max_width)
                .is_none_or(|(min, max)| min <= max),
        "Invalid Carousel breakpoint width"
    );
    Ok(())
}
