//! Retained native rows and one reservation for the earliest timeout or retirement.
#[cfg(test)]
mod tests;

use super::{
    CloseReason, Position, SonnerEntry, SonnerKind, SonnerManager, SwipeDirection, ToasterProps,
    manager::{Message, Subscription},
    state::Notice,
};
use crate::{direction::Direction, owner::Owner};
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger, Widget},
    ids::ElementId,
    interaction::WindowPointer,
    var::{State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::{Duration, Instant},
};

const WIDTH: f32 = 356.0;
const MOBILE_LIMIT: f32 = 600.0;
const REMOVE_DELAY: Duration = Duration::from_millis(200);

#[derive(Clone, Copy)]
struct Lifetime {
    remaining: Duration,
    started: Option<Instant>,
}
impl Lifetime {
    fn new(remaining: Duration, paused: bool, now: Instant) -> Self {
        Self {
            remaining,
            started: (!paused).then_some(now),
        }
    }
    fn pause(&mut self, now: Instant) {
        if let Some(started) = self.started.take() {
            self.remaining = self
                .remaining
                .saturating_sub(now.saturating_duration_since(started));
        }
    }
    fn resume(&mut self, now: Instant) {
        self.started.get_or_insert(now);
    }
    fn deadline(self) -> Option<Instant> {
        self.started?.checked_add(self.remaining)
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Stack {
    pub position: Position,
    pub x: f32,
    pub anchor: f32,
    pub width: f32,
    pub offset: f32,
    pub index: usize,
    pub height: f32,
    pub front_height: f32,
    pub expanded: bool,
    pub visible: bool,
    pub ending: bool,
    pub swipe: Option<(SwipeDirection, (f32, f32))>,
}
impl Stack {
    pub fn target_height(self) -> f32 {
        if self.expanded || self.index == 0 || self.front_height == 0.0 {
            self.height
        } else {
            self.front_height
        }
    }
}

#[derive(Clone, Copy)]
struct Exit {
    previous: Stack,
    at: Instant,
    swipe: Option<(SwipeDirection, (f32, f32))>,
}

pub(super) struct Record {
    pub key: u64,
    pub notice: State<Rc<Notice>>,
    pub stack: StateCell<Stack>,
    pub owner: Cell<Option<ElementId>>,
    height: Cell<f32>,
    lifetime: Cell<Option<Lifetime>>,
    exit: Cell<Option<Exit>>,
}
impl Record {
    fn new(notice: Rc<Notice>, lifetime: Option<Lifetime>) -> Rc<Self> {
        Rc::new(Self {
            key: notice.serial,
            notice: State::new(notice),
            stack: StateCell::new(Stack::default()),
            owner: Cell::new(None),
            height: Cell::new(0.0),
            lifetime: Cell::new(lifetime),
            exit: Cell::new(None),
        })
    }
    pub fn accepts_input(&self) -> bool {
        let stack = self.stack.get_val();
        stack.visible && self.exit.get().is_none()
    }
}

pub(super) struct Model {
    pub owner: Owner,
    region: ElementId,
    pub props: State<ToasterProps>,
    pub entries: State<Vec<SonnerEntry>>,
    pub revision: StateCell<u64>,
    rows: RefCell<Vec<Rc<Record>>>,
    viewport: Cell<(f32, f32)>,
    timer: RefCell<Option<FrameCallbackTrigger>>,
    armed: Cell<Option<Instant>>,
    live: Cell<bool>,
    redraw: Rc<Cell<bool>>,
    manager: RefCell<SonnerManager>,
    subscription: RefCell<Option<Subscription>>,
    expanded: Cell<bool>,
    interacting: Cell<bool>,
    suspended: Cell<bool>,
}
impl Model {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Rc<Self>> {
        let model = Rc::new(Self {
            owner: Owner::new(ctx, root, "Sonner")?,
            region: root.id(),
            props: State::new(ToasterProps::default()),
            entries: State::new(Vec::new()),
            revision: StateCell::new(0),
            rows: RefCell::new(Vec::new()),
            viewport: Cell::new((0.0, 0.0)),
            timer: RefCell::new(None),
            armed: Cell::new(None),
            live: Cell::new(true),
            redraw: root.get_base().get_redraw_signal(),
            manager: RefCell::new(SonnerManager::new()),
            subscription: RefCell::new(None),
            expanded: Cell::new(false),
            interacting: Cell::new(false),
            suspended: Cell::new(false),
        });
        let weak = Rc::downgrade(&model);
        model
            .timer
            .replace(Some(ctx.frame_callback(root.id(), move || {
                if let Some(model) = weak.upgrade().filter(|model| model.live.get()) {
                    model.armed.set(None);
                    model.tick(Instant::now());
                }
                Ok(())
            })?));
        let lease = Lease(Rc::downgrade(&model));
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }

    pub fn configure(
        self: &Rc<Self>,
        props: ToasterProps,
        manager: SonnerManager,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            props.gap.is_finite() && props.gap >= 0.0,
            "Sonner gap must be finite and nonnegative"
        );
        for offset in [props.offset, props.mobile_offset] {
            anyhow::ensure!(
                [offset.left, offset.right, offset.top, offset.bottom]
                    .into_iter()
                    .all(f32::is_finite),
                "Sonner offsets must be finite"
            );
        }
        let previous = self.props.get_ref();
        let same_scope = self.manager.borrow().same(&manager) && previous.id == props.id;
        let changed_duration = previous.duration != props.duration;
        drop(previous);
        if !same_scope || self.subscription.borrow().is_none() {
            self.manager.replace(manager.clone());
            self.subscription.replace(Some(manager.subscribe(self)));
            self.rows.borrow_mut().clear();
            self.expanded.set(false);
            self.interacting.set(false);
        }
        self.props.set_if_changed(props);
        let now = Instant::now();
        if changed_duration {
            for row in self.rows.borrow().iter() {
                let notice = row.notice.get_ref();
                if row.exit.get().is_none() && notice.options.duration.is_none() {
                    row.lifetime.set(self.lifetime(&notice, now));
                }
            }
        }
        self.changed();
        self.arm(now);
        Ok(())
    }

    pub fn rows(&self) -> Vec<Rc<Record>> {
        self.rows.borrow().clone()
    }

    pub fn has_visible(&self) -> bool {
        self.rows.borrow().iter().any(|row| row.accepts_input())
    }

    pub fn manager(&self) -> SonnerManager {
        self.manager.borrow().clone()
    }

    pub fn size(&self, size: (f32, f32)) {
        if self.viewport.replace(size) != size {
            self.layout();
        }
    }

    pub fn accept(&self, message: &Message) {
        if !self.live.get() {
            return;
        }
        let now = Instant::now();
        let mut rows = self.rows.borrow_mut();
        match message {
            Message::Upsert(notice) => {
                let matching = self.props.get_ref().id == notice.options.toaster_id;
                let index = rows
                    .iter()
                    .position(|row| row.notice.get_ref().id == notice.id);
                if !matching {
                    let Some(index) = index else { return };
                    rows.remove(index);
                } else if let Some(index) = index
                    && rows[index].exit.get().is_none()
                {
                    let row = &rows[index];
                    let previous = row.notice.get_ref();
                    let timer_changed = previous.kind == SonnerKind::Loading
                        || previous.options.duration != notice.options.duration;
                    drop(previous);
                    if notice.kind == SonnerKind::Loading || timer_changed {
                        row.lifetime.set(self.lifetime(notice, now));
                    }
                    row.notice.set(notice.clone());
                } else {
                    if let Some(index) = index {
                        rows.remove(index);
                    }
                    rows.insert(0, Record::new(notice.clone(), self.lifetime(notice, now)));
                }
            }
            Message::Dismiss(dismissal) => {
                let Some(row) = rows
                    .iter()
                    .find(|row| row.notice.get_ref().serial == dismissal.notice.serial)
                else {
                    return;
                };
                if row.exit.get().is_some() {
                    return;
                }
                row.exit.set(Some(Exit {
                    previous: row.stack.get_val(),
                    at: now + REMOVE_DELAY,
                    swipe: dismissal.swipe,
                }));
                row.lifetime.set(None);
            }
        }
        drop(rows);
        self.changed();
        self.arm(now);
    }

    fn lifetime(&self, notice: &Notice, now: Instant) -> Option<Lifetime> {
        let duration = self.props.get_ref().duration;
        let fallback = if duration.is_zero() {
            ToasterProps::default().duration
        } else {
            duration
        };
        if notice.kind == SonnerKind::Loading {
            return None;
        }
        let duration = notice
            .options
            .duration
            .map_or(Some(fallback), |value| value.resolve(fallback))?;
        Some(Lifetime::new(duration, self.paused(), now))
    }

    pub fn set_expanded(&self, expanded: bool) {
        if self.expanded.get() != expanded {
            let was_paused = self.paused();
            self.expanded.set(expanded);
            self.sync_pause(was_paused, Instant::now());
            self.layout();
        }
    }

    pub fn set_interacting(&self, interacting: bool) {
        if self.interacting.get() != interacting {
            let was_paused = self.paused();
            self.interacting.set(interacting);
            self.sync_pause(was_paused, Instant::now());
        }
    }

    pub fn interacting(&self) -> bool {
        self.interacting.get()
    }

    pub fn set_suspended(&self, suspended: bool) {
        let was_paused = self.paused();
        self.suspended.set(suspended);
        self.sync_pause(was_paused, Instant::now());
    }

    fn paused(&self) -> bool {
        self.expanded.get() || self.interacting.get() || self.suspended.get()
    }

    fn sync_pause(&self, was_paused: bool, now: Instant) {
        let paused = self.paused();
        if was_paused == paused {
            return;
        }
        for row in self.rows.borrow().iter() {
            if let Some(mut lifetime) = row.lifetime.get() {
                if paused {
                    lifetime.pause(now)
                } else {
                    lifetime.resume(now)
                }
                row.lifetime.set(Some(lifetime));
            }
        }
        self.arm(now);
    }

    pub fn measure(&self, row: &Record, height: f32) {
        if height.is_finite() && height >= 0.0 && row.height.replace(height) != height {
            self.layout();
        }
    }

    fn tick(&self, now: Instant) {
        let mut rows = self.rows.borrow_mut();
        let before = rows.len();
        rows.retain(|row| row.exit.get().is_none_or(|exit| exit.at > now));
        let changed = rows.len() != before;
        let due: Vec<_> = rows
            .iter()
            .filter(|row| {
                row.lifetime
                    .get()
                    .and_then(Lifetime::deadline)
                    .is_some_and(|deadline| deadline <= now)
            })
            .map(|row| row.notice.get_ref().clone())
            .collect();
        let collapse = changed && rows.len() <= 1;
        drop(rows);
        if collapse {
            self.set_expanded(false);
        }
        if changed {
            self.changed();
        }
        let manager = self.manager();
        for notice in due {
            manager.finish(&notice, CloseReason::Timeout, None);
        }
        self.arm(now);
    }

    fn arm(&self, now: Instant) {
        let next = self
            .rows
            .borrow()
            .iter()
            .filter_map(|row| {
                row.exit
                    .get()
                    .map(|exit| exit.at)
                    .or_else(|| row.lifetime.get().and_then(Lifetime::deadline))
            })
            .min();
        if next == self.armed.get() {
            return;
        }
        let timer = self.timer.borrow();
        let Some(timer) = timer.as_ref() else { return };
        if let Some(next) = next {
            if timer.request_after(next.saturating_duration_since(now)) {
                self.armed.set(Some(next));
            }
        } else {
            timer.cancel();
            self.armed.set(None);
        }
    }

    fn changed(&self) {
        self.layout();
        // Application subscribers can publish from this callback. Release the row
        // borrow before notifying them, including outside manager delivery.
        let entries = self
            .rows
            .borrow()
            .iter()
            .filter(|row| row.exit.get().is_none())
            .map(|row| row.notice.get_ref().snapshot(None))
            .collect();
        self.entries.set_if_changed(entries);
        self.revision.set(self.revision.get_val().wrapping_add(1));
        self.redraw.set(true);
    }

    fn layout(&self) {
        let props = self.props.get_ref();
        let (window_width, window_height) = self.viewport.get();
        let mobile = window_width <= MOBILE_LIMIT;
        let offsets = if mobile {
            props.mobile_offset
        } else {
            props.offset
        };
        let width = if mobile {
            (window_width - 2.0 * offsets.left).max(0.0)
        } else {
            WIDTH
        };
        let mut offsets_by_position = [0.0; Position::COUNT];
        let mut indexes = [0; Position::COUNT];
        let rows = self.rows.borrow();
        // The CSS custom property for collapsed height is shared by all position lists.
        let front_height = rows
            .iter()
            .find(|row| row.exit.get().is_none() && row.height.get() > 0.0)
            .map_or(0.0, |row| row.height.get());
        for row in rows.iter() {
            let position = row
                .notice
                .get_ref()
                .options
                .position
                .unwrap_or(props.position);
            let slot = position as usize;
            let index = indexes[slot];
            indexes[slot] += 1;
            if let Some(exit) = row.exit.get() {
                row.stack.set_if_changed(Stack {
                    ending: true,
                    swipe: exit.swipe,
                    ..exit.previous
                });
                continue;
            }
            let x = if mobile {
                // In the locked CSS, RTL's over-constrained absolute item resolves from right.
                offsets.left
                    * if props.direction == Direction::Rtl && !position.right() {
                        3.0
                    } else {
                        1.0
                    }
            } else {
                position.x(window_width, width, offsets)
            };
            let height = row.height.get();
            let anchor = if position.top() {
                offsets.top
            } else {
                window_height - offsets.bottom
            };
            let offset = offsets_by_position[slot];
            offsets_by_position[slot] += height + props.gap;
            row.stack.set_if_changed(Stack {
                position,
                x,
                anchor,
                width,
                offset,
                index,
                height,
                front_height,
                expanded: self.expanded.get() || props.expand,
                visible: index < props.visible_toasts,
                ending: false,
                swipe: None,
            });
        }
        self.redraw.set(true);
    }

    pub fn reconcile_pointer(&self, pointer: WindowPointer<'_>) {
        if self.has_visible() {
            let inside = pointer.is_within(self.region) || self.hover_gap(pointer.position);
            if inside || !self.interacting() {
                self.set_expanded(inside);
            }
        }
    }

    pub fn hover_gap(&self, (x, y): (f32, f32)) -> bool {
        if !self.expanded.get() {
            return false;
        }
        let gap = self.props.get_ref().gap + 1.0;
        self.rows.borrow().iter().any(|row| {
            let stack = row.stack.get_val();
            if !stack.visible || stack.ending || x < stack.x || x > stack.x + stack.width {
                return false;
            }
            let top = if stack.position.top() {
                stack.anchor + stack.offset
            } else {
                stack.anchor - stack.offset - stack.height
            };
            (top - gap..=top + stack.height).contains(&y)
        })
    }
}

struct Lease(Weak<Model>);
impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(model) = self.0.upgrade() {
            model.live.set(false);
            model.subscription.take();
            if let Some(timer) = model.timer.take() {
                timer.cancel();
            }
        }
    }
}
