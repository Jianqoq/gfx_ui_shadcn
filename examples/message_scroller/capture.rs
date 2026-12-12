use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, MouseButton, NamedKey},
    semantics::AutomationValue,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    read_now(ui).await
}
async fn read_now(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.invoke_command("scroller.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let node = snapshot
        .unique_node_by_automation_id("scroller-scene")
        .ok_or_else(|| anyhow::anyhow!("Missing scroller scene"))?;
    let Some(AutomationValue::Text(value)) = &node.value else {
        anyhow::bail!("Missing scroller readout")
    };
    Ok(serde_json::from_str(value)?)
}
async fn phase(
    ui: &UiAutomation,
    name: &str,
    expected: f64,
    phases: &mut Vec<Value>,
) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    let snapshot = read(ui).await?;
    anyhow::ensure!(
        (snapshot["scrollTop"].as_f64().unwrap() - expected).abs() < 0.01,
        "{name}: expected {expected}, actual {snapshot}"
    );
    let frame = format!("artifacts/native-message-scroller-{style}-{mode}-{name}.png");
    ui.screenshot_full().await?.save(&frame)?;
    let sha256 = format!("{:x}", Sha256::digest(std::fs::read(&frame)?));
    phases.push(json!({"name":name,"snapshot":snapshot,"frame":frame,"sha256":sha256}));
    Ok(())
}
async fn horizontal_phase(
    ui: &UiAutomation,
    name: &str,
    expected: f64,
    phases: &mut Vec<Value>,
) -> anyhow::Result<()> {
    phase(ui, name, 352., phases).await?;
    let snapshot = &phases.last().unwrap()["snapshot"];
    anyhow::ensure!(
        (snapshot["scrollLeft"].as_f64().unwrap() - expected).abs() < 0.01
            && snapshot["uncontainedWheel"] == 0,
        "{name}: expected inline scroll {expected} with contained input, actual {snapshot}"
    );
    Ok(())
}
async fn horizontal(ui: &UiAutomation, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    for name in ["horizontal-exact", "horizontal-one", "horizontal-wide"] {
        ui.invoke_command(format!("scroller.{name}")).await?;
        horizontal_phase(ui, name, 0., phases).await?;
    }
    ui.find_by_id("scroller-viewport").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    horizontal_phase(ui, "horizontal-key", 40., phases).await?;
    ui.move_mouse((190., 130.)).await?;
    ui.scroll(-1., 0.).await?;
    horizontal_phase(ui, "horizontal-wheel", 91., phases).await?;
    ui.scroll(-20., 0.).await?;
    horizontal_phase(ui, "horizontal-end", 132., phases).await?;
    ui.move_mouse((320., 259.)).await?;
    ui.drag((320., 259.), (150., 259.), 8).await?;
    horizontal_phase(ui, "horizontal-drag", 0., phases).await?;
    shift_wheel(ui, (190., 130.), -1.).await?;
    horizontal_phase(ui, "horizontal-shift", 51., phases).await?;
    shift_wheel(ui, (539., 130.), -1.).await?;
    horizontal_phase(ui, "horizontal-shift-on-rail", 102., phases).await?;
    ui.move_mouse((190., 130.)).await?;
    ui.scroll(-20., 0.).await?;
    horizontal_phase(ui, "horizontal-before-fit", 132., phases).await?;
    ui.invoke_command("scroller.horizontal-fit").await?;
    horizontal_phase(ui, "horizontal-fit", 0., phases).await?;
    shift_wheel(ui, (190., 130.), 1.).await?;
    horizontal_phase(ui, "horizontal-shift-without-overflow", 0., phases).await?;
    rtl(ui, phases).await
}

