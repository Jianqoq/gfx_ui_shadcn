use gfx_ui_shadcn::{
    collapsible::{Collapsible, CollapsibleContent},
    gfx_ui::{
        Command,
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        lib::taffy::{Dimension, LengthPercentage},
        motion::{Ease, MotionPolicy},
        var::StateCell,
    },
};
use std::time::Duration;

// The capture seeks fractional positions of a linear track. Leave time for actual native
// layout and input before seeking, including on a busy validation machine.
const DURATION: Duration = Duration::from_secs(3);

pub fn enabled() -> bool {
    std::env::var("SHADCN_CASE").as_deref() == Ok("width")
}

pub fn configure(
    ctx: &mut BuildContext,
    root: &mut Collapsible,
    panel: &mut CollapsibleContent,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let expanded = StateCell::new(Dimension::length(240.0));
    root.width(&expanded).pad(LengthPercentage::length(0.0));
    panel
        .pad_top(LengthPercentage::length(6.0))
        .pad_right(LengthPercentage::length(8.0))
        .pad_bottom(LengthPercentage::length(10.0))
        .pad_left(LengthPercentage::length(12.0));
    panel.configure_width_transition(
        ctx,
        Dimension::auto(),
        &StateCell::new(MotionPolicy::Animated(DURATION)),
        DURATION,
        Ease::Linear,
    )?;
    panel.configure::<Rect, _>(ctx, &root.context(), Default::default(), |body, _| {
        body.height(Dimension::length(48.0))
            .automation_id("width-body");
        Ok(())
    })?;
    let id = panel.id();
    let owner = root.id();
    ctx.register_command(
        owner,
        &Command::new("collapsible.resize", "Resize container", move |_| {
            expanded.set(Dimension::length(180.0));
            Ok(())
        }),
    )?;
    for (key, time) in [
        ("collapsible.midpoint", DURATION / 2),
        ("collapsible.finish", DURATION),
    ] {
        ctx.register_command(
            owner,
            &Command::new(key, "Seek panel Motion", move |event| {
                let ctx = event.build_context()?;
                // Install the measured target before seeking the new playhead.
                ctx.motion_manager.update_animations()?;
                let track = ctx.motion_manager.get_component_animations(&id)[0];
                ctx.motion_manager.pause_animation(track);
                ctx.motion_manager
                    .get_mut(track)
                    .expect("width track")
                    .seek(time);
                ctx.motion_manager.update_animations()?;
                event.request_redraw();
                Ok(())
            }),
        )?;
    }
    Ok(())
}
