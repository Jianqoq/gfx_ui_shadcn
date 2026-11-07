use super::super::{SwipeDirection, model::Stack};
use crate::motion;
use gfx_ui::lib::peniko::kurbo::Affine;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    x: f32,
    y: f32,
    scale: f32,
}
impl Pose {
    pub fn new(stack: Stack, gap: f32, entered: bool, drag: (f32, f32)) -> Self {
        let lift = if stack.position.top() { 1.0 } else { -1.0 };
        let height = stack.target_height();
        let mut pose = Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
        };
        if !entered {
            pose.y = -lift * height;
            return pose;
        }
        if stack.expanded {
            pose.y = lift * stack.offset;
        } else if stack.index != 0 {
            pose.y = lift * gap * stack.index as f32;
            pose.scale = (1.0 - 0.05 * stack.index as f32).max(0.0);
        }
        if stack.ending {
            if let Some((direction, (x, y))) = stack.swipe {
                pose.x += x;
                pose.y += y;
                match direction {
                    SwipeDirection::Up => pose.y -= height,
                    SwipeDirection::Down => pose.y += height,
                    SwipeDirection::Left => pose.x -= stack.width,
                    SwipeDirection::Right => pose.x += stack.width,
                }
            } else if stack.index == 0 || stack.expanded {
                pose.y -= lift * height;
            } else {
                pose.y = 0.4 * height;
                pose.scale = 1.0;
            }
        } else {
            pose.x += drag.0 * pose.scale;
            pose.y += drag.1 * pose.scale;
        }
        pose
    }

    pub fn affine(self, width: f32, height: f32) -> Affine {
        let s = f64::from(self.scale);
        Affine::new([
            s,
            0.0,
            0.0,
            s,
            f64::from(self.x) + (1.0 - s) * f64::from(width) * 0.5,
            f64::from(self.y) + (1.0 - s) * f64::from(height) * 0.5,
        ])
    }
}
impl motion::Value for Pose {
    type Ramp = (Self, Self);
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (start, end)
    }
    fn sample((a, b): Self::Ramp, p: f32) -> Self {
        Self {
            x: <f32 as motion::Value>::sample((a.x, b.x), p),
            y: <f32 as motion::Value>::sample((a.y, b.y), p),
            scale: <f32 as motion::Value>::sample((a.scale, b.scale), p),
        }
    }
}
