use super::super::*;
use gfx_ui::{
    automation::Screenshot,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationBounds,
};

fn pixel(frame: &Screenshot, x: f32, y: f32) -> [u8; 3] {
    let scale = frame.width() as f32 / WIDTH as f32;
    let (x, y) = ((x * scale).floor() as usize, (y * scale).floor() as usize);
    frame.rgba8()[(y * frame.width() as usize + x) * 4..][..3]
        .try_into()
        .unwrap()
}
async fn frame(
    ui: &UiAutomation,
    id: &str,
    phase: &str,
    bounds: AutomationBounds,
) -> anyhow::Result<[u8; 3]> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!("artifacts/native-{id}-style-{phase}.png"))?;
    Ok(pixel(&image, bounds.x + bounds.width * 0.5, bounds.y + 4.))
}
pub async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    for (id, popup) in [
        ("dialog-trigger", "dialog-popup"),
        ("popover-trigger", "popover-popup"),
    ] {
        ui.wait_for_id(id).visible().await?;
        let trigger = ui.find_by_id(id).await?;
        let original = trigger.snapshot().await?;
        ui.move_mouse((450., 320.)).await?;
        anyhow::ensure!(frame(&ui, id, "idle", original.bounds).await? == [255, 255, 255]);
        trigger.hover().await?;
        anyhow::ensure!(frame(&ui, id, "hover", original.bounds).await? == [37, 99, 235]);
        ui.mouse_down(MouseButton::Left).await?;
        anyhow::ensure!(frame(&ui, id, "pressed", original.bounds).await? == [110, 40, 200]);
        anyhow::ensure!(
            trigger.snapshot().await?.bounds == original.bounds,
            "popup buttons must keep their original press policy"
        );
        ui.mouse_up(MouseButton::Left).await?;
        ui.wait_for_id(popup).visible().await?;
        anyhow::ensure!(trigger.snapshot().await?.expanded == Some(true));
        ui.move_mouse((450., 320.)).await?;
        let expanded = frame(&ui, id, "expanded", original.bounds).await?;
        // Dialog's authored backdrop blurs and dims background controls. Popover has no
        // backdrop, so its pixels directly prove that expansion no longer adds a fill.
        if id == "popover-trigger" {
            anyhow::ensure!(
                expanded == [255, 255, 255],
                "expanded styling did not reach the real Button"
            );
        }
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        anyhow::ensure!(trigger.snapshot().await?.expanded == Some(false));
        trigger.focus().await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let image = ui.screenshot_full().await?;
        image.save(format!("artifacts/native-{id}-style-focus.png"))?;
        anyhow::ensure!(trigger.snapshot().await?.focused);
        anyhow::ensure!(
            pixel(
                &image,
                original.bounds.x + original.bounds.width * 0.5,
                original.bounds.y - 1.5
            ) == [0, 142, 88],
            "keyboard focus did not reach the style"
        );
        ui.press_key(Key::Named(NamedKey::Enter)).await?;
        ui.wait_for_id(popup).visible().await?;
        anyhow::ensure!(trigger.snapshot().await?.expanded == Some(true));
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        // Closing publishes expanded=false before its authored backdrop finishes exiting.
        // Test a new pointer transaction only after that real retained surface retires.
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        ui.invoke_command("style.cancel").await?;
        trigger.click().await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        anyhow::ensure!(
            trigger.snapshot().await?.expanded == Some(false),
            "custom style bypassed action cancellation"
        );
        ui.invoke_command("style.cancel").await?;
        anyhow::ensure!(
            trigger.snapshot().await?.id == original.id
                && trigger.snapshot().await?.bounds == original.bounds
        );
    }
    ui.invoke_command("style.recolor").await?;
    let popover = ui.find_by_id("popover-trigger").await?;
    popover.hover().await?;
    anyhow::ensure!(
        frame(
            &ui,
            "popover-trigger",
            "live",
            popover.snapshot().await?.bounds
        )
        .await?
            == [0, 142, 88]
    );
    ui.move_mouse((450., 320.)).await?;
    ui.invoke_command("style.hover").await?;
    popover.hover().await?;
    ui.wait_for_id("popover-popup").visible().await?;
    anyhow::ensure!(
        popover.snapshot().await?.expanded == Some(true),
        "style configuration lost Popover hover handlers"
    );
    ui.move_mouse((450., 320.)).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    anyhow::ensure!(popover.snapshot().await?.expanded == Some(false));
    ui.invoke_command("style.disable").await?;
    for id in ["dialog-trigger", "popover-trigger"] {
        let trigger = ui.find_by_id(id).await?;
        let snapshot = trigger.snapshot().await?;
        anyhow::ensure!(snapshot.disabled && !snapshot.focusable);
        ui.click(snapshot.bounds.center().unwrap(), MouseButton::Left)
            .await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        anyhow::ensure!(trigger.snapshot().await?.expanded == Some(false));
    }
    println!(
        "Composed ButtonStyle passed native hover/press/expanded/focus pixels, pointer/keyboard activation, cancellation, live dependency, Popover hover and disabled input."
    );
    Ok(())
}
