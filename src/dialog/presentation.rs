//! Shared popup presentation. The Base controller owns behavior; recipes own geometry and paint.
use std::time::Duration;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Presentation {
    #[default]
    Dialog,
    Command,
    Tooltip,
    Alert {
        small: bool,
    },
    Top,
    Right,
    Bottom,
    Left,
}
impl Presentation {
    pub fn is_sheet(self) -> bool {
        matches!(self, Self::Top | Self::Right | Self::Bottom | Self::Left)
    }
    pub fn is_alert(self) -> bool {
        matches!(self, Self::Alert { .. })
    }
    pub fn vertical(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
    pub fn duration(self) -> Duration {
        Duration::from_millis(if self.is_sheet() {
            200
        } else if self == Self::Tooltip {
            150
        } else {
            100
        })
    }
    pub fn sample(self, value: f32, exiting: bool) -> (f32, f32) {
        if !self.is_sheet() {
            return (value, value);
        }
        let elapsed = if exiting { 1.0 - value } else { value };
        let popup = crate::motion::standard(elapsed);
        let overlay = crate::motion::standard((elapsed * 200.0 / 150.0).clamp(0.0, 1.0));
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
    fn sheet_popup_and_overlay_keep_their_distinct_official_timing_and_exit_waits_for_the_popup() {
        for side in [
            Presentation::Top,
            Presentation::Right,
            Presentation::Bottom,
            Presentation::Left,
        ] {
            assert_eq!(side.duration(), Duration::from_millis(200));
            assert_eq!(side.sample(0.0, false), (0.0, 0.0));
            assert_eq!(side.sample(1.0, false), (1.0, 1.0));
            assert!(
                (side.sample(0.5, false).0 - 0.7755613).abs() < 0.00001,
                "Tailwind ease-in-out is the pinned cubic-bezier(.4,0,.2,1), not the CSS keyword"
            );
            let (popup, overlay) = side.sample(0.75, false);
            assert!(popup > 0.8 && popup < 1.0);
            assert_eq!(overlay, 1.0);
            let (exit_popup, exit_overlay) = side.sample(0.25, true);
            assert!((exit_popup - (1.0 - popup)).abs() < 0.00001);
            assert_eq!(exit_overlay, 0.0);
            assert_eq!(side.sample(0.0, true), (0.0, 0.0));
        }
        assert_eq!(Presentation::Dialog.duration(), Duration::from_millis(100));
        assert_eq!(Presentation::Dialog.sample(0.4, true), (0.4, 0.4));
    }
}
