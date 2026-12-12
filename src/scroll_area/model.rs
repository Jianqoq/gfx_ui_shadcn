use super::{
    WHEEL_PIXELS,
    activity::{Activity, ScrollActivity},
    rails::Rails,
    viewport_motion::ViewportMotion,
};
use crate::{direction::Direction, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    var::StateCell,
};
use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollOrientation {
    Horizontal,
    #[default]
    Vertical,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverflowEdges {
    pub x_start: f32,
    pub x_end: f32,
    pub y_start: f32,
    pub y_end: f32,
}
impl OverflowEdges {
    pub fn uniform(value: f32) -> Self {
        Self {
            x_start: value,
            x_end: value,
            y_start: value,
            y_end: value,
        }
    }
    pub(super) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            [self.x_start, self.x_end, self.y_start, self.y_end]
                .into_iter()
                .all(f32::is_finite),
            "Overflow thresholds must be finite"
        );
        Ok(())
    }
}
/// Native equivalents of the source overflow-start/end data attributes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollOverflowState {
    pub x_start: bool,
    pub x_end: bool,
    pub y_start: bool,
    pub y_end: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollAreaSnapshot {
    pub viewport: (f32, f32),
    pub content: (f32, f32),
    /// Positive distance from inline start and from the top; RTL is independent of browser sign conventions.
    pub offset: (f32, f32),
    pub direction: Direction,
}
impl ScrollAreaSnapshot {
    pub fn maximum(self) -> (f32, f32) {
        (
            (self.content.0 - self.viewport.0).max(0.),
            (self.content.1 - self.viewport.1).max(0.),
        )
    }
    pub fn has_overflow(self) -> (bool, bool) {
        let m = self.maximum();
        (m.0 > 0., m.1 > 0.)
    }
    pub fn overflow_distances(self) -> OverflowEdges {
        let m = self.maximum();
        OverflowEdges {
            x_start: self.offset.0,
            x_end: m.0 - self.offset.0,
            y_start: self.offset.1,
            y_end: m.1 - self.offset.1,
        }
    }
    /// The Base UI measurement path reads integer client and scroll extents.
    /// Keep the layout snapshot and the native controller's offsets fractional.
    pub(super) fn source_metrics(mut self) -> Self {
        self.viewport = (self.viewport.0.round(), self.viewport.1.round());
        self.content = (self.content.0.round(), self.content.1.round());
        self
    }
    /// Native equivalent of CSS scrollLeft; behavior context must not change this coordinate system.
    pub(super) fn scroll_left(self) -> f32 {
        self.offset.0
            * if self.direction == Direction::Rtl {
                -1.
            } else {
                1.
            }
    }
    pub(super) fn inline_offset(self, scroll_left: f32) -> f32 {
        let value = scroll_left
            * if self.direction == Direction::Rtl {
                -1.
            } else {
                1.
            };
        value.clamp(0., self.maximum().0)
    }
    pub(super) fn translation(self) -> (f64, f64) {
        (-f64::from(self.scroll_left()), -f64::from(self.offset.1))
    }
}
#[derive(Clone, Copy, PartialEq)]
struct ViewportObservation {
    content_box: (f32, f32),
    direction: Direction,
    threshold: OverflowEdges,
}

