use super::{ToastPhase, ToastSwipe};
use crate::motion;
use crate::toast::state::Stack;
use gfx_ui::lib::peniko::kurbo::Affine;

pub(super) const GAP: f32 = 12.0;
pub(super) const CURVE: gfx_ui::motion::Ease =
    gfx_ui::motion::Ease::CubicBezier(0.22, 1.0, 0.36, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}
impl Default for Pose {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
        }
    }
}
impl Pose {
    pub fn for_stack(
        stack: Stack,
        height: f32,
        width: f32,
        offset: (f32, f32),
        entered: bool,
    ) -> Self {
        let exit = height.max(1.0) * 1.5;
        if !entered && stack.phase == ToastPhase::Starting {
            return Self {
                y: exit,
                ..Self::default()
            };
        }
        let mut x = offset.0;
        let mut y = offset.1;
        let mut scale = 1.0;
        if stack.expanded {
            y -= stack.offset + stack.index as f32 * GAP;
        } else {
            scale = (1.0 - stack.index as f32 * 0.1).max(0.0);
            y -= stack.index as f32 * GAP + (1.0 - scale) * height;
        }
        if stack.phase == ToastPhase::Ending {
            match stack.swipe {
                Some(ToastSwipe::Down) => {
                    y = offset.1 + exit;
                    x = 0.0;
                }
                Some(ToastSwipe::Up) => {
                    y = offset.1 - exit;
                    x = 0.0;
                }
                Some(ToastSwipe::Left) => {
                    x -= width * 1.5;
                }
                Some(ToastSwipe::Right) => {
                    x += width * 1.5;
                }
                None if !stack.limited => {
                    x = 0.0;
                    y = exit;
                }
                None => {}
            }
            scale = 1.0;
        }
        Self { x, y, scale }
    }
    pub fn affine(self, width: f32, height: f32) -> Affine {
        let s = f64::from(self.scale);
        Affine::new([
            s,
            0.0,
            0.0,
            s,
            f64::from(self.x) + (1.0 - s) * f64::from(width) / 2.0,
            f64::from(self.y) + (1.0 - s) * f64::from(height),
        ])
    }
}
impl motion::Value for Pose {
    type Ramp = (Self, Self);
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (start, end)
    }
    fn sample((start, end): Self::Ramp, progress: f32) -> Self {
        Self {
            x: <f32 as motion::Value>::sample((start.x, end.x), progress),
            y: <f32 as motion::Value>::sample((start.y, end.y), progress),
            scale: <f32 as motion::Value>::sample((start.scale, end.scale), progress),
        }
    }
}