async fn rtl(ui: &UiAutomation, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    ui.invoke_command("scroller.inline-rtl").await?;
    for (width, name) in [
        ("horizontal-exact", "horizontal-rtl-exact"),
        ("horizontal-one", "horizontal-rtl-one"),
        ("horizontal-wide", "horizontal-rtl-wide"),
    ] {
        ui.invoke_command(format!("scroller.{width}")).await?;
        horizontal_phase(ui, name, 0., phases).await?;
    }
    ui.find_by_id("scroller-viewport").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    horizontal_phase(ui, "horizontal-rtl-key-leading-edge", 0., phases).await?;
    ui.press_key(Key::Named(NamedKey::ArrowLeft)).await?;
    horizontal_phase(ui, "horizontal-rtl-key", -40., phases).await?;
    ui.move_mouse((190., 130.)).await?;
    ui.scroll(1., 0.).await?;
    horizontal_phase(ui, "horizontal-rtl-wheel", -91., phases).await?;
    shift_wheel(ui, (190., 130.), 1.).await?;
    horizontal_phase(ui, "horizontal-rtl-end", -132., phases).await?;
    ui.drag((230., 259.), (400., 259.), 8).await?;
    horizontal_phase(ui, "horizontal-rtl-drag", 0., phases).await?;
    shift_wheel(ui, (29., 130.), 1.).await?;
    horizontal_phase(ui, "horizontal-rtl-shift-on-rail", -51., phases).await?;
    ui.invoke_command("scroller.horizontal-shrink").await?;
    horizontal_phase(ui, "horizontal-rtl-resize", -51., phases).await?;
    ui.invoke_command("scroller.horizontal-clamp").await?;
    horizontal_phase(ui, "horizontal-rtl-clamp", -32., phases).await?;
    ui.invoke_command("scroller.inline-ltr").await?;
    horizontal_phase(ui, "horizontal-rtl-back-to-ltr", 0., phases).await?;
    ui.invoke_command("scroller.horizontal-fit").await?;
    Ok(())
}

async fn visibility(ui: &UiAutomation, phases: &mut Vec<Value>) -> anyhow::Result<()> {
    for (name, command, position) in [
        ("visibility-reading-edge", "scroller.end", 516.),
        ("visibility-reading-gap", "scroller.end", 517.),
        ("visibility-short-client", "scroller.end", 532.),
        ("visibility-bottom-edge", "scroller.start", 0.),
    ] {
        ui.invoke_command(format!("scroller.{name}")).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        ui.invoke_command(command).await?;
        phase(ui, name, position, phases).await?;
    }

    ui.invoke_command("scroller.visibility-restore-height")
        .await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("scroller.end").await?;
    // The vertical End request must be presented before the row reserves a bottom gutter.
    let baseline = read(ui).await?;
    anyhow::ensure!(
        baseline["scrollTop"] == 352. && baseline["clientHeight"] == 240.,
        "The observation viewport did not settle before horizontal overflow"
    );
    for (direction, delta) in [("ltr", -1.), ("rtl", 1.)] {
        ui.invoke_command(format!("scroller.inline-{direction}"))
            .await?;
        for edge in ["edge", "gap"] {
            let name = format!("visibility-{direction}-{edge}");
            ui.invoke_command(format!("scroller.{name}")).await?;
            phase(ui, &name, 352., phases).await?;
        }
        ui.move_mouse((190., 130.)).await?;
        ui.scroll(delta, 0.).await?;
        phase(ui, &format!("visibility-{direction}-reveal"), 352., phases).await?;
    }
    ui.invoke_command("scroller.inline-ltr").await?;
    ui.invoke_command("scroller.visibility-restore-row").await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    Ok(())
}

async fn shift_wheel(ui: &UiAutomation, point: (f32, f32), delta: f32) -> anyhow::Result<()> {
    ui.move_mouse(point).await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    let scroll = ui.scroll(0., delta).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    scroll?;
    Ok(())
}

