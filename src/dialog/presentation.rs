//! Shared popup presentation. The Base controller owns behavior; recipes own geometry and paint.
use std::time::Duration;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Presentation {
    #[default]
    Dialog,
    Command,
    Tooltip,
    Drawer {
        exit_ms: u16,
    },
    Alert {
        small: bool,
    },
    Top,
    Right,
    Bottom,
    Left,
}
impl Presentation {
    pub(crate) const DRAWER_POPUP_EASE: gfx_ui::motion::Ease =
        gfx_ui::motion::Ease::CubicBezier(0.22, 1.0, 0.36, 1.0);
    pub(crate) const DRAWER_OVERLAY_EASE: gfx_ui::motion::Ease =
        gfx_ui::motion::Ease::CubicBezier(0.32, 0.72, 0.0, 1.0);
    pub fn is_sheet(self) -> bool {
        matches!(self, Self::Top | Self::Right | Self::Bottom | Self::Left)
    }
    pub(super) fn sheet_offset(self) -> (f32, f32) {
        match self {
            Self::Top => (0.0, -40.0),
            Self::Right => (40.0, 0.0),
            Self::Bottom => (0.0, 40.0),
            Self::Left => (-40.0, 0.0),
            _ => (0.0, 0.0),
        }
    }
    pub fn is_alert(self) -> bool {
        matches!(self, Self::Alert { .. })
    }
    pub fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
    pub fn split_easing(self) -> bool {
        matches!(self, Self::Drawer { .. })
    }
    pub fn duration(self, exiting: bool) -> Duration {
        if let Self::Drawer { exit_ms } = self {
            return Duration::from_millis(if exiting { u64::from(exit_ms) } else { 450 });
        }
        Duration::from_millis(if self == Self::Tooltip { 150 } else { 100 })
    }
    pub fn sample(self, value: f32, exiting: bool) -> (f32, f32) {
        let elapsed = if exiting { 1.0 - value } else { value };
        let (popup, overlay) = match self {
            Self::Drawer { .. } => (
                crate::motion::sample_curve(Self::DRAWER_POPUP_EASE, elapsed),
                crate::motion::sample_curve(Self::DRAWER_OVERLAY_EASE, elapsed),
            ),
            _ => return (value, value),
        };
        if exiting {
            (1.0 - popup, 1.0 - overlay)
        } else {
            (popup, overlay)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_keyframes_keep_their_authored_duration_and_sample() {
        assert_eq!(
            Presentation::Dialog.duration(false),
            Duration::from_millis(100)
        );
        assert_eq!(Presentation::Dialog.sample(0.4, true), (0.4, 0.4));
    }
}
