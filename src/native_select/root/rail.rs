//! The retained popup rail delegates scrolling to the existing list model.
use super::*;
use crate::{native_select::NativeSelectScrollSnapshot, scrollbar_chrome};
use gfx_ui::elements::ScrollBarY;
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
pub(super) struct PopupRail {
    pub visible: StateCell<bool>,
    syncing: Rc<Cell<bool>>,
}

impl PopupRail {
    pub fn install(
        &self,
        ctx: &mut BuildContext,
        track: &mut Rect,
        bar: &mut ScrollBarY,
        model: &Model,
    ) -> gfx_ui::errors::Result<()> {
        let width = scrollbar_chrome::GUTTER;
        track
            .position(absolute())
            .inset_right(px(0.))
            .inset_top(px(0.))
            .width(px(width))
            .height(pct(100.))
            .color(scrollbar_chrome::TRACK)
            .visible(&self.visible)
            .exclude_from_semantics();
        bar.width(px(width)).height(pct(100.));
        bar.root_mut().preserve_focus_on_pointer();
        bar.background.color(Color::TRANSPARENT);
        scrollbar_chrome::configure(ctx, bar)?;

        let sync = self.syncing.clone();
        let owner = model.context();
        let error = ctx.error_reporter();
        let watch = bar.controller().watch_logical_offset(move |offset| {
            if !sync.get()
                && let Ok(model) = owner.model()
            {
                let delta = f64::from(offset) - model.scroll().snapshot().offset;
                if let Err(failure) = model.user_scroll(delta, false) {
                    error.report(failure);
                }
            }
        });
        ctx.on_unmount(track.id(), move |_| {
            drop(watch);
            Ok(())
        })?;
        Ok(())
    }

    pub fn update(
        &self,
        bar: &mut ScrollBarY,
        open: bool,
        metrics: NativeSelectScrollSnapshot,
    ) -> anyhow::Result<()> {
        let NativeSelectScrollSnapshot {
            offset,
            content_extent,
            viewport_extent,
        } = metrics;
        let visible = open && viewport_extent > 0. && content_extent > viewport_extent;
        self.visible.set_if_changed(visible);
        if !visible {
            return Ok(());
        }
        let width = scrollbar_chrome::GUTTER;
        let viewport = viewport_extent as f32;
        let content = content_extent as f32;
        let controller = bar.controller();
        // Resizing the rail can clamp its offset before the model's current position is
        // copied. Ignore that intermediate value and keep the model's committed scroll.
        self.syncing.set(true);
        let result = (|| {
            if controller.viewport_extent() != viewport || controller.content_extent() != content {
                bar.set_metrics((width, viewport), (width, content), Some((width, viewport)))?;
            }
            // Drag positions between logical pixels represent the same model offset. Setting
            // the controller at that point would cancel its native pointer transaction.
            if controller.logical_offset().round() != offset as f32 {
                controller.set_offset(offset as f32)?;
            }
            Ok(())
        })();
        self.syncing.set(false);
        result
    }
}
