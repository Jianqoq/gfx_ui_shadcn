//! Assemble the picked month's outgoing paint from the same native visual parts.
use super::{CalendarSurface, Caption, MonthView, MonthWidget};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    prelude::*,
    var::State,
};
use std::rc::Rc;

impl<M: CalendarSurface, G: CalendarSurface> MonthWidget<M, G> {
    pub(super) fn configure_motion(
        &mut self,
        ctx: &mut BuildContext,
        view: &Rc<MonthView>,
    ) -> gfx_ui::errors::Result<()> {
        self.caption_host
            .position(relative())
            .width(pct(100.))
            .height(&view.dimension(&self.bindings, |cell| cell))
            .flex_direction(flex_column());
        self.weeks_host
            .position(relative())
            .width(pct(100.))
            .flex_direction(flex_column());
        configure_outgoing(self.outgoing_caption.as_mut());
        self.outgoing_caption.width(pct(100.)).height(pct(100.));
        configure_outgoing(self.outgoing_weeks.as_mut());
        let Some(motion) = &view.motion else {
            return Ok(());
        };
        self.motion_view = Some(view.clone());

        let width = self.motion_width.clone();
        let id = self.weeks_host.id();
        let measured = width.clone();
        self.weeks_host.on_layout_paint_update(ctx, move |event| {
            measured.set_if_changed(event.size(id)?.0);
            Ok(())
        });
        let transition = motion.transition.clone();
        let progress = motion.progress.clone();
        self.caption.root.opacity(&self.bindings.cell(
            [transition.dependency(), progress.dependency()],
            move || {
                if transition.get_ref().is_some() {
                    progress.get_val()
                } else {
                    1.0
                }
            },
        ));
        for (weeks, outgoing) in [
            (self.weeks.as_mut(), false),
            (self.outgoing_weeks.as_mut(), true),
        ] {
            let w = width.clone();
            let progress = motion.progress.clone();
            let transition = motion.transition.clone();
            weeks.surface_mut().translate(&self.bindings.cell(
                [
                    w.dependency(),
                    progress.dependency(),
                    transition.dependency(),
                ],
                move || {
                    let transition = transition.get_ref();
                    let offset = transition.as_ref().map_or(0.0, |transition| {
                        let p = progress.get_val();
                        let fraction = if outgoing { -p } else { 1.0 - p };
                        fraction * transition.direction * w.get_val()
                    });
                    Affine::translate((f64::from(offset), 0.0))
                },
            ));
        }
        Ok(())
    }

    pub(super) fn prepare_motion(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let Some(view) = self.motion_view.clone() else {
            return Ok(());
        };
        let motion = view.motion.as_ref().unwrap();
        let transition = motion.transition.get_ref().clone();
        // Offscreen frames finalize the layout without dispatching native paint hooks.
        if transition.is_some() {
            self.motion_width
                .set_if_changed(ctx.tree.layout(self.weeks_host.id())?.size.width);
        }
        match (&self.drawn_outgoing, &transition) {
            (None, None) => return Ok(()),
            (Some(previous), Some(next)) if Rc::ptr_eq(previous, next) => return Ok(()),
            _ => {}
        }
        self.outgoing_caption
            .handle()
            .clear()
            .map_err(anyhow::Error::new)?;
        self.outgoing_weeks
            .handle()
            .clear()
            .map_err(anyhow::Error::new)?;
        self.drawn_outgoing = transition.clone();
        let outgoing = transition
            .as_ref()
            .and_then(|change| change.outgoing.get(view.index));
        let show = outgoing.is_some_and(|month| month.date.is_some());
        self.weeks_host.clip_children(show);
        self.outgoing_caption.visible(show);
        self.outgoing_weeks.visible(show);
        if let Some(month) = outgoing.filter(|month| month.date.is_some()) {
            let frozen = Rc::new(MonthView {
                index: view.index,
                month: State::new(month.clone()),
                config: view.config.clone(),
                calendar: view.calendar.clone(),
                theme: view.theme.clone(),
                motion: None,
                frozen_selection: Some(transition.as_ref().unwrap().selection.clone()),
            });
            let caption = frozen.clone();
            let progress = motion.progress.clone();
            self.outgoing_caption
                .handle()
                .push_with(move |widget: &mut Box<Caption>, ctx| {
                    widget.configure(ctx, &caption)?;
                    widget
                        .root
                        .opacity(&progress.map(|progress| 1.0 - progress));
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
            Self::mount_weeks(&mut self.outgoing_weeks, &frozen, ctx)?;
        }
        Ok(())
    }
}

fn configure_outgoing(host: &mut DynChildren) {
    host.position(absolute())
        .inset_top(px(0.))
        .inset_left(px(0.))
        .inset_right(px(0.))
        .visible(false)
        .exclude_from_semantics();
    host.set_pointer_events(PointerEvents::None);
    host.interaction_handle().set_enabled(false);
}
