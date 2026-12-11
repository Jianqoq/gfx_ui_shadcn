use gfx_ui::{
    interaction::component_event::{HoveredOut, MouseMove},
    scene::event_ctx::EventCtx,
};
use std::rc::Rc;

/// A pointer callback on the authored scroll arrow, delivered before its component behavior.
pub struct SelectScrollButtonEvent<'a, 'ctx, E> {
    pub native: &'a mut EventCtx<'ctx, E>,
    prevented: bool,
}

impl<E> SelectScrollButtonEvent<'_, '_, E> {
    /// Veto the default hover step or the default leave cancellation for this dispatch.
    pub fn prevent_component_action(&mut self) {
        self.prevented = true;
    }
}

pub type SelectScrollButtonHandler<E> =
    Rc<dyn Fn(&mut SelectScrollButtonEvent<'_, '_, E>) -> anyhow::Result<()>>;

/// Callbacks composed with the arrow's own move and leave behavior.
#[derive(Clone, Default)]
pub struct SelectScrollButtonEvents {
    pub on_mouse_move: Option<SelectScrollButtonHandler<MouseMove>>,
    pub on_mouse_leave: Option<SelectScrollButtonHandler<HoveredOut>>,
}

pub(super) fn should_run<E>(
    handler: Option<SelectScrollButtonHandler<E>>,
    native: &mut EventCtx<'_, E>,
) -> anyhow::Result<bool> {
    let Some(handler) = handler else {
        return Ok(true);
    };
    let mut event = SelectScrollButtonEvent {
        native,
        prevented: false,
    };
    handler(&mut event)?;
    Ok(!event.prevented)
}
