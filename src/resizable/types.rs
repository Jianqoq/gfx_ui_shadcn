use crate::direction::Direction;
use gfx_ui::var::StateCell;
use std::{collections::BTreeMap, rc::Rc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResizableOrientation {
    #[default]
    Horizontal,
    Vertical,
}
impl ResizableOrientation {
    pub(super) fn axis(self, (x, y): (f32, f32)) -> f64 {
        f64::from(match self {
            Self::Horizontal => x,
            Self::Vertical => y,
        })
    }

    pub(super) fn direction(self, direction: Direction) -> gfx_ui::lib::taffy::FlexDirection {
        use gfx_ui::lib::taffy::FlexDirection;
        match (self, direction) {
            (Self::Vertical, _) => FlexDirection::Column,
            (Self::Horizontal, Direction::Ltr) => FlexDirection::Row,
            (Self::Horizontal, Direction::Rtl) => FlexDirection::RowReverse,
        }
    }
}

/// A size in logical pixels, a percentage of the panels' available space, or a relative unit.
/// Percentage values are expressed on the 0–100 scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelLength {
    Px(f64),
    Percent(f64),
    Em(f64),
    Rem(f64),
    Vh(f64),
    Vw(f64),
}
impl PanelLength {
    pub(super) fn validate(self) -> anyhow::Result<()> {
        let (Self::Px(value)
        | Self::Percent(value)
        | Self::Em(value)
        | Self::Rem(value)
        | Self::Vh(value)
        | Self::Vw(value)) = self;
        anyhow::ensure!(
            (0.0..=f64::from(f32::MAX)).contains(&value),
            "Resizable panel sizes must be finite and nonnegative"
        );
        Ok(())
    }

    pub(super) fn percent(self, units: UnitContext) -> Option<f64> {
        let pixels = match self {
            Self::Percent(value) => return Some(super::math::round(value)),
            Self::Px(value) => value,
            Self::Em(value) => value * units.em,
            Self::Rem(value) => value * units.rem,
            Self::Vh(value) => value / 100. * units.viewport.1,
            Self::Vw(value) => value / 100. * units.viewport.0,
        };
        (units.span > 0.).then(|| super::math::round(pixels / units.span * 100.))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct UnitContext {
    pub span: f64,
    pub em: f64,
    pub rem: f64,
    pub viewport: (f64, f64),
}

/// A layout is keyed by the caller's stable panel identifiers.
pub type ResizableLayout = BTreeMap<String, f64>;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanelSize {
    pub as_percentage: f64,
    pub in_pixels: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResizableHitSize {
    pub fine: f32,
    pub coarse: f32,
}
impl Default for ResizableHitSize {
    fn default() -> Self {
        Self {
            fine: 10.,
            coarse: 20.,
        }
    }
}
impl ResizableHitSize {
    pub(super) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.fine.is_finite()
                && self.coarse.is_finite()
                && self.fine >= 0.
                && self.coarse >= 0.,
            "Resizable hit sizes must be finite and nonnegative"
        );
        Ok(())
    }
}

pub struct ResizablePanelGroupProps<'a> {
    pub id: Option<&'a str>,
    pub orientation: ResizableOrientation,
    pub orientation_source: Option<&'a StateCell<ResizableOrientation>>,
    /// Physical document direction. Horizontal RTL lays out authored panels from right to left.
    pub direction: Direction,
    pub direction_source: Option<&'a StateCell<Direction>>,
    pub disabled: bool,
    pub disabled_source: Option<&'a StateCell<bool>>,
    pub disable_cursor: bool,
    pub resize_target_minimum_size: ResizableHitSize,
    /// Choose the coarse hit target when the host uses a coarse pointer device.
    pub coarse_pointer: bool,
    pub default_layout: Option<ResizableLayout>,
    /// Native root-font size for resolving `Rem`. The default is 16 logical pixels.
    pub root_font_size: f64,
}
impl Default for ResizablePanelGroupProps<'_> {
    fn default() -> Self {
        Self {
            id: None,
            orientation: ResizableOrientation::Horizontal,
            orientation_source: None,
            direction: Direction::Ltr,
            direction_source: None,
            disabled: false,
            disabled_source: None,
            disable_cursor: false,
            resize_target_minimum_size: ResizableHitSize::default(),
            coarse_pointer: false,
            default_layout: None,
            root_font_size: 16.,
        }
    }
}

pub type ResizableLayoutHandler = Rc<dyn Fn(&ResizableLayout) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct ResizableGroupEvents {
    pub on_layout_change: Option<ResizableLayoutHandler>,
    pub on_layout_changed: Option<ResizableLayoutHandler>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResizablePanelProps {
    pub id: Option<String>,
    pub default_size: Option<PanelLength>,
    pub min_size: PanelLength,
    pub max_size: PanelLength,
    pub collapsible: bool,
    pub collapsed_size: PanelLength,
    /// Native font size used to resolve `Em`. The default is 16 logical pixels.
    pub font_size: f64,
}
impl Default for ResizablePanelProps {
    fn default() -> Self {
        Self {
            id: None,
            default_size: None,
            min_size: PanelLength::Percent(0.),
            max_size: PanelLength::Percent(100.),
            collapsible: false,
            collapsed_size: PanelLength::Percent(0.),
            font_size: 16.,
        }
    }
}
impl ResizablePanelProps {
    pub(super) fn validate(&self) -> anyhow::Result<()> {
        for length in
            self.default_size
                .into_iter()
                .chain([self.min_size, self.max_size, self.collapsed_size])
        {
            length.validate()?;
        }
        validate_font(self.font_size)
    }
}
pub(super) fn validate_font(value: f64) -> anyhow::Result<()> {
    anyhow::ensure!(
        value > 0. && value <= f64::from(f32::MAX),
        "Resizable font sizes must be positive and finite"
    );
    Ok(())
}

pub type ResizablePanelResizeHandler =
    Rc<dyn Fn(PanelSize, &str, Option<PanelSize>) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct ResizablePanelEvents {
    pub on_resize: Option<ResizablePanelResizeHandler>,
}

#[derive(Clone, Copy, Default)]
pub struct ResizableHandleProps<'a> {
    pub id: Option<&'a str>,
    pub name: Option<&'a str>,
    pub with_handle: bool,
}
