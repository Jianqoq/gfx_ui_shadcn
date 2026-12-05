//! Authored ToggleItem geometry sampled by the shared Motion queue.
use crate::{bindings::Bindings, motion, style::Style, theme::Theme};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    motion::MotionPolicy,
    props::{BorderRadius, BorderWidths},
    var::StateCell,
};

pub(super) struct GeometryMotion<'a> {
    bindings: &'a Bindings,
    owner: ElementId,
    policy: Option<StateCell<MotionPolicy>>,
}

impl<'a> GeometryMotion<'a> {
    pub(super) fn new(
        bindings: &'a Bindings,
        owner: ElementId,
        theme: &Theme,
        mounted: &StateCell<bool>,
        grouped: bool,
    ) -> Self {
        let policy = grouped.then(|| {
            let style = theme.style.clone();
            let motion = theme.motion.clone();
            let mounted = mounted.clone();
            bindings
                .cell(
                    [
                        style.dependency(),
                        motion.dependency(),
                        mounted.dependency(),
                    ],
                    move || {
                        if mounted.get_val() && style.get_val() == Style::Nova {
                            motion.get_val()
                        } else {
                            MotionPolicy::Instant
                        }
                    },
                )
                .as_state()
                .clone()
        });
        Self {
            bindings,
            owner,
            policy,
        }
    }

    pub(super) fn length(&self, ctx: &mut BuildContext, target: &StateCell<f32>) -> StateCell<f32> {
        self.policy.as_ref().map_or_else(
            || target.clone(),
            |policy| motion::bind(ctx, self.owner, self.bindings, target, policy),
        )
    }

    pub(super) fn corners(
        &self,
        ctx: &mut BuildContext,
        target: &StateCell<BorderRadius>,
    ) -> StateCell<BorderRadius> {
        self.sides(
            ctx,
            target,
            |radius| {
                [
                    radius.top_left,
                    radius.top_right,
                    radius.bottom_right,
                    radius.bottom_left,
                ]
            },
            |[top_left, top_right, bottom_right, bottom_left]| BorderRadius {
                top_left,
                top_right,
                bottom_right,
                bottom_left,
            },
        )
    }

    pub(super) fn borders(
        &self,
        ctx: &mut BuildContext,
        target: &StateCell<BorderWidths>,
    ) -> StateCell<BorderWidths> {
        self.sides(
            ctx,
            target,
            |widths| [widths.top, widths.right, widths.bottom, widths.left],
            |widths| {
                // These CSS borders transition between zero and one logical pixel. The
                // visible border keeps a one-pixel minimum at any positive sampled length.
                let [top, right, bottom, left] = widths.map(|w| if w > 0.0 { 1.0 } else { 0.0 });
                BorderWidths {
                    top,
                    right,
                    bottom,
                    left,
                }
            },
        )
    }

    fn sides<T: Copy + PartialEq + 'static>(
        &self,
        ctx: &mut BuildContext,
        target: &StateCell<T>,
        lengths: impl Fn(T) -> [f32; 4] + Copy + 'static,
        combine: impl Fn([f32; 4]) -> T + 'static,
    ) -> StateCell<T> {
        if self.policy.is_none() {
            return target.clone();
        }
        // Each physical CSS side reverses and retargets independently. Only recombine
        // sampled values for the primitive's native geometry setter.
        let sides = [0, 1, 2, 3].map(|index| {
            let input = target.clone();
            let length = self.bindings.cell([target.dependency()], move || {
                lengths(input.get_val())[index]
            });
            self.length(ctx, length.as_state())
        });
        self.bindings
            .cell(sides.each_ref().map(StateCell::dependency), move || {
                combine(sides.each_ref().map(StateCell::get_val))
            })
            .as_state()
            .clone()
    }
}
