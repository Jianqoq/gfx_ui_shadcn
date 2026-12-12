//! Native popup timelines and the root's dynamic slot share the open and exit lifecycle.
use super::{DialogChangeReason, DialogContext, model::Model, movement::Movement};
use crate::popup_retirement::PopupRetirements;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger},
    elements::{DynMutationOutcome, DynMutationTicket, DynSlotHandle},
    ids::ElementId,
    interaction::{PointerDevice, component_event::ActivationSource},
    motion::{
        Ease, MotionPolicy,
        binding::{NumberMotion, property::Keyframe},
    },
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
    time::Duration,
};

mod sheet_motion;
#[cfg(test)]
mod sheet_tests;
use sheet_motion::{PanelTrack, SheetMotion};

pub(super) type Factory<P> =
    Rc<dyn Fn(&DynSlotHandle, DialogContext<P>, u64) -> anyhow::Result<DynMutationTicket>>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogStatus {
    #[default]
    Closed,
    Mounting,
    Entering,
    Open,
    Exiting,
    Held,
    Removing,
    Failed,
}
pub(super) struct Lifecycle {
    pub phase: Cell<DialogStatus>,
    pub slot: RefCell<Option<DynSlotHandle>>,
    pub popup: Cell<Option<ElementId>>,
    pub surface: Cell<Option<ElementId>>,
    pub retirements: RefCell<Weak<PopupRetirements>>,
    pub movement: RefCell<Option<Movement>>,
    pub scope_pending: Cell<bool>,
    pub(super) mount_observed: Cell<bool>,
    entry_retry: RefCell<Option<FrameCallbackTrigger>>,
    pub dismiss_options: Cell<Option<gfx_ui::scene::event_ctx::DismissScopeOptions>>,
    pub initial_focus: Cell<gfx_ui::scene::focus_scope::FocusScopeInitialFocus>,
    pub serial: Cell<u64>,
    pub progress: gfx_ui::var::StateCell<f32>,
    pub overlay_progress: gfx_ui::var::StateCell<f32>,
    pub sheet_translation: StateCell<(f32, f32)>,
    drawer_start: Cell<(f32, f32)>,
    pub instant_source: RefCell<Option<gfx_ui::var::StateCell<bool>>>,
    pub show_close: gfx_ui::var::StateCell<bool>,
    pub present: gfx_ui::var::StateCell<bool>,
    animation: RefCell<Option<NumberMotion>>,
    sheet_motion: RefCell<Option<SheetMotion>>,
    animation_serial: Cell<u64>,
    animation_done: Cell<Option<u64>>,
    completion: Cell<Option<bool>>,
    pub keep_mounted: Rc<Cell<bool>>,
    open_completed: Cell<bool>,
    opened: Cell<bool>,
    pub reason: StateCell<DialogChangeReason>,
    pub source: Cell<Option<ActivationSource>>,
    pub opening_device: Cell<Option<PointerDevice>>,
    pub(super) scope_options: Cell<Option<gfx_ui::scene::focus_scope::FocusScopeOptions>>,
}
impl Default for Lifecycle {
    fn default() -> Self {
        Self {
            phase: Cell::new(DialogStatus::Closed),
            slot: RefCell::default(),
            popup: Cell::new(None),
            surface: Cell::new(None),
            retirements: RefCell::default(),
            movement: RefCell::default(),
            scope_pending: Cell::new(false),
            mount_observed: Cell::new(false),
            entry_retry: RefCell::default(),
            dismiss_options: Cell::new(None),
            initial_focus: Cell::new(
                gfx_ui::scene::focus_scope::FocusScopeInitialFocus::FirstTabbable,
            ),
            serial: Cell::new(0),
            progress: gfx_ui::var::StateCell::new(0.0),
            overlay_progress: gfx_ui::var::StateCell::new(0.0),
            sheet_translation: StateCell::new((0.0, 0.0)),
            drawer_start: Cell::new((0.0, 0.0)),
            instant_source: RefCell::default(),
            show_close: gfx_ui::var::StateCell::new(true),
            present: gfx_ui::var::StateCell::new(false),
            animation: RefCell::default(),
            sheet_motion: RefCell::default(),
            animation_serial: Cell::new(0),
            animation_done: Cell::new(None),
            completion: Cell::new(None),
            keep_mounted: Rc::new(Cell::new(false)),
            open_completed: Cell::new(false),
            opened: Cell::new(false),
            reason: StateCell::new(DialogChangeReason::None),
            source: Cell::new(None),
            opening_device: Cell::new(None),
            scope_options: Cell::new(None),
        }
    }
}
impl<P: Clone + 'static> DialogContext<P> {
    pub fn status(&self) -> DialogStatus {
        self.model()
            .map_or(DialogStatus::Closed, |m| m.0.lifecycle.phase.get())
    }
}
impl<P: Clone + 'static> Model<P> {
    pub(super) fn init_entry_retry(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let weak = self.context();
        let retry = ctx.frame_callback(owner, move || {
            if let Ok(model) = weak.model() {
                model.invalidate();
            }
            Ok(())
        })?;
        self.0.lifecycle.entry_retry.replace(Some(retry));
        Ok(())
    }

    pub fn init_timeline(&self, ctx: &mut BuildContext, owner: ElementId) {
        let weak = self.context();
        let done = self.context();
        let (id, trigger) = ctx
            .motion_manager
            .binding(owner, Duration::from_millis(100))
            .property(
                [
                    Keyframe {
                        time: 0.0,
                        value: 0.0.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: 1.0.into(),
                    },
                ],
                move |value| {
                    if let Ok(m) = weak.model() {
                        m.sample_progress(value);
                    }
                },
            )
            .on_complete(move || {
                if let Ok(m) = done.model() {
                    if m.0.presentation.get_val().is_sheet() {
                        m.complete_sheet_track(PanelTrack::Opacity);
                    } else {
                        m.mark_animation_done();
                    }
                }
            })
            .build_with_trigger();
        ctx.motion_manager.pause_animation(id);
        self.0.lifecycle.animation.replace(Some(trigger));
    }
    pub(super) fn rebind_sheet_motion(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        was_sheet: bool,
    ) {
        let presentation = self.0.presentation.get_val();
        let is_sheet = presentation.is_sheet();
        if was_sheet == is_sheet {
            return;
        }
        let l = &self.0.lifecycle;
        {
            let mut sheet = l.sheet_motion.borrow_mut();
            let (x, y) = presentation.sheet_offset();
            let remaining = 1.0 - l.progress.get_val();
            let offset = (x * remaining, y * remaining);
            match sheet.as_ref() {
                Some(sheet) => {
                    sheet.reset(l.progress.get_val(), l.overlay_progress.get_val(), offset)
                }
                None if is_sheet => {
                    l.sheet_translation.set_if_changed(offset);
                    let weak = self.context();
                    *sheet = Some(SheetMotion::new(
                        ctx,
                        owner,
                        l.progress.clone(),
                        l.overlay_progress.clone(),
                        l.sheet_translation.clone(),
                        move || {
                            if let Ok(model) = weak.model() {
                                model.complete_sheet_track(PanelTrack::Translation);
                            }
                        },
                    ));
                }
                None => {}
            }
        }
        // Reusing the public root with another recipe preserves the existing lifecycle owner.
        match l.phase.get() {
            DialogStatus::Entering => self.transition(true),
            DialogStatus::Exiting => self.transition(false),
            _ => {}
        }
    }
    pub(super) fn cancel_timeline(&self) {
        let l = &self.0.lifecycle;
        if let Some(track) = l.animation.borrow().as_ref() {
            track.cancel();
        }
        if let Some(sheet) = l.sheet_motion.borrow().as_ref() {
            sheet.cancel_auxiliary();
        }
    }
    fn sample_progress(&self, value: f32) {
        let l = &self.0.lifecycle;
        let presentation = self.0.presentation.get_val();
        if presentation.is_sheet() {
            l.sheet_motion
                .borrow()
                .as_ref()
                .unwrap()
                .sample_panel(value);
            return;
        }
        let exiting = l.phase.get() == DialogStatus::Exiting;
        let (mut popup, mut overlay) = presentation.sample(value, exiting);
        if matches!(presentation, super::Presentation::Drawer { .. }) {
            let (start_popup, start_overlay) = l.drawer_start.get();
            if exiting {
                popup *= start_popup;
                overlay *= start_overlay;
            } else {
                popup = start_popup + (1.0 - start_popup) * popup;
                overlay = start_overlay + (1.0 - start_overlay) * overlay;
            }
        }
        gfx_ui::var::batch(|| {
            l.progress.set_if_changed(popup);
            l.overlay_progress.set_if_changed(overlay);
        });
    }
    fn mark_animation_done(&self) {
        let l = &self.0.lifecycle;
        l.animation_done.set(Some(l.animation_serial.get()));
        self.invalidate();
    }
    fn complete_sheet_track(&self, track: PanelTrack) {
        if self.0.presentation.get_val().is_sheet()
            && self
                .0
                .lifecycle
                .sheet_motion
                .borrow()
                .as_ref()
                .unwrap()
                .complete(track)
        {
            self.mark_animation_done();
        }
    }
    fn sync_sheet_exit_translation(&self) {
        let l = &self.0.lifecycle;
        let presentation = self.0.presentation.get_val();
        if !presentation.is_sheet()
            || !matches!(l.phase.get(), DialogStatus::Exiting | DialogStatus::Held)
        {
            return;
        }
        // During entry the translate target remains zero even when the layout anchor changes.
        // During exit CSS computes a new vector, leaving opacity and backdrop untouched.
        if let Some(done) = l
            .sheet_motion
            .borrow()
            .as_ref()
            .unwrap()
            .retarget_exit_translation(presentation.sheet_offset(), self.use_instant_motion(false))
        {
            l.animation_done.set(done.then(|| l.animation_serial.get()));
            self.invalidate();
        }
    }
    fn use_instant_motion(&self, open: bool) -> bool {
        let l = &self.0.lifecycle;
        self.0.theme.motion.get_val() == MotionPolicy::Instant
            || l.instant_source
                .borrow()
                .as_ref()
                .is_some_and(StateCell::get_val)
            || (self.0.kind.get() == super::PopupKind::Tooltip
                && (self.0.passive.instant.get()
                    || (!open && l.reason.get_val() == DialogChangeReason::None)))
    }
    fn transition(&self, open: bool) {
        let l = &self.0.lifecycle;
        l.animation_serial
            .set(l.animation_serial.get().wrapping_add(1));
        l.animation_done.set(None);
        l.phase.set(if open {
            DialogStatus::Entering
        } else {
            DialogStatus::Exiting
        });
        let instant = self.use_instant_motion(open);
        let presentation = self.0.presentation.get_val();
        let (from, to) = if open { (0.0, 1.0) } else { (1.0, 0.0) };
        if presentation.is_sheet() {
            let offset = if open {
                (0.0, 0.0)
            } else {
                presentation.sheet_offset()
            };
            let sheet = l.sheet_motion.borrow();
            let track = l.animation.borrow();
            if sheet
                .as_ref()
                .unwrap()
                .transition(track.as_ref(), to, offset, instant)
            {
                l.animation_done.set(Some(l.animation_serial.get()));
            }
            self.invalidate();
            return;
        }
        l.drawer_start
            .set((l.progress.get_val(), l.overlay_progress.get_val()));
        self.sample_progress(from);
        if instant {
            self.cancel_timeline();
            self.sample_progress(to);
            l.animation_done.set(Some(l.animation_serial.get()));
        } else if let Some(track) = l.animation.borrow().as_ref() {
            track.animate(
                if self.0.presentation.get_val().split_easing() {
                    Ease::Linear
                } else {
                    crate::motion::CSS_EASE
                },
                presentation.duration(!open),
                Duration::ZERO,
                [
                    Keyframe {
                        time: 0.0,
                        value: from.into(),
                    },
                    Keyframe {
                        time: 1.0,
                        value: to.into(),
                    },
                ],
            );
        }
        self.invalidate();
    }
    pub fn mounted<E>(
        &self,
        serial: u64,
        event: &mut gfx_ui::scene::event_ctx::EventCtx<E>,
    ) -> anyhow::Result<()> {
        let l = &self.0.lifecycle;
        if !self.0.alive.get()
            || l.serial.get() != serial
            || !self.effective_open()
            || l.phase.get() != DialogStatus::Mounting
        {
            return Ok(());
        }
        l.mount_observed.set(true);
        self.prepare_scopes(&mut event.build_context()?);
        Ok(())
    }

    pub(super) fn prepare_scopes(&self, ctx: &mut BuildContext) {
        self.enter_prepared(ctx);
        self.sync_dismiss_scope(ctx);
    }

    fn enter_prepared(&self, ctx: &mut BuildContext) {
        let l = &self.0.lifecycle;
        if !l.mount_observed.get()
            || !self.0.alive.get()
            || !self.effective_open()
            || l.phase.get() != DialogStatus::Mounting
        {
            return;
        }
        if let Some(popup) = l.popup.get() {
            if !self.is_passive() {
                // The outer popup can mount before nested body factories commit. Select
                // initial focus once those native children can enter the same Tab order.
                if ctx.has_pending_widget_mutations() {
                    // The mutation queue can drain before recording consumes the redraw bit.
                    // Retain a coalesced next-frame request until preparation can enter.
                    if let Some(retry) = l.entry_retry.borrow().as_ref() {
                        retry.request();
                    }
                    return;
                }
                if let Some(retry) = l.entry_retry.borrow().as_ref() {
                    retry.cancel();
                }
                let options = self.entry_scope_options(popup, ctx.focused_element());
                if !ctx.activate_focus_scope_with_options(popup, options) {
                    return;
                }
                l.scope_pending.set(true);
                l.scope_options.set(Some(options));
            }
            l.mount_observed.set(false);
            l.opened.set(true);
            let presentation = self.0.presentation.get_val();
            if presentation.is_sheet() {
                // The first physical entry uses the current anchor, even after queued side changes.
                l.sheet_motion.borrow().as_ref().unwrap().reset(
                    0.0,
                    0.0,
                    presentation.sheet_offset(),
                );
            }
            self.transition(true);
        }
    }
    pub fn removed(&self, serial: u64) {
        let l = &self.0.lifecycle;
        if !self.0.alive.get() || l.serial.get() != serial {
            return;
        }
        l.popup.set(None);
        l.surface.set(None);
        l.mount_observed.set(false);
        if let Some(retry) = l.entry_retry.borrow().as_ref() {
            retry.cancel();
        }
        if self.0.presentation.get_val().is_sheet() {
            self.cancel_timeline();
        }
        self.clear_movement();
        l.dismiss_options.set(None);
        l.scope_options.set(None);
        self.0.popup_semantics.borrow_mut().take();
        self.0.inline_point.take();
        l.phase.set(DialogStatus::Closed);
        l.animation_done.set(None);
        if l.opened.replace(false) {
            l.completion.set(Some(false));
        }
        self.invalidate();
    }
    fn remove(&self) -> anyhow::Result<()> {
        let l = &self.0.lifecycle;
        if matches!(l.phase.get(), DialogStatus::Closed | DialogStatus::Removing) {
            return Ok(());
        }
        let slot = l
            .slot
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Dialog is not mounted"))?;
        let ticket = slot.clear()?;
        l.phase.set(DialogStatus::Removing);
        if let Some(surface) = l.surface.get()
            && let Some(retirements) = l.retirements.borrow().upgrade()
        {
            retirements.track(surface, &ticket);
        }
        self.cancel_movement();
        let serial = l.serial.get();
        let weak = self.context();
        ticket.on_complete(move |outcome| {
            if let Ok(m) = weak.model()
                && m.0.lifecycle.serial.get() == serial
            {
                if matches!(outcome, DynMutationOutcome::Rejected { .. }) {
                    m.0.lifecycle.phase.set(DialogStatus::Failed);
                }
                m.invalidate();
            }
        });
        Ok(())
    }
    pub fn force_unmount(&self) -> anyhow::Result<()> {
        self.cancel_timeline();
        self.remove()
    }
    pub fn requires_document_scroll_lock(&self) -> bool {
        self.0.alive.get()
            && self.effective_open()
            && self.effective_modal() == super::DialogModal::Modal
            && !self.is_passive()
            && self.0.lifecycle.phase.get() != DialogStatus::Failed
    }
    pub fn prepare(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if !self.0.alive.get() {
            return Ok(());
        }
        let l = &self.0.lifecycle;
        let open = self.effective_open();
        // Removal commits top-down. Keep the closing menu's already queued descendants alive
        // until their candidate batches have settled, including a quick open/Escape sequence.
        let can_remove = !self.0.kind.get().menu() || !ctx.has_pending_widget_mutations();
        if !open {
            l.open_completed.set(false);
        } else {
            // Base synchronizes this flag to false while open, including canceled closes and
            // application-owned state changes that bypass an imperative open proposal.
            l.keep_mounted.set(false);
        }
        match l.phase.get() {
            DialogStatus::Closed if open => {
                let presentation = self.0.presentation.get_val();
                if presentation.is_sheet() {
                    l.sheet_motion.borrow().as_ref().unwrap().reset(
                        0.0,
                        0.0,
                        presentation.sheet_offset(),
                    );
                } else if matches!(presentation, super::Presentation::Drawer { .. }) {
                    l.progress.set_if_changed(0.0);
                    l.overlay_progress.set_if_changed(0.0);
                }
                let factory = self
                    .0
                    .factory
                    .borrow()
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("Dialog requires a content factory"))?;
                let slot = l
                    .slot
                    .borrow()
                    .clone()
                    .ok_or_else(|| anyhow::anyhow!("Dialog owner has not mounted"))?;
                let serial = l.serial.get().wrapping_add(1);
                l.serial.set(serial);
                l.present.set(true);
                l.phase.set(DialogStatus::Mounting);
                l.opened.set(false);
                l.mount_observed.set(false);
                let weak = self.context();
                factory(&slot, weak.clone(), serial)?.on_complete(move |outcome| {
                    if let Ok(m) = weak.model()
                        && m.0.lifecycle.serial.get() == serial
                    {
                        if matches!(outcome, DynMutationOutcome::Rejected { .. }) {
                            m.0.lifecycle.phase.set(DialogStatus::Failed);
                            m.clear_movement();
                        }
                        m.invalidate();
                    }
                });
            }
            DialogStatus::Mounting if !open => {
                l.present.set(false);
                if can_remove {
                    self.remove()?;
                }
            }
            DialogStatus::Entering | DialogStatus::Open if !open => {
                if let Some(popup) = l.popup.get() {
                    // Release isolation at exit-start. A final-focus resolver must run only at
                    // actual unmount, including held exits and a deliberate focus change during it.
                    ctx.suspend_focus_scope(
                        popup,
                        gfx_ui::scene::focus_scope::FocusScopeReturnFocus::None,
                    );
                }
                self.transition(false);
            }
            DialogStatus::Exiting | DialogStatus::Held if open => {
                if !self.is_passive()
                    && let Some(popup) = l.popup.get()
                {
                    let options = self.entry_scope_options(popup, ctx.focused_element());
                    if ctx.activate_focus_scope_with_options(popup, options) {
                        l.scope_options.set(Some(options));
                        l.scope_pending.set(true);
                    }
                }
                self.transition(true);
            }
            DialogStatus::Failed if !open => l.phase.set(DialogStatus::Closed),
            _ => {}
        }
        self.sync_sheet_exit_translation();
        if open && matches!(l.phase.get(), DialogStatus::Entering | DialogStatus::Open) {
            if self.is_passive() {
                if l.scope_pending.replace(false)
                    && let Some(popup) = l.popup.get()
                {
                    ctx.suspend_focus_scope(
                        popup,
                        gfx_ui::scene::focus_scope::FocusScopeReturnFocus::None,
                    );
                    ctx.deactivate_focus_scope(popup);
                    l.scope_options.set(None);
                }
                return self.finish_transition(can_remove);
            }
            if !l.scope_pending.get()
                && self.0.kind.get() == super::PopupKind::Popover
                && let Some(popup) = l.popup.get()
            {
                let options = self.entry_scope_options(popup, ctx.focused_element());
                if ctx.activate_focus_scope_with_options(popup, options) {
                    l.scope_pending.set(true);
                    l.scope_options.set(Some(options));
                }
            }
            let options = self.live_scope_options();
            if l.scope_options.get() != Some(options)
                && let Some(popup) = l.popup.get()
                && ctx.activate_focus_scope_with_options(popup, options)
            {
                // Reuse the resolved entry policy. Live mode, dismissal and trigger/Tab-anchor
                // changes update atomically without rerunning initial-focus user callbacks.
                l.scope_options.set(Some(options));
            }
        }
        self.finish_transition(can_remove)
    }
    fn finish_transition(&self, can_remove: bool) -> gfx_ui::errors::Result<()> {
        let l = &self.0.lifecycle;
        if let Some(serial) = l.animation_done.take()
            && serial == l.animation_serial.get()
        {
            match l.phase.get() {
                DialogStatus::Entering => {
                    l.phase.set(DialogStatus::Open);
                    // Physical remount with unchanged logical open is not a second open cycle.
                    if !l.open_completed.replace(true) {
                        l.completion.set(Some(true));
                    }
                }
                DialogStatus::Exiting if l.keep_mounted.get() => l.phase.set(DialogStatus::Held),
                DialogStatus::Exiting if can_remove => self.remove()?,
                DialogStatus::Exiting => l.animation_done.set(Some(serial)),
                _ => {}
            }
        }
        if let Some(complete) = l.completion.take() {
            let callback = self.0.events.borrow().on_open_change_complete.clone();
            if let Some(callback) = callback {
                callback(complete)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{build::Widget, elements::Rect, testing::with_build_context};

    #[test]
    fn mounted_menu_handles_outside_press_while_waiting_for_initial_focus() {
        use crate::dialog::{DialogModal, PopupKind};
        use gfx_ui::scene::event_ctx::DismissPointerEvent;

        let model = Model::<()>::default();
        model.0.kind.set(PopupKind::Menu);
        let state = model.state();
        state.open.set(true);
        let lifecycle = &model.0.lifecycle;
        lifecycle.phase.set(DialogStatus::Mounting);
        assert!(model.dismiss_scope_options().is_none());

        // A nested menu body can still have queued children on the first visible frame.
        lifecycle.mount_observed.set(true);
        for mode in [DialogModal::Modal, DialogModal::NonModal] {
            state.modal.set(mode);
            let policy = model.dismiss_scope_options().expect("mounted menu");
            assert_eq!(policy.outside_pointer_event, DismissPointerEvent::Press);
            assert_eq!(policy.consume_outside_pointer, mode == DialogModal::Modal);
            assert!(!lifecycle.scope_pending.get());
        }
        state.open.set(false);
        assert!(model.dismiss_scope_options().is_none());
    }

    #[test]
    fn document_lock_follows_logical_open_and_mode_not_the_physical_popup() {
        let model = Model::<()>::default();
        let state = model.state();
        assert!(!model.requires_document_scroll_lock());
        state.open.set(true);
        for phase in [
            DialogStatus::Closed,
            DialogStatus::Mounting,
            DialogStatus::Entering,
            DialogStatus::Open,
            DialogStatus::Removing,
        ] {
            model.0.lifecycle.phase.set(phase);
            assert!(
                model.requires_document_scroll_lock(),
                "force-open physical phase {phase:?}"
            );
        }
        for mode in [
            super::super::DialogModal::TrapFocus,
            super::super::DialogModal::NonModal,
        ] {
            state.modal.set(mode);
            assert!(!model.requires_document_scroll_lock());
        }
        state.modal.set(super::super::DialogModal::Modal);
        assert!(
            model.requires_document_scroll_lock(),
            "a live modal change reacquires the lock"
        );
        state.open.set(false);
        for phase in [
            DialogStatus::Exiting,
            DialogStatus::Held,
            DialogStatus::Removing,
            DialogStatus::Closed,
        ] {
            model.0.lifecycle.phase.set(phase);
            assert!(
                !model.requires_document_scroll_lock(),
                "closed logical phase {phase:?}"
            );
        }
        state.open.set(true);
        model.0.lifecycle.phase.set(DialogStatus::Failed);
        assert!(
            !model.requires_document_scroll_lock(),
            "failed construction cannot trap the document"
        );
        model.0.lifecycle.phase.set(DialogStatus::Open);
        model.retire();
        assert!(!model.requires_document_scroll_lock());
    }
    #[test]
    fn an_open_cycle_clears_a_canceled_or_previous_unmount_deferral() {
        with_build_context(|ctx| {
            let model = Model::<()>::default();
            model.state().open.set(true);
            model.0.lifecycle.phase.set(DialogStatus::Open);
            model.0.lifecycle.keep_mounted.set(true);
            model.prepare(ctx).unwrap();
            assert!(!model.0.lifecycle.keep_mounted.get());
        });
    }
    #[test]
    fn configuration_updates_do_not_repeat_the_initial_focus_resolver() {
        with_build_context(|ctx| {
            let popup = Rect::build(ctx).unwrap().id();
            let model = Model::<()>::default();
            let calls = Rc::new(Cell::new(0));
            let count = calls.clone();
            model.state().open.set(true);
            model.0.props.replace(super::super::DialogProps {
                initial_focus: super::super::DialogFocus::Resolve(Rc::new(move |_| {
                    count.set(count.get() + 1);
                    super::super::DialogFocusTarget::Auto
                })),
                ..Default::default()
            });
            model.entry_scope_options(popup, None);
            model.0.lifecycle.phase.set(DialogStatus::Open);
            model.0.lifecycle.popup.set(Some(popup));
            model.0.generation.set(1);
            model.prepare(ctx).unwrap();
            assert_eq!(
                calls.get(),
                1,
                "changing chrome/events must not replay initial focus callbacks"
            );
        });
    }
}

#[cfg(test)]
mod drawer_tests {
    use super::*;

    #[test]
    fn reversing_drawer_uses_the_current_popup_and_backdrop_samples() {
        let model = Model::<()>::default();
        model
            .0
            .presentation
            .set(super::super::Presentation::Drawer { exit_ms: 130 });
        let live = &model.0.lifecycle;
        live.phase.set(DialogStatus::Entering);
        model.sample_progress(0.22);
        let displayed = (live.progress.get_val(), live.overlay_progress.get_val());
        assert!(displayed.0 > 0.0 && displayed.0 < 1.0);
        assert_ne!(displayed.0, displayed.1);
        live.drawer_start.set(displayed);
        live.phase.set(DialogStatus::Exiting);
        model.sample_progress(1.0);
        assert_eq!(
            (live.progress.get_val(), live.overlay_progress.get_val()),
            displayed
        );
        model.sample_progress(0.0);
        assert_eq!(
            (live.progress.get_val(), live.overlay_progress.get_val()),
            (0.0, 0.0)
        );
    }
}
