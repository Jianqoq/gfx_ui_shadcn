//! Request an actual scroll measurement without changing the recorded viewport offset.
use gfx_ui_shadcn::{
    gfx_ui::{
        automation::UiAutomation,
        build::BuildContext,
        ids::ElementId,
        input::{ElementState, Key, NamedKey},
        interaction::WindowKeyEvent,
    },
    scroll_area::ScrollAreaContext,
};

pub fn install(
    ctx: &mut BuildContext,
    owner: ElementId,
    scroll: ScrollAreaContext,
) -> anyhow::Result<()> {
    let observer = ctx.keyboard_observer(owner, move |event| {
        if let WindowKeyEvent::Input { input, .. } = event
            && input.state == ElementState::Pressed
            && input.logical_key == Key::Named(NamedKey::F7)
        {
            let snapshot = scroll.snapshot()?;
            let max = snapshot.maximum().1;
            if max > 0. {
                let (x, y) = snapshot.offset;
                let next = if y < max { y + 1. } else { y - 1. };
                scroll.scroll_to(x, next)?;
                scroll.scroll_to(x, y)?;
            }
        }
        Ok(())
    })?;
    observer.set_enabled(true);
    Ok(())
}

pub async fn refresh(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.press_key(Key::Named(NamedKey::F7)).await?;
    Ok(())
}
