//! Theme-aware loading placeholders with the official two-second opacity pulse.
use crate::{
    animation_cycle::RetainedCycle,
    bindings::Bindings,
    data::{Attributes, Provider},
    motion,
    theme::Theme,
};
use gfx_ui::{
    Brush,
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    props::BorderRadius,
    var::State,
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
#[component(hierarchy:root,initialize:initialize)]
pub struct Skeleton {
    /// The pulsing surface and the direct layout parent of authored children.
    #[child]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    attributes: Option<Provider>,
    #[default(None)]
    cycle: Option<RetainedCycle>,
}
impl Skeleton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let attributes = Provider::new(ctx, self.root.as_ref())?;
        attributes.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "skeleton")),
        )?;
        self.attributes = Some(attributes);
        self.root.display(Display::Block).group_opacity(true);
        let cycle = RetainedCycle::new(ctx, self.root.as_mut(), Duration::from_secs(2))?;
        let phase = cycle.phase.clone();
        self.root.surface_mut().opacity(
            &cycle
                .bindings
                .cell([phase.dependency()], move || pulse(phase.get_val())),
        );
        self.cycle = Some(cycle);
        Ok(())
    }

    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.attributes.as_ref().unwrap().validate(ctx)?;
        self.bindings.clear();
        let tokens = theme.tokens.clone();
        let surface = self.root.surface_mut();
        surface.color(self.bindings.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().muted)
        }));
        let tokens = theme.tokens.clone();
        surface.border_radius(&self.bindings.cell([tokens.dependency()], move || {
            BorderRadius::all(tokens.get_val().radius * 0.8)
        }));
        self.cycle
            .as_ref()
            .unwrap()
            .bind_policy(&self.bindings, &theme.motion);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        data::{DataAttributes, Reading},
        spinner::Spinner,
    };
    use gfx_ui::testing::with_build_context;
    use std::rc::Rc;

    #[test]
    fn loading_slot_markers_belong_to_the_actual_roots_and_allow_authored_overrides() {
        with_build_context(|ctx| {
            let skeleton = DataAttributes::<Skeleton>::build(ctx).unwrap();
            let spinner = Spinner::build(ctx).unwrap();
            let redraw = skeleton.get_base().get_redraw_signal();
            let data = Reading::new(ctx, Rc::downgrade(&redraw));
            let root = skeleton.root.root.surface().id();
            assert_eq!(root, skeleton.id());
            assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("skeleton"));
            assert_eq!(
                data.value(ctx, spinner.root.id(), "slot").as_deref(),
                Some("spinner")
            );
            let authored = State::new(Attributes::default().with("slot", "workspace-preview"));
            skeleton.configure(ctx, &authored).unwrap();
            assert_eq!(
                data.value(ctx, root, "slot").as_deref(),
                Some("workspace-preview")
            );
            authored.set(Attributes::default().without("slot"));
            assert_eq!(data.value(ctx, root, "slot"), None);
            authored.set(Attributes::default());
            assert_eq!(data.value(ctx, root, "slot").as_deref(), Some("skeleton"));
        });
    }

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
