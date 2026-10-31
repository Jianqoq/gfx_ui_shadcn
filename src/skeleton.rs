//! Theme-aware loading placeholders with the official two-second opacity pulse.
use crate::{animation_cycle, bindings::Bindings, motion, theme::Theme};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    macros::component,
    props::BorderRadius,
};
use std::time::Duration;
// CSS applies cubic-bezier(.4,0,.6,1) to each half of the pulse, not to its whole period.
fn pulse(phase: f32) -> f32 {
    let descending = phase < 0.5;
    let time = if descending {
        phase * 2.0
    } else {
        (phase - 0.5) * 2.0
    };
    let eased = motion::ease(time, 0.4, 0.6);
    if descending {
        1.0 - 0.5 * eased
    } else {
        0.5 + 0.5 * eased
    }
}
#[component(hierarchy:root {content},initialize:initialize)]
pub struct Skeleton {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Skeleton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.drop_events(ctx)?;
        self.bindings.clear();
        self.drop_animations(ctx)?;
        let t = theme.tokens.clone();
        self.root.color(
            self.bindings
                .value([t.dependency()], move || Brush::Solid(t.get_val().muted)),
        );
        let t = theme.tokens.clone();
        self.root
            .border_radius(&self.bindings.cell([t.dependency()], move || {
                BorderRadius::all(t.get_val().radius * 0.8)
            }));
        let phase = animation_cycle::bind(
            ctx,
            self.root.as_mut(),
            &self.bindings,
            &theme.motion,
            Duration::from_secs(2),
        );
        self.root.opacity(
            &self
                .bindings
                .cell([phase.dependency()], move || pulse(phase.get_val())),
        );
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pulse_has_the_css_extrema_and_each_half_has_its_own_timing_function() {
        for (phase, expected) in [
            (0.0, 1.0),
            (0.25, 0.75),
            (0.5, 0.5),
            (0.75, 0.75),
            (1.0, 1.0),
        ] {
            assert!((pulse(phase) - expected).abs() < 0.00001);
        }
        for i in 0..100 {
            assert!((pulse(i as f32 / 100.0) - pulse(1.0 - i as f32 / 100.0)).abs() < 0.00001);
        }
    }
}
