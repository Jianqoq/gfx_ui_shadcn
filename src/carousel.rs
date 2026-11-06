//! Native Carousel parts and the measured Embla 8.5.2 snap contract.
mod content;
mod controls;
mod dynamics;
mod geometry;
mod item;
mod model;
mod root;

pub use content::CarouselContent;
pub use controls::{CarouselButtonProps, CarouselNext, CarouselPrevious};
pub use item::{CarouselItem, CarouselItemProps};
pub use model::{CarouselApi, CarouselSubscription};
pub use root::{Carousel, use_carousel};

use crate::direction::Direction;
use gfx_ui::{ids::ElementId, var::StateCell};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselOrientation {
    #[default]
    Horizontal,
    Vertical,
}
impl CarouselOrientation {
    fn main(self, horizontal: f64, vertical: f64) -> f64 {
        match self {
            Self::Horizontal => horizontal,
            Self::Vertical => vertical,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CarouselAlignment {
    Start,
    #[default]
    Center,
    End,
    /// Fraction of the available space before a snap group.
    Fraction(f64),
}
impl CarouselAlignment {
    fn offset(self, available: f64) -> f64 {
        match self {
            Self::Start => 0.0,
            Self::Center => available * 0.5,
            Self::End => available,
            Self::Fraction(fraction) => available * fraction,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CarouselContain {
    None,
    #[default]
    TrimSnaps,
    KeepSnaps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselGroup {
    Count(usize),
    Auto,
}
impl Default for CarouselGroup {
    fn default() -> Self {
        Self::Count(1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarouselOptions {
    pub align: CarouselAlignment,
    pub contain: CarouselContain,
    pub direction: Direction,
    pub slides_to_scroll: CarouselGroup,
    pub in_view_threshold: f64,
    pub loop_slides: bool,
    pub drag_free: bool,
    pub drag_threshold: f64,
    pub skip_snaps: bool,
    /// Embla's dimensionless scroll duration parameter.
    pub duration: f64,
    pub start_index: isize,
    pub active: bool,
    pub watch_drag: bool,
    pub watch_resize: bool,
    pub watch_slides: bool,
    pub watch_focus: bool,
}
impl Default for CarouselOptions {
    fn default() -> Self {
        Self {
            align: CarouselAlignment::Center,
            contain: CarouselContain::TrimSnaps,
            direction: Direction::Ltr,
            slides_to_scroll: CarouselGroup::Count(1),
            in_view_threshold: 0.0,
            loop_slides: false,
            drag_free: false,
            drag_threshold: 10.0,
            skip_snaps: false,
            duration: 25.0,
            start_index: 0,
            active: true,
            watch_drag: true,
            watch_resize: true,
            watch_slides: true,
            watch_focus: true,
        }
    }
}
impl CarouselOptions {
    fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            !matches!(self.slides_to_scroll, CarouselGroup::Count(0)),
            "Carousel slides_to_scroll must be positive"
        );
        anyhow::ensure!(
            self.drag_threshold.is_finite() && self.drag_threshold >= 0.,
            "Carousel drag threshold must be finite and nonnegative"
        );
        anyhow::ensure!(
            (0.0..=1.0).contains(&self.in_view_threshold),
            "Carousel in-view threshold must be in 0..=1"
        );
        anyhow::ensure!(
            (0.0..=120.0).contains(&self.duration),
            "Carousel duration must be in 0..=120"
        );
        anyhow::ensure!(
            !matches!(self.align, CarouselAlignment::Fraction(value) if !value.is_finite()),
            "Carousel alignment must be finite"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarouselBreakpoint {
    pub min_width: Option<f32>,
    pub max_width: Option<f32>,
    pub reduced_motion: Option<bool>,
    /// The last matching rule replaces the native options.
    pub options: CarouselOptions,
}

#[derive(Clone, Default)]
pub struct CarouselState {
    pub orientation: StateCell<CarouselOrientation>,
    pub options: StateCell<CarouselOptions>,
}
impl CarouselState {
    pub fn new(orientation: CarouselOrientation, options: CarouselOptions) -> Self {
        Self {
            orientation: StateCell::new(orientation),
            options: StateCell::new(options),
        }
    }
}

#[derive(Clone, Default)]
pub struct CarouselProps {
    pub accessible_name: Option<String>,
    pub breakpoints: Vec<CarouselBreakpoint>,
    pub plugins: Vec<Rc<dyn CarouselPlugin>>,
}

/// A native plugin returns its cleanup. Reinitialization runs cleanup before mounting again.
pub trait CarouselPlugin: 'static {
    fn mount(&self, api: &CarouselApi) -> anyhow::Result<Box<dyn FnOnce()>>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarouselEvent {
    Init,
    ReInit,
    Destroy,
    Select,
    Scroll,
    Settle,
    PointerDown,
    PointerUp,
    SlidesInView,
    SlidesChanged,
    Resize,
    SlideFocusStart,
    SlideFocus,
}

pub type CarouselHandler = Rc<dyn Fn(&CarouselApi, CarouselEvent) -> anyhow::Result<()>>;
pub type CarouselApiHandler = Rc<dyn Fn(&CarouselApi) -> anyhow::Result<()>>;

#[derive(Clone, Default)]
pub struct CarouselEvents {
    pub on_api: Option<CarouselApiHandler>,
    pub on_event: Option<CarouselHandler>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CarouselSnapshot {
    pub selected: usize,
    pub previous: usize,
    pub can_scroll_previous: bool,
    pub can_scroll_next: bool,
    pub snaps: Vec<f64>,
    pub progress: f64,
    /// Signed logical translation in CSS pixels, including fractional drag positions.
    pub offset: f64,
    pub slides_in_view: Vec<usize>,
    pub loop_active: bool,
    pub pointer_down: bool,
    pub moving: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarouselNodes {
    pub root: ElementId,
    pub viewport: ElementId,
    pub track: ElementId,
    pub slides: Vec<ElementId>,
}

#[cfg(test)]
mod tests;