async fn repeated_registration(ui: &UiAutomation) -> anyhow::Result<Vec<Value>> {
    let mut states = Vec::new();
    // The original m1 is fully visible at Start. A wheel step moves it across the
    // reading line while the newly registered m1 stays below the scrollport.
    for action in ["start", "repeat-first-id", "wheel", "end"] {
        if action == "wheel" {
            ui.move_mouse((190., 130.)).await?;
            ui.scroll(0., -1.).await?;
        } else {
            ui.invoke_command(format!("scroller.{action}")).await?;
        }
        let snapshot = read(ui).await?;
        states.push(json!({
            "action": action, "position": snapshot["scrollTop"],
            "visible": snapshot["visibility"]["visibleMessageIds"],
        }));
    }
    Ok(states)
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    ui.wait_for_id("scroller-scene").visible().await?;
    ui.move_mouse((890., 640.)).await?;
    let mut phases = Vec::new();
    phase(&ui, "pending", 0., &mut phases).await?;
    anyhow::ensure!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("scroller-viewport")
            .is_none(),
        "The pending viewport is exposed to assistive technology"
    );
    ui.invoke_command("scroller.bind-content").await?;
    phase(&ui, "default", 352., &mut phases).await?;
    ui.move_mouse((284., 54.)).await?;
    phase(&ui, "button-hover", 352., &mut phases).await?;
    ui.mouse_down(MouseButton::Left).await?;
    phase(&ui, "button-pressed", 352., &mut phases).await?;
    ui.mouse_up(MouseButton::Left).await?;
    ui.render_frame().await?;
    let pressed_snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        pressed_snapshot
            .unique_node_by_automation_id("scroller-button-start")
            .is_none(),
        "Exiting Start remained in the accessibility tree"
    );
    phase(&ui, "button-clicked", 0., &mut phases).await?;
    ui.move_mouse((890., 640.)).await?;
    ui.find_by_id("scroller-viewport").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    anyhow::ensure!(
        ui.find_by_id("scroller-button-end")
            .await?
            .is_focused()
            .await?,
        "Tab skipped active End"
    );
    phase(&ui, "button-keyboard", 0., &mut phases).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    phase(&ui, "button-space", 352., &mut phases).await?;
    anyhow::ensure!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("scroller-button-end")
            .is_none(),
        "Exiting End remained in the accessibility tree"
    );
    ui.invoke_command("scroller.veto").await?;
    ui.click((284., 54.), MouseButton::Left).await?;
    phase(&ui, "button-veto", 352., &mut phases).await?;
    anyhow::ensure!(
        ui.find_by_id("scroller-button-start")
            .await?
            .is_focused()
            .await?,
        "Veto cleared focus"
    );
    ui.invoke_command("scroller.veto").await?;
    ui.move_mouse((890., 640.)).await?;
    horizontal(&ui, &mut phases).await?;
    visibility(&ui, &mut phases).await?;
    ui.move_mouse((890., 640.)).await?;
    for (name, position) in [
        ("start", 0.),
        ("middle", 144.),
        ("nearest", 144.),
        ("prepend", 200.),
        ("end", 408.),
        ("append", 408.),
    ] {
        ui.invoke_command(format!("scroller.{name}")).await?;
        phase(&ui, name, position, &mut phases).await?;
    }
    // These are real native event routes, not a call to the component's model.
    ui.move_mouse((200., 150.)).await?;
    ui.scroll(0., 3.).await?;
    phase(&ui, "wheel-up", 288., &mut phases).await?;
    ui.find_by_id("scroller-viewport").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Home)).await?;
    phase(&ui, "keyboard-home", 0., &mut phases).await?;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    phase(&ui, "keyboard-end", 480., &mut phases).await?;
    ui.invoke_command("scroller.start").await?;
    phase(&ui, "before-thumb", 0., &mut phases).await?;
    ui.move_mouse((539., 64.)).await?;
    ui.drag((539., 64.), (539., 224.), 8).await?;
    phase(&ui, "thumb-end", 480., &mut phases).await?;
    ui.invoke_command("scroller.start").await?;
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("scroller.smooth-end").await?;
    let mut progress = None;
    for _ in 0..32 {
        ui.render_frame().await?;
        let snapshot = read_now(&ui).await?;
        let top = snapshot["scrollTop"].as_f64().unwrap();
        if top > 0. && top < 480. {
            progress = Some(top);
            break;
        }
    }
    let progress = progress
        .ok_or_else(|| anyhow::anyhow!("No intermediate native Motion frame was presented"))?;
    let center = 24. + progress as f32 / 3. + 40.;
    ui.drag((539., center), (539., 24.), 8).await?;
    phase(&ui, "thumb-interrupted", 0., &mut phases).await?;
    ui.invoke_command("scroller.smooth-end").await?;
    phase(&ui, "smooth-end", 480., &mut phases).await?;
    let registration = repeated_registration(&ui).await?;
    std::fs::write(
        format!("artifacts/native-message-scroller-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"phases":phases,"interrupted_at":progress,"capture_completed":true,"full_component_parity":false,
            "registration":registration,
            "binary_sha256":format!("{:x}",Sha256::digest(std::fs::read(std::env::current_exe()?)?))
        }))?,
    )?;
    Ok(())
}
