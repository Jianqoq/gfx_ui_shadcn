//! Physical press paint, hover capture and numeric gesture completion have distinct lifetimes.
use super::*;
impl Pointer {
    pub(super) fn queue_clear_focus(&self) {
        self.pending_clear_focus.set(true);
        // This intent is not a bound paint property. It must wake its own layout/focus frame.
        self.redraw.set(true);
    }
    pub(super) fn sync_hover(&self, event: WindowPointer<'_>) {
        for part in self.parts.borrow().iter() {
            part.hover.set_if_changed(
                part.visible.get_val()
                    && part
                        .target
                        .get()
                        .is_some_and(|target| event.is_within(target)),
            );
        }
    }
    pub(super) fn button_event(
        &self,
        model: &Model,
        owner: ElementId,
        event: PointerButtonEvent<'_>,
    ) -> anyhow::Result<()> {
        match event.change {
            PointerButtonChange::Pressed { button, first } => {
                if button != MouseButton::Left {
                    // Browser div/blank-space mouse presses blur our input without a value proposal.
                    // The layout guard below clears only a still-owned input, never another control.
                    self.queue_clear_focus();
                }
                if first {
                    self.last_position.set(Some(event.pointer.position));
                    self.visual_button.set(Some(button));
                    for part in self.parts.borrow().iter() {
                        part.pressed.set_if_changed(
                            part.visible.get_val()
                                && part
                                    .target
                                    .get()
                                    .is_some_and(|target| event.pointer.is_within(target)),
                        );
                    }
                }
                if event.pointer.is_within(owner) && !self.hover_tracking.replace(true) {
                    // Observation starts at this real press, even when another button was
                    // first held outside. An earlier unobserved position cannot suppress its next move.
                    self.last_position.set(Some(event.pointer.position));
                }
            }
            PointerButtonChange::Released { button, last } => {
                if self.visual_button.get() == Some(button) {
                    self.clear_press();
                }
                if last {
                    self.hover_capture.set_if_changed(HoverCapture::Free);
                    self.hover_tracking.set(false);
                    self.sync_hover(event.pointer);
                    model.release(false)?;
                } else if button == MouseButton::Left
                    && self.hover_capture.get_val() != HoverCapture::Free
                {
                    // The release itself suppresses captured hover; the next real move resolves
                    // ordinary hover independently of the still-active multi-button value gesture.
                    self.hover_capture.set_if_changed(HoverCapture::Moved);
                }
            }
            PointerButtonChange::Cancelled { button } => {
                if button.is_none() || button == self.visual_button.get() {
                    self.clear_press();
                }
                if button.is_none()
                    || button == Some(MouseButton::Left)
                    || event.pointer.buttons.is_empty()
                {
                    self.hover_capture.set_if_changed(HoverCapture::Free);
                    self.hover_tracking.set(false);
                    self.sync_hover(event.pointer);
                    model.release(true)?;
                }
            }
        }
        self.observe(model.active_index().is_some());
        Ok(())
    }
    fn clear_press(&self) {
        self.visual_button.set(None);
        for part in self.parts.borrow().iter() {
            part.pressed.set_if_changed(false);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deferred_outside_blur_requests_a_real_frame_without_a_screenshot_or_value_change() {
        let redraw = Rc::new(Cell::new(false));
        let pointer = Pointer::new(Rc::new(RefCell::new(Vec::new())), redraw.clone());
        pointer.queue_clear_focus();
        assert!(pointer.pending_clear_focus.get());
        assert!(
            redraw.get(),
            "queued input cleanup must wake a native frame on its own"
        );
    }
}