pub(super) struct Model {
    pub owner: Owner,
    alive: Rc<Cell<bool>>,
    pub snapshot: StateCell<ScrollAreaSnapshot>,
    pub measured: StateCell<ScrollAreaSnapshot>,
    observation: Cell<Option<ViewportObservation>>,
    pub activity: Rc<Activity>,
    pub viewport_motion: OnceCell<ViewportMotion>,
    pub viewport_direction: StateCell<Direction>,
    pub corner: StateCell<(f32, f32)>,
    pub rails: Rc<Rails>,
    pub horizontal: StateCell<bool>,
    pub threshold: StateCell<OverflowEdges>,
    redraw: Rc<Cell<bool>>,
}
impl Model {
    pub(super) fn request_redraw(&self) {
        self.redraw.set(true);
    }
}
struct Lifetime {
    alive: Rc<Cell<bool>>,
    rails: Rc<Rails>,
}
impl Drop for Lifetime {
    fn drop(&mut self) {
        self.alive.set(false);
        self.rails.retire();
    }
}
/// Window-owned controller; retaining this handle never retains the content widget.
#[derive(Clone)]
pub struct ScrollAreaContext(pub(super) Rc<Model>);
impl ScrollAreaContext {
    pub(crate) fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        viewport_direction: StateCell<Direction>,
    ) -> gfx_ui::errors::Result<Self> {
        let alive = Rc::new(Cell::new(true));
        let corner = StateCell::new((0., 0.));
        let rails = Rails::new(corner.clone());
        rails.install_wheel_commit(ctx, root.id())?;
        let lease = Lifetime {
            alive: alive.clone(),
            rails: rails.clone(),
        };
        ctx.on_unmount(root.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        let model = Rc::new(Model {
            owner: Owner::new(ctx, root, "Scroll Area")?,
            activity: Activity::new(ctx, root)?,
            viewport_motion: OnceCell::new(),
            viewport_direction,
            alive,
            snapshot: StateCell::default(),
            measured: StateCell::default(),
            observation: Cell::new(None),
            corner,
            rails,
            horizontal: StateCell::new(false),
            threshold: StateCell::default(),
            redraw: root.get_base().get_redraw_signal(),
        });
        model
            .viewport_motion
            .get_or_init(|| ViewportMotion::new(ctx, root.id(), Rc::downgrade(&model)));
        Ok(Self(model))
    }
    pub(super) fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.0.owner.validate(ctx)
    }
    fn live(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.0.alive.get(), "Scroll Area has retired");
        Ok(())
    }
    pub fn snapshot(&self) -> anyhow::Result<ScrollAreaSnapshot> {
        self.live()?;
        Ok(self.0.snapshot.get_val())
    }
    pub(super) fn measured_snapshot(&self) -> anyhow::Result<ScrollAreaSnapshot> {
        self.live()?;
        Ok(self.0.measured.get_val())
    }
    pub(super) fn viewport_motion(&self) -> &ViewportMotion {
        self.0
            .viewport_motion
            .get()
            .expect("Scroll Area viewport motion binding")
    }
    /// Commit the CSS coordinate system at the fallible preparation barrier. The browser keeps
    /// signed scrollLeft and clamps it to the new bounds; it does not preserve an inline distance.
    pub(super) fn set_css_direction(&self, direction: Direction) -> anyhow::Result<bool> {
        self.live()?;
        let old = self.0.snapshot.get_val();
        if old.direction == direction {
            return Ok(false);
        }
        self.viewport_motion().cancel();
        let mut next = old;
        next.direction = direction;
        next.offset.0 = next.inline_offset(old.scroll_left());
        let scrolled = next.offset != old.offset;
        if scrolled {
            self.0.activity.scroll_event(next.offset)?;
        }
        self.0.snapshot.set(next);
        if scrolled {
            self.publish_measurement(next);
        }
        Ok(true)
    }
    /// A clipped, transactional update. Invalid input leaves both axes unchanged.
    pub fn scroll_to(&self, x: f32, y: f32) -> anyhow::Result<bool> {
        self.set_offset(x, y, true)
    }

    pub(super) fn set_motion_offset(&self, x: f32, y: f32) -> anyhow::Result<bool> {
        self.set_offset(x, y, false)
    }

    fn set_offset(&self, x: f32, y: f32, adjust_motion: bool) -> anyhow::Result<bool> {
        self.live()?;
        anyhow::ensure!(
            x.is_finite() && y.is_finite(),
            "Scroll offsets must be finite"
        );
        let mut s = self.0.snapshot.get_val();
        let previous = s.offset;
        let m = s.maximum();
        s.offset = (x.clamp(0., m.0), y.clamp(0., m.1));
        let changed = previous != s.offset;
        if adjust_motion && changed {
            self.viewport_motion().adjust(previous, s.offset);
        }
        if changed {
            self.0.activity.scroll_event(s.offset)?;
            self.0.snapshot.set(s);
            self.publish_measurement(s);
            self.0.request_redraw();
        }
        Ok(changed)
    }
    /// Return actual movement so nested regions can pass unused deltas outward.
    pub fn scroll_by(&self, x: f32, y: f32) -> anyhow::Result<(f32, f32)> {
        self.scroll_by_delta(x, y, false)
    }

    /// Route native wheel units. Explicit scrollbar listeners keep their own axis.
    pub(super) fn viewport_wheel(&self, x: f32, y: f32, shift: bool) -> anyhow::Result<bool> {
        let (x, y) = if shift && x == 0. { (y, 0.) } else { (x, y) };
        let sign = if self.0.snapshot.get_val().direction == Direction::Rtl {
            -1.
        } else {
            1.
        };
        let moved = self.scroll_by_delta(-x * WHEEL_PIXELS * sign, -y * WHEEL_PIXELS, true)?;
        // Passing a clamped remainder to the parent moved two viewports in one
        // tick. Chromium chains the original event only when neither axis moved.
        Ok(moved != (0., 0.))
    }

    fn scroll_by_delta(&self, x: f32, y: f32, viewport_wheel: bool) -> anyhow::Result<(f32, f32)> {
        self.live()?;
        anyhow::ensure!(
            x.is_finite() && y.is_finite(),
            "Scroll deltas must be finite"
        );
        let s = self.0.snapshot.get_val();
        let m = s.maximum();
        let next = |value: f32, delta: f32, max: f32| {
            (f64::from(value) + f64::from(delta)).clamp(0., f64::from(max)) as f32
        };
        let next = (next(s.offset.0, x, m.0), next(s.offset.1, y, m.1));
        let accepted = if viewport_wheel && self.viewport_motion().keyboard_active() {
            // Chromium reports wheel activity at the available offset. The next presented
            // position still belongs to the running keyboard curve, on both axes.
            if next != s.offset {
                self.0.activity.scroll_event(next)?;
            }
            next
        } else {
            self.scroll_to(next.0, next.1)?;
            self.0.snapshot.get_val().offset
        };
        Ok((accepted.0 - s.offset.0, accepted.1 - s.offset.1))
    }
    pub fn overflow_state(&self) -> anyhow::Result<ScrollOverflowState> {
        let s = self.measured_snapshot()?.source_metrics();
        let m = s.maximum();
        let threshold = self.0.threshold.get_val();
        threshold.validate()?;
        // Base UI reports either boundary as reached within one CSS pixel, without moving content.
        let normalize = |v: f32, max: f32| {
            if max <= 0. || v <= 1. && v <= max - v {
                0.
            } else if max - v <= 1. {
                max
            } else {
                v
            }
        };
        // Viewport useDirection reads a nonvisual provider, not the viewport's CSS direction.
        let raw = s.scroll_left()
            * if self.0.viewport_direction.get_val() == Direction::Rtl {
                -1.
            } else {
                1.
            };
        let x = normalize(raw.clamp(0., m.0), m.0);
        let y = normalize(s.offset.1, m.1);
        Ok(ScrollOverflowState {
            x_start: x > threshold.x_start.max(0.),
            x_end: m.0 - x > threshold.x_end.max(0.),
            y_start: y > threshold.y_start.max(0.),
            y_end: m.1 - y > threshold.y_end.max(0.),
        })
    }
    /// Source corner-width/height CSS-variable equivalents, including zero while the corner is absent.
    pub fn corner_size(&self) -> anyhow::Result<(f32, f32)> {
        self.live()?;
        Ok(self.0.corner.get_val())
    }
    /// Observe shared measured rail dimensions for application-authored parts and decorations.
    pub fn watch_corner(
        &self,
        callback: impl Fn((f32, f32)) + 'static,
    ) -> gfx_ui::var::WatchHandle {
        self.0.corner.watch(callback)
    }
    /// Current pointer and per-axis user-scrolling state. Silent code-driven motion does not start scrolling.
    pub fn activity(&self) -> anyhow::Result<ScrollActivity> {
        self.live()?;
        Ok(self.0.activity.state.get_val())
    }
    /// Observe changes in activity facts without rebuilding content or subscribing to every scroll position.
    pub fn watch_activity(
        &self,
        callback: impl Fn(ScrollActivity) + 'static,
    ) -> gfx_ui::var::WatchHandle {
        self.0.activity.state.watch(callback)
    }
    pub fn watch_scroll(
        &self,
        callback: impl Fn(ScrollAreaSnapshot) + 'static,
    ) -> gfx_ui::var::WatchHandle {
        self.0.snapshot.watch(callback)
    }
    #[cfg(test)]
    pub(super) fn measure(
        &self,
        viewport: (f32, f32),
        content: (f32, f32),
    ) -> anyhow::Result<bool> {
        self.measure_layout(viewport, content, Some(viewport))
    }

    pub(crate) fn measure_layout(
        &self,
        viewport: (f32, f32),
        content: (f32, f32),
        observed_box: Option<(f32, f32)>,
    ) -> anyhow::Result<bool> {
        let content_box = observed_box.unwrap_or(viewport);
        anyhow::ensure!(
            [
                viewport.0,
                viewport.1,
                content.0,
                content.1,
                content_box.0,
                content_box.1
            ]
            .into_iter()
            .all(|v| v.is_finite() && v >= 0.),
            "Scroll measurements must be finite nonnegative extents"
        );
        let old = self.0.snapshot.get_val();
        let mut s = old;
        s.viewport = viewport;
        s.content = (content.0.max(viewport.0), content.1.max(viewport.1));
        let m = s.maximum();
        s.offset = (s.offset.0.min(m.0), s.offset.1.min(m.1));
        let clamped = s.offset != old.offset;
        if clamped {
            self.0.activity.scroll_event(s.offset)?;
        }
        self.0.snapshot.set_if_changed(s);
        // Base UI observes the viewport box, while the scroll range follows its content
        // immediately. Until an observer or scroll event fires, the rails use its last sample.
        let observation = ViewportObservation {
            content_box,
            direction: self.0.viewport_direction.get_val(),
            threshold: self.0.threshold.get_val(),
        };
        let remeasure = self.0.observation.replace(Some(observation)) != Some(observation);
        let published =
            (observed_box.is_none() || remeasure || clamped) && self.publish_measurement(s);
        Ok(s != old || published)
    }

    fn publish_measurement(&self, snapshot: ScrollAreaSnapshot) -> bool {
        self.0.rails.request_measurement();
        if self.0.measured.get_val() == snapshot {
            return false;
        }
        self.0.measured.set(snapshot);
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metrics_clamp_both_axes_atomically() {
        gfx_ui::testing::with_build_context(|ctx| {
            let root = gfx_ui::elements::Rect::build(ctx).unwrap();
            let c = ScrollAreaContext::new(ctx, root.as_ref(), StateCell::default()).unwrap();
            c.measure((100., 100.), (400., 500.)).unwrap();
            c.scroll_to(250., 350.).unwrap();
            c.measure((110., 120.), (150., 130.)).unwrap();
            assert_eq!(c.snapshot().unwrap().offset, (40., 10.));
            let before = c.snapshot().unwrap();
            assert!(c.measure((f32::NAN, 20.), (100., 100.)).is_err());
            assert_eq!(c.snapshot().unwrap(), before);
            assert!(c.scroll_to(f32::NAN, 20.).is_err());
            assert_eq!(c.snapshot().unwrap(), before);
            assert_eq!(c.scroll_by(f32::MAX, f32::MAX).unwrap(), (0., 0.));
        });
    }

    #[test]
    fn source_negative_overflow_threshold_is_clamped_to_zero() {
        gfx_ui::testing::with_build_context(|ctx| {
            let root = gfx_ui::elements::Rect::build(ctx).unwrap();
            let c = ScrollAreaContext::new(ctx, root.as_ref(), StateCell::default()).unwrap();
            c.measure((100., 100.), (400., 500.)).unwrap();
            c.0.threshold.set(OverflowEdges::uniform(-20.));
            let edges = c.overflow_state().unwrap();
            assert!(!edges.x_start && !edges.y_start && edges.x_end && edges.y_end);
        });
    }
    #[test]
    fn overflow_distances_keep_both_boundaries_and_empty_regions_have_no_range() {
        assert_eq!(ScrollAreaSnapshot::default().maximum(), (0., 0.));
        let s = ScrollAreaSnapshot {
            viewport: (100., 100.),
            content: (300., 500.),
            offset: (50., 125.),
            ..Default::default()
        };
        assert_eq!(
            s.overflow_distances(),
            OverflowEdges {
                x_start: 50.,
                x_end: 150.,
                y_start: 125.,
                y_end: 275.
            }
        );
        assert!(OverflowEdges::uniform(f32::NAN).validate().is_err());
        assert!(OverflowEdges::uniform(-1.).validate().is_ok());
    }
}
