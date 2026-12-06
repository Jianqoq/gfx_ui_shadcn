//! Native-window regression for implicit label target changes after retained mutation.
#[path = "support/label_order_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, WidgetInit},
        input::{Key, MouseButton, NamedKey},
        macros::app,
        semantics::AutomationValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (style, mode, theme)
}
impl WidgetInit for fixture::Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.configure(ctx, &appearance().2)
    }
}
async fn caption_click(ui: &UiAutomation) -> anyhow::Result<()> {
    let caption = ui.find_by_id("caption").await?.snapshot().await?.bounds;
    ui.click(caption.center().unwrap(), MouseButton::Left)
        .await?;
    Ok(())
}
async fn focus_id(ui: &UiAutomation) -> anyhow::Result<Option<String>> {
    Ok(ui
        .semantics_snapshot()
        .await?
        .nodes
        .into_iter()
        .find(|node| node.focused)
        .and_then(|node| node.automation_id))
}

#[derive(Clone, Copy)]
enum Release {
    Origin,
    Outside,
    AfterTab,
}

async fn pointer_case(
    ui: &UiAutomation,
    phase: &str,
    seed: &str,
    press: &str,
    release: Release,
) -> anyhow::Result<Value> {
    ui.find_by_id(seed).await?.click().await?;
    let before = focus_id(ui).await?;
    anyhow::ensure!(
        before.as_deref() == Some(seed),
        "{phase}: unable to seed focus"
    );
    let position = ui
        .find_by_id(press)
        .await?
        .snapshot()
        .await?
        .bounds
        .center()
        .unwrap();
    ui.mouse_down_at(position, MouseButton::Left).await?;
    let pressed = focus_id(ui).await?;
    if matches!(release, Release::AfterTab) {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
    }
    match release {
        Release::Outside => ui.mouse_up_at((400., 140.), MouseButton::Left).await?,
        _ => ui.mouse_up(MouseButton::Left).await?,
    }
    Ok(json!({"phase":phase,"before":before,"pressed":pressed,"released":focus_id(ui).await?}))
}

async fn selection_state(ui: &UiAutomation) -> anyhow::Result<(u64, String)> {
    let report = ui.find_by_id("label-document").await?.snapshot().await?;
    let Some(AutomationValue::Text(value)) = report.value else {
        anyhow::bail!("Label document state is unavailable");
    };
    let report: Value = serde_json::from_str(&value)?;
    Ok((
        report["clicks"].as_u64().unwrap(),
        report["selection"].as_str().unwrap().to_owned(),
    ))
}

