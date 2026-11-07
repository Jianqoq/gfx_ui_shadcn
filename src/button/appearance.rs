//! A native Button resolves the official recipe before consulting an application style.
use super::{ButtonSize, ButtonVariant};
use crate::{
    style::{ButtonMetrics, ControlColors},
    theme::Mode,
};
use gfx_ui::var::Dependency;

/// Effective native state. Keyboard focus indication and actual focus are separate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ButtonVisualState {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub mode: Mode,
    pub hovered: bool,
    pub pressed: bool,
    pub focused: bool,
    pub focus_visible: bool,
    pub disabled: bool,
    pub expanded: bool,
    pub invalid: bool,
}

/// Resolved native geometry, including the recipe's per-side icon padding.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonLayout {
    pub height: f32,
    pub padding_left: f32,
    pub padding_right: f32,
    pub gap: f32,
    pub font: f32,
    pub line: f32,
    pub icon: f32,
    pub radius: f32,
    pub square: bool,
}
impl ButtonLayout {
    pub(super) fn from_recipe(
        size: ButtonSize,
        metrics: ButtonMetrics,
        leading: bool,
        trailing: bool,
    ) -> Self {
        let padding = |has_icon| {
            if metrics.square {
                0.0
            } else if has_icon {
                if matches!(size, ButtonSize::Xs | ButtonSize::Sm) {
                    6.0
                } else {
                    8.0
                }
            } else {
                metrics.padding
            }
        };
        Self {
            height: metrics.height,
            padding_left: padding(leading),
            padding_right: padding(trailing),
            gap: metrics.gap,
            font: metrics.font,
            line: metrics.line,
            icon: metrics.icon,
            radius: metrics.radius,
            square: metrics.square,
        }
    }

    pub(super) fn validate(self) -> anyhow::Result<()> {
        for (name, value, positive) in [
            ("height", self.height, true),
            ("padding_left", self.padding_left, false),
            ("padding_right", self.padding_right, false),
            ("gap", self.gap, false),
            ("font", self.font, true),
            ("line", self.line, true),
            ("icon", self.icon, false),
            ("radius", self.radius, false),
        ] {
            anyhow::ensure!(
                value.is_finite() && if positive { value > 0.0 } else { value >= 0.0 },
                "Invalid Button style {name}: {value}"
            );
        }
        Ok(())
    }
}

/// An instance-local style. The default implementations preserve the resolved theme values.
///
/// Methods must be side-effect-free. Colors react to theme and visual state. Geometry
/// reacts to theme, recipe size and declared application metrics dependencies. Hover, press
/// and focus do not resolve geometry.
pub trait ButtonStyle: 'static {
    /// Additional application state read by colors. Changes retarget paint without relayout.
    fn color_dependencies(&self) -> Vec<Dependency> {
        Vec::new()
    }

    /// Additional application state read by metrics. Kept separate from paint dependencies
    /// so recoloring and pointer input cannot accidentally invalidate text or layout.
    fn metrics_dependencies(&self) -> Vec<Dependency> {
        Vec::new()
    }

    fn colors(&self, _state: ButtonVisualState, base: ControlColors) -> ControlColors {
        base
    }

    fn metrics(&self, _size: ButtonSize, base: ButtonLayout) -> ButtonLayout {
        base
    }
}
