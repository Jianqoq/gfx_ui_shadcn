//! One owner-scoped input adapter for the document's real native text members.
use gfx_ui_shadcn::gfx_ui::{
    build::BuildContext, elements::TextSelectionGroup, ids::ElementId, input::MouseButton,
    interaction::PointerButtonChange,
};
use std::{cell::Cell, rc::Rc};

pub(super) fn install(
    ctx: &mut BuildContext,
    owner: ElementId,
    selection: &TextSelectionGroup,
) -> anyhow::Result<()> {
    let last = Rc::new(Cell::new(None));
    let current = last.clone();
    let group = selection.clone();
    let moves = ctx.pointer_observer(owner, move |pointer| {
        let Some(previous) = current.get() else {
            return Ok(());
        };
        let member = pointer
            .target
            .filter(|id| group.contains_member(*id))
            .unwrap_or(previous);
        if group.pointer_moved(member, pointer.position.0, pointer.position.1)? {
            current.set(Some(member));
            if group.has_selection() {
                pointer.suppress_primary_click();
            }
        }
        Ok(())
    })?;
    let group = selection.clone();
    let buttons = ctx.pointer_button_observer(owner, move |event| {
        match event.change {
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                ..
            } => {
                last.set(None);
                moves.set_enabled(false);
                let target = event.pointer.target.filter(|id| group.contains_member(*id));
                if event.pointer.is_within(owner)
                    && let Some(member) = target
                    && group.pointer_pressed(
                        member,
                        event.pointer.position.0,
                        event.pointer.position.1,
                        event.pointer.modifiers,
                    )?
                {
                    last.set(Some(member));
                    moves.set_enabled(true);
                } else {
                    group.pointer_cancelled();
                }
            }
            PointerButtonChange::Released {
                button: MouseButton::Left,
                ..
            } => {
                group.pointer_released();
                last.set(None);
                moves.set_enabled(false);
            }
            PointerButtonChange::Cancelled {
                button: None | Some(MouseButton::Left),
            } => {
                group.pointer_cancelled();
                last.set(None);
                moves.set_enabled(false);
            }
            _ => {}
        }
        Ok(())
    })?;
    buttons.set_enabled(true);
    Ok(())
}
