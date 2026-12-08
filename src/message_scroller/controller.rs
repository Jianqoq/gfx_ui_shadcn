//! Intent/state reconciliation, independent of frame scheduling and painting.
//! Scroll requests are effects: the native adapter installs tail space before asking its
//! viewport to scroll, then reports the actual clamped position through `sync_scroll`.
//! This preserves native smooth scrolling and user interruption without a second clock.
use super::geometry::{Layout, Row, SCROLL_POSITION_EPSILON, Scrollable};
use super::types::*;
use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
};

#[derive(Debug)]
struct Pending {
    id: String,
    options: ScrollOptions,
}

/// Element keys are stable native identities, never message text. An optional resolver gives
/// registered nested items measured bounds; content-change/anchor logic still walks direct
/// children only, exactly as the source. A resolver returns None for foreign/unmounted items.
pub struct Controller<K: Clone + Eq + Hash> {
    options: Options,
    mode: Mode,
    layout: Option<Layout<K>>,
    registered: HashMap<String, K>,
    pending: Option<Pending>,
    default_applied: bool,
    pending_default: bool,
    previous_first: Option<K>,
    previous_count: usize,
    prepend: Option<(K, f64)>,
    streaming: Option<K>,
    handled: HashSet<K>,
    tail: f64,
    last_scroll_top: f64,
}
impl<K: Clone + Eq + Hash> Controller<K> {
    pub fn new(options: Options) -> anyhow::Result<Self> {
        options.validate()?;
        Ok(Self {
            mode: if options.auto_scroll {
                Mode::FollowingBottom
            } else {
                Mode::FreeScrolling
            },
            options,
            layout: None,
            registered: HashMap::new(),
            pending: None,
            default_applied: false,
            pending_default: options.opening != Opening::Start,
            previous_first: None,
            previous_count: 0,
            prepend: None,
            streaming: None,
            handled: HashSet::new(),
            tail: 0.,
            last_scroll_top: 0.,
        })
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn options(&self) -> Options {
        self.options
    }
    pub fn layout(&self) -> Option<&Layout<K>> {
        self.layout.as_ref()
    }
    pub fn tail_height(&self) -> f64 {
        self.tail
    }
    pub fn pending_default(&self) -> bool {
        self.pending_default
    }
    pub fn scrollable(&self) -> Scrollable {
        let mut state = self
            .layout
            .as_ref()
            .map_or(Scrollable::default(), |layout| {
                layout.scrollable(self.options.edge_threshold)
            });
        // Raw geometry still drives release. Masking only the published end edge avoids
        // a floating End button flashing on every streamed chunk while follow is engaged.
        if self.mode == Mode::FollowingBottom {
            state.end = false;
        }
        state
    }
    pub fn register(&mut self, id: impl Into<String>, key: K) {
        self.registered.insert(id.into(), key);
    }
    pub(super) fn registered_key(&self, id: &str) -> Option<&K> {
        self.registered.get(id)
    }
    pub fn unregister(&mut self, id: &str, removed: &K) {
        // A late old-element cleanup must not erase a newer element with the same text id.
        if self.registered.get(id) == Some(removed) {
            self.registered.remove(id);
        }
    }
    /// Native unmount notification bounds the source WeakSet equivalent by element lifetime.
    pub fn retire(&mut self, key: &K) {
        self.handled.remove(key);
        self.registered.retain(|_, value| value != key);
        if self.streaming.as_ref() == Some(key) {
            self.streaming = None;
        }
        if self.prepend.as_ref().is_some_and(|(value, _)| value == key) {
            self.prepend = None;
        }
    }
    pub fn user_scroll_intent(&mut self) {
        self.streaming = None;
        self.mode = Mode::FreeScrolling;
    }
    pub fn set_options(&mut self, options: Options) -> anyhow::Result<Option<ScrollRequest>> {
        options.validate()?;
        if options.opening != self.options.opening {
            self.default_applied = false;
        }
        self.options = options;
        if !self.default_applied && self.previous_count > 0 {
            return Ok(self.apply_opening());
        }
        if options.auto_scroll && self.mode == Mode::FollowingBottom && self.previous_count > 0 {
            return Ok(self.scroll_to_end(Behavior::Auto));
        }
        self.reconcile_follow(false);
        Ok(None)
    }
    pub fn scroll_to_start(&mut self, behavior: Behavior) -> Option<ScrollRequest> {
        self.layout.as_ref()?;
        self.set_tail(0.);
        self.streaming = None;
        self.mode = Mode::FreeScrolling;
        Some(ScrollRequest {
            target: Target::Start,
            behavior,
            mark_autoscrolling: false,
        })
    }
    pub fn scroll_to_end(&mut self, behavior: Behavior) -> Option<ScrollRequest> {
        self.layout.as_ref()?;
        self.set_tail(0.);
        self.streaming = None;
        self.mode = if self.options.auto_scroll {
            Mode::FollowingBottom
        } else {
            Mode::FreeScrolling
        };
        Some(ScrollRequest {
            target: Target::End,
            behavior,
            mark_autoscrolling: true,
        })
    }
    pub fn scroll_to_message(
        &mut self,
        id: &str,
        options: ScrollOptions,
        resolve: impl Fn(&K) -> Option<Row<K>>,
    ) -> anyhow::Result<Command> {
        options.validate()?;
        let Some(key) = self.registered.get(id).cloned() else {
            if self.previous_count != 0 {
                return Ok(Command::Rejected);
            }
            self.pending = Some(Pending {
                id: id.to_owned(),
                options,
            });
            self.mark_default_applied();
            return Ok(Command::Queued);
        };
        let row = self.find(&key).or_else(|| resolve(&key));
        if let Some(row) = row.as_ref() {
            Self::validate_target(row)?;
        }
        self.mark_default_applied();
        if let Some(request) = row.and_then(|row| self.place(&row, options, false)) {
            self.pending = None;
            return Ok(Command::Scroll(request));
        }
        self.pending = Some(Pending {
            id: id.to_owned(),
            options,
        });
        Ok(Command::Queued)
    }
    /// Layout changes do not themselves count as user input. Explicit wheel/touch/key intent
    /// must be delivered separately, before reporting the resulting physical scroll position.
    pub fn reconcile(
        &mut self,
        layout: Layout<K>,
        change: Change,
        preserve_prepend: bool,
        resolve: impl Fn(&K) -> Option<Row<K>>,
    ) -> anyhow::Result<Option<ScrollRequest>> {
        layout.validate()?;
        let pending = if change == Change::Content {
            self.pending_row(Some(&layout), &resolve)?
        } else {
            None
        };
        self.layout = Some(layout);
        let request = match change {
            Change::Content => self.content_changed(preserve_prepend, pending),
            Change::Resize => self.resized(),
        };
        if request.is_none() {
            self.reconcile_follow(false);
            self.capture_prepend();
        }
        Ok(request)
    }
    /// Refresh passive measurements without inventing a child-list or resize event. Reading
    /// data attributes must not re-arm follow after a deliberate gesture that did not scroll.
    pub fn observe_layout(&mut self, layout: Layout<K>) -> anyhow::Result<()> {
        layout.validate()?;
        self.layout = Some(layout);
        Ok(())
    }
    /// Losing the physical viewport invalidates geometry, not the queued async message command
    /// or the provider's opening/mode history. Native commands reject until a viewport returns.
    pub fn clear_layout(&mut self) {
        self.layout = None;
        self.prepend = None;
    }
    /// Called after every actual native scroll (including a clamped/no-op request).
    /// The physical extent must be read after installing tail space: retaining its old value
    /// produces a stale maximum for the next command. This fixes that native integration root
    /// cause; the model does not guess a DOM/native scroll height from content bottom.
    pub fn sync_scroll(
        &mut self,
        top: f64,
        scroll_height: f64,
        autoscrolling: bool,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            top.is_finite() && scroll_height.is_finite() && scroll_height >= 0.,
            "Message Scroller position and physical extent must be valid"
        );
        if let Some(layout) = self.layout.as_mut() {
            layout.scroll_top = top;
            layout.scroll_height = scroll_height;
            self.reconcile_follow(autoscrolling);
            self.capture_prepend();
        }
        Ok(())
    }
    /// Registration is independent of direct-child mutation. A queued explicit jump can be
    /// flushed after a nested item mounts without misclassifying that mount as an appended turn.
    pub fn flush_pending(
        &mut self,
        resolve: impl Fn(&K) -> Option<Row<K>>,
    ) -> anyhow::Result<Option<ScrollRequest>> {
        let row = self.pending_row(self.layout.as_ref(), &resolve)?;
        Ok(row.and_then(|row| self.flush_row(&row)))
    }
    fn pending_row(
        &self,
        layout: Option<&Layout<K>>,
        resolve: &impl Fn(&K) -> Option<Row<K>>,
    ) -> anyhow::Result<Option<Row<K>>> {
        let row = self
            .pending
            .as_ref()
            .and_then(|pending| self.registered.get(&pending.id))
            .and_then(|key| {
                layout
                    .and_then(|layout| layout.rows.iter().find(|row| &row.key == key).cloned())
                    .or_else(|| resolve(key))
            });
        if let Some(row) = row.as_ref() {
            Self::validate_target(row)?;
        }
        Ok(row)
    }
    fn flush_row(&mut self, row: &Row<K>) -> Option<ScrollRequest> {
        let options = self.pending.as_ref()?.options;
        let request = self.place(row, options, false)?;
        self.pending = None;
        self.mark_default_applied();
        Some(request)
    }
    fn validate_target(row: &Row<K>) -> anyhow::Result<()> {
        anyhow::ensure!(
            row.top.is_finite()
                && row.height.is_finite()
                && row.height >= 0.
                && row.bottom().is_finite(),
            "Scroll target must have valid bounds"
        );
        Ok(())
    }
    fn content_changed(
        &mut self,
        preserve: bool,
        pending: Option<Row<K>>,
    ) -> Option<ScrollRequest> {
        let previous_count = self.previous_count;
        let previous_first = self.previous_first.clone();
        let layout = self.layout.as_ref().unwrap();
        self.previous_count = layout.rows.len();
        self.previous_first = layout.rows.first().map(|row| row.key.clone());
        // The source gives an explicit async jump precedence over opening, prepend and append.
        if let Some(row) = pending
            && let Some(request) = self.flush_row(&row)
        {
            return Some(request);
        }
        if previous_count == 0 {
            if let Some(request) = self.apply_opening() {
                return Some(request);
            }
            if self.previous_count > 0 && self.options.auto_scroll {
                return self.scroll_to_end(Behavior::Auto);
            }
            if self.previous_count == 0 {
                self.pending_default = false;
            }
            return None;
        }
        let layout = self.layout.as_ref().unwrap();
        let prepended = preserve
            && previous_first.as_ref().is_some_and(|key| {
                layout
                    .rows
                    .iter()
                    .position(|row| &row.key == key)
                    .is_some_and(|index| index > 0)
            });
        if prepended {
            return self.prepend.as_ref().and_then(|(key, top)| {
                let row = self.find(key)?;
                let target = row.top - top;
                ((target - self.layout.as_ref()?.scroll_top).abs() > SCROLL_POSITION_EPSILON)
                    .then_some(ScrollRequest {
                        target: Target::Position(target.max(0.)),
                        behavior: Behavior::Auto,
                        mark_autoscrolling: false,
                    })
            });
        }
        let row = if layout.rows.len() > previous_count {
            let anchor = layout.new_anchor(previous_count).cloned();
            if anchor.is_some()
                && self.options.auto_scroll
                && self.mode == Mode::FollowingBottom
                && layout.multiple_new_anchors(previous_count)
            {
                return self.scroll_to_end(Behavior::Auto);
            }
            anchor
        } else if layout.rows.len() == previous_count {
            layout.unhandled_anchor(&self.handled).cloned()
        } else {
            None
        };
        if let Some(row) = row {
            self.handled.insert(row.key.clone());
            return self.place(&row, ScrollOptions::default(), true);
        }
        if self.mode == Mode::FollowingBottom && self.options.auto_scroll {
            self.scroll_to_end(Behavior::Auto)
        } else {
            None
        }
    }
    fn resized(&mut self) -> Option<ScrollRequest> {
        if self.mode == Mode::FollowingBottom && self.options.auto_scroll {
            return self.scroll_to_end(Behavior::Auto);
        }
        if self.mode != Mode::AnchoredToMessage {
            return None;
        }
        let row = self.find(self.streaming.as_ref()?)?;
        let previous_tail = self.tail;
        let request = self.place(&row, ScrollOptions::default(), true);
        if self.options.auto_scroll && previous_tail > 0. && self.tail == 0. {
            self.scroll_to_end(Behavior::Auto)
        } else {
            request
        }
    }
    fn apply_opening(&mut self) -> Option<ScrollRequest> {
        if self.default_applied || self.previous_count == 0 {
            return None;
        }
        let request = match self.options.opening {
            Opening::Start => self.scroll_to_start(Behavior::Auto),
            Opening::End => self.scroll_to_end(Behavior::Auto),
            Opening::LastAnchor => {
                let layout = self.layout.as_ref()?;
                match layout.last_anchor().cloned() {
                    Some(row) if layout.content_bottom() - row.top > layout.viewport_height => {
                        self.place(&row, ScrollOptions::default(), true)
                    }
                    _ => self.scroll_to_end(Behavior::Auto),
                }
            }
        };
        if request.is_some() {
            self.mark_default_applied();
        }
        request
    }
    fn place(&mut self, row: &Row<K>, options: ScrollOptions, peek: bool) -> Option<ScrollRequest> {
        let layout = self.layout.as_ref()?;
        let margin = options.margin.unwrap_or(self.options.scroll_margin)
            + if peek {
                self.options.previous_item_peek
            } else {
                0.
            };
        let target = layout.target(row, options.align, margin);
        let tail = layout.tail_spacer(target);
        self.prepend = Some((row.key.clone(), row.top - layout.scroll_top));
        self.set_tail(tail);
        self.mode = if peek {
            Mode::AnchoredToMessage
        } else {
            Mode::SettlingJump
        };
        self.streaming = peek.then(|| row.key.clone());
        Some(ScrollRequest {
            target: Target::Position(target.max(0.)),
            behavior: options.behavior,
            mark_autoscrolling: false,
        })
    }
    fn set_tail(&mut self, height: f64) {
        if self
            .layout
            .as_ref()
            .is_some_and(|layout| layout.spacer_mounted)
        {
            self.tail = height;
        }
    }
    fn find(&self, key: &K) -> Option<Row<K>> {
        self.layout
            .as_ref()?
            .rows
            .iter()
            .find(|row| &row.key == key)
            .cloned()
    }
    fn mark_default_applied(&mut self) {
        self.default_applied = true;
        self.pending_default = false;
    }
    fn capture_prepend(&mut self) {
        self.prepend = self.layout.as_ref().and_then(|layout| {
            layout
                .first_visible()
                .map(|row| (row.key.clone(), row.top - layout.scroll_top))
        });
    }
    fn reconcile_follow(&mut self, autoscrolling: bool) {
        let Some(layout) = self.layout.as_ref() else {
            return;
        };
        let edges = layout.scrollable(self.options.edge_threshold);
        let scrolled_up = layout.scroll_top < self.last_scroll_top - SCROLL_POSITION_EPSILON;
        self.last_scroll_top = layout.scroll_top;
        if self.options.auto_scroll
            && !edges.end
            && !matches!(self.mode, Mode::SettlingJump | Mode::AnchoredToMessage)
        {
            self.mode = Mode::FollowingBottom;
        } else if self.mode == Mode::FollowingBottom && edges.end && scrolled_up && !autoscrolling {
            self.mode = Mode::FreeScrolling;
        }
    }
}
#[cfg(test)]
mod tests;

#[cfg(test)]
mod browser_tests;