async fn selection_case(
    ui: &UiAutomation,
    phase: &str,
    drag: bool,
    release_away: bool,
) -> anyhow::Result<Value> {
    ui.find_by_id("Second").await?.click().await?;
    let (before, _) = selection_state(ui).await?;
    let bounds = ui.find_by_id("caption").await?.snapshot().await?.bounds;
    let (x, y) = bounds.center().unwrap();
    if drag {
        let start = (x - bounds.width / 2. + 1., y);
        let end = (x + bounds.width / 2. - 1., y);
        ui.mouse_down_at(start, MouseButton::Left).await?;
        ui.move_mouse(end).await?;
        if release_away {
            ui.mouse_up_at((400., 140.), MouseButton::Left).await?;
        } else {
            ui.mouse_up(MouseButton::Left).await?;
        }
    } else {
        ui.click((x, y), MouseButton::Left).await?;
    }
    let (after, selection) = selection_state(ui).await?;
    Ok(
        json!({"phase":phase,"selection":selection,"clicks":after-before,"focus":focus_id(ui).await?}),
    )
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let mut pointer_timing = vec![
        pointer_case(&ui, "caption", "Second", "caption", Release::Origin).await?,
        pointer_case(&ui, "already-focused", "First", "caption", Release::Origin).await?,
        pointer_case(&ui, "release-away", "Second", "caption", Release::Outside).await?,
        pointer_case(&ui, "descendant", "First", "Second", Release::Origin).await?,
    ];
    let mut selection_activation = vec![selection_case(&ui, "default-drag", true, false).await?];
    ui.invoke_command("label.select-text").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    for (phase, drag, outside) in [
        ("text-drag", true, false),
        ("text-click", false, false),
        ("text-release-away", true, true),
    ] {
        selection_activation.push(selection_case(&ui, phase, drag, outside).await?);
    }
    ui.invoke_command("label.select-default").await?;
    let mut reports = Vec::new();
    let mut retained = None;
    for (phase, command, target) in [
        ("initial", None, "First"),
        ("reordered", Some("label.reorder"), "Second"),
        ("inserted", Some("label.insert"), "Inserted"),
        ("removed", Some("label.remove"), "Second"),
        ("restored", Some("label.restore"), "First"),
        ("disabled", Some("label.disable"), "First"),
    ] {
        if let Some(command) = command {
            ui.invoke_command(command).await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let label = snapshot.unique_node_by_automation_id("label").unwrap().id;
        let mut identities = Vec::new();
        let mut actual = None;
        for name in ["First", "Second", "Inserted"] {
            if let Some(node) = snapshot
                .nodes
                .iter()
                .find(|n| n.automation_id.as_deref() == Some(name))
            {
                anyhow::ensure!(
                    node.labelled_by == if name == target { vec![label] } else { vec![] },
                    "{phase}: wrong native implicit association for {name}"
                );
                if !node.labelled_by.is_empty() {
                    actual = Some(name);
                }
                if name != "Inserted" {
                    identities.push((name.to_owned(), node.id));
                }
            }
        }
        anyhow::ensure!(
            actual == Some(target),
            "{phase}: associated control is missing"
        );
        identities.sort_by(|a, b| a.0.cmp(&b.0));
        anyhow::ensure!(identities.len() == 2, "Retained controls are missing");
        if let Some(before) = &retained {
            anyhow::ensure!(&identities == before, "Mutation replaced retained controls");
        } else {
            retained = Some(identities);
        }
        if phase == "initial" {
            ui.find_by_id("Second").await?.click().await?;
            anyhow::ensure!(
                ui.find_by_id("Second").await?.snapshot().await?.focused,
                "A different labelable descendant stole its own click"
            );
        } else if phase == "reordered" {
            ui.find_by_id("First").await?.click().await?;
            anyhow::ensure!(ui.find_by_id("First").await?.snapshot().await?.focused);
            caption_click(&ui).await?;
            anyhow::ensure!(
                ui.find_by_id("Second").await?.snapshot().await?.focused,
                "Clicking the caption did not focus the current first control"
            );
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            anyhow::ensure!(
                ui.find_by_id("First").await?.snapshot().await?.focused,
                "Tab did not follow current authored order"
            );
        } else if phase == "disabled" {
            pointer_timing.push(
                pointer_case(
                    &ui,
                    "disabled-caption",
                    "Second",
                    "caption",
                    Release::Origin,
                )
                .await?,
            );
            anyhow::ensure!(
                !ui.find_by_id("Second").await?.snapshot().await?.focused,
                "A disabled first control must not redirect the label to the second control"
            );
        }
        let state = ui.semantics_snapshot().await?;
        let focused = state
            .nodes
            .iter()
            .filter(|n| n.focused)
            .filter_map(|n| n.automation_id.clone())
            .collect::<Vec<_>>();
        reports.push(json!({"phase":phase,"target":actual,"focused":focused}));
    }
    pointer_timing.push(
        pointer_case(
            &ui,
            "disabled-after-tab",
            "Second",
            "caption",
            Release::AfterTab,
        )
        .await?,
    );
    ui.invoke_command("label.select-text").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    selection_activation.push(selection_case(&ui, "disabled-text-drag", true, false).await?);
    ui.invoke_command("label.select-default").await?;
    ui.click((400., 140.), MouseButton::Left).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-label-order-{style}-{mode}.png"))?;
    std::fs::write(
        format!("artifacts/native-label-order-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"phases":reports,"pointer_timing":pointer_timing,"selection_activation":selection_activation,"capture_completed":true,
            "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!(
                "../tests/fixtures/label-order-browser.json")))
        }))?,
    )?;
    println!(
        "Native implicit label order, insertion, retirement, and pointer focus captured for {style}/{mode}."
    );
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<fixture::Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Label order".into(),
        width: 480,
        height: 180,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-label-order")
                .step("Retained controls follow current authored order", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
