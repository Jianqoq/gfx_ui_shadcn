//! Native acceptance of all fifteen styled Questionnaire parts.
#[path = "questionnaire/scene.rs"]
mod scene;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        input::{Key, ModifiersState, NamedKey},
        macros::app,
        motion::MotionPolicy,
        semantics::{AutomationValue, SemanticRole},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use serde_json::{Value, json};
use std::time::Duration;

struct Case {
    style: Style,
    mode: Mode,
    width: u32,
}
impl Case {
    fn current() -> Self {
        let name =
            std::env::var("SHADCN_QUESTIONNAIRE").unwrap_or_else(|_| "nova-light-720".into());
        let mut parts = name.split('-');
        Self {
            style: if parts.next() == Some("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
            mode: if parts.next() == Some("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            width: parts
                .next()
                .and_then(|value| value.parse().ok())
                .unwrap_or(720),
        }
    }
    fn theme(&self) -> Theme {
        let theme = Theme::new(self.mode, self.style);
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            theme.motion.set(MotionPolicy::Instant);
        }
        theme
    }
    fn key(&self) -> String {
        format!(
            "{}-{}-{}",
            if self.style == Style::Nova {
                "nova"
            } else {
                "vega"
            },
            if self.mode == Mode::Light {
                "light"
            } else {
                "dark"
            },
            self.width
        )
    }
}
fn entries(value: Option<&AutomationValue>) -> anyhow::Result<Value> {
    match value {
        Some(AutomationValue::Text(text)) => Ok(serde_json::from_str(text)?),
        _ => anyhow::bail!("Missing serialized native form data"),
    }
}
async fn save(
    ui: &UiAutomation,
    states: &mut Vec<Value>,
    phase: &str,
    image: bool,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("questionnaire.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let data = entries(
        snapshot
            .unique_node_by_automation_id("page")
            .and_then(|node| node.value.as_ref()),
    )?;
    let progress = snapshot
        .unique_node_by_automation_id("progress")
        .ok_or_else(|| anyhow::anyhow!("Questionnaire progress is absent"))?;
    anyhow::ensure!(progress.role == SemanticRole::ProgressBar && !progress.focusable);
    let value = match progress.value {
        Some(AutomationValue::Number(value)) => Some(value),
        _ => None,
    };
    let progress = json!({
        "name": progress.name,
        "text": progress.value_text,
        "value": value,
        "min": progress.numeric_range.map(|range| range.min()),
        "max": progress.numeric_range.map(|range| range.max()),
    });
    let mut boxes = serde_json::Map::new();
    let mut focus = None;
    for node in &snapshot.nodes {
        let Some(id) = node.automation_id.as_deref() else {
            continue;
        };
        if id == "page"
            || id == "submitted"
            || node.bounds.width <= 0.0
            || node.bounds.height <= 0.0
        {
            continue;
        }
        let b = node.bounds;
        boxes.insert(
            id.to_owned(),
            json!({"x":b.x, "y":b.y, "width":b.width, "height":b.height}),
        );
        if node.focused {
            focus = Some(id);
        }
    }
    let draft = if boxes.contains_key("other") {
        let Some(AutomationValue::Text(value)) = snapshot
            .unique_node_by_automation_id("other")
            .and_then(|node| node.value.as_ref())
        else {
            anyhow::bail!("Missing email draft in {phase}")
        };
        Some(value)
    } else {
        None
    };
    states.push(json!({
        "phase": phase, "boxes": boxes, "focus": focus, "entries": data, "progress": progress,
        "draft": draft,
    }));
    if image {
        let path = format!(
            "artifacts/native-questionnaire-{}-{phase}.png",
            Case::current().key()
        );
        ui.screenshot_full().await?.save(path)?;
    }
    Ok(())
}
#[derive(Debug, PartialEq)]
enum Report {
    Above,
    Below,
    Hidden,
}

async fn check_email_report(ui: &UiAutomation, expected: Report) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    let alert = snapshot.nodes.iter().find(|node| {
        node.role == SemanticRole::Alert
            && node.name.as_deref() == Some("Enter an email address")
            && node.bounds.height > 0.
    });
    anyhow::ensure!(
        alert.is_some() == (expected != Report::Hidden),
        "Expected email report: {expected:?}"
    );
    if let Some(alert) = alert {
        let input = snapshot.unique_node_by_automation_id("other").unwrap();
        anyhow::ensure!(input.focused && !alert.focusable);
        if expected == Report::Above {
            anyhow::ensure!(
                alert.bounds.y >= 0. && alert.bounds.y + alert.bounds.height <= input.bounds.y
            );
        } else {
            anyhow::ensure!(alert.bounds.y >= input.bounds.y + input.bounds.height);
        }
        anyhow::ensure!(
            alert.bounds.x >= 0.
                && alert.bounds.x + alert.bounds.width <= Case::current().width as f32
        );
    }
    Ok(())
}
async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let mut states = Vec::new();
    ui.wait_for_id("market").visible().await?;
    save(&ui, &mut states, "initial", true).await?;
    let initial = states.last().unwrap();
    anyhow::ensure!(initial["boxes"]["previous"].is_null() && initial["boxes"]["skip"].is_null());
    ui.find_by_id("next").await?.click().await?;
    ui.wait_for_id("execution-error").visible().await?;
    save(&ui, &mut states, "invalid", true).await?;
    anyhow::ensure!(
        states.last().unwrap()["focus"] == "market",
        "Validation focus: {:?}",
        states.last()
    );
    let email = ui.find_by_id("other").await?;
    email.click().await?;
    ui.type_text("not-an-email").await?;
    ui.find_by_id("next").await?.click().await?;
    save(&ui, &mut states, "invalid-email", true).await?;
    anyhow::ensure!(states.last().unwrap()["focus"] == "other");
    check_email_report(&ui, Report::Below).await?;
    let width = Case::current().width;
    let bounds = email.snapshot().await?.bounds;
    ui.resize_logical(width, (bounds.y + bounds.height).ceil() as u32 + 12)
        .await?;
    check_email_report(&ui, Report::Above).await?;
    ui.resize_logical(width, 560).await?;
    check_email_report(&ui, Report::Below).await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    check_email_report(&ui, Report::Hidden).await?;
    anyhow::ensure!(email.snapshot().await?.focused);
    ui.find_by_id("next").await?.click().await?;
    check_email_report(&ui, Report::Below).await?;
    ui.press_key(Key::Named(NamedKey::Backspace)).await?;
    check_email_report(&ui, Report::Hidden).await?;
    ui.type_text("l").await?;
    ui.find_by_id("next").await?.click().await?;
    check_email_report(&ui, Report::Below).await?;
    ui.find_by_id("market").await?.click().await?;
    check_email_report(&ui, Report::Hidden).await?;
    ui.press_key(Key::Character("b".into())).await?;
    save(&ui, &mut states, "selected", true).await?;
    anyhow::ensure!(states.last().unwrap()["entries"] == json!([["execution", "limit"]]));
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("fixed").visible().await?;
    save(&ui, &mut states, "second", false).await?;
    anyhow::ensure!(
        states.last().unwrap()["focus"] == "sizing",
        "Step focus: {:?}",
        states.last()
    );
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    let fixed = ui.find_by_id("fixed").await?;
    let focused = fixed.snapshot().await?;
    anyhow::ensure!(
        focused.focused && focused.checked == Some(false),
        "Arrow selected a checkbox"
    );
    fixed.click().await?;
    ui.find_by_id("risk").await?.click().await?;
    save(&ui, &mut states, "multiple", true).await?;
    anyhow::ensure!(
        states.last().unwrap()["entries"]
            == json!([
                ["execution", "limit"],
                ["sizing", "fixed"],
                ["sizing", "risk"]
            ])
    );
    ui.find_by_id("previous").await?.click().await?;
    ui.wait_for_id("limit").visible().await?;
    anyhow::ensure!(ui.find_by_id("limit").await?.snapshot().await?.checked == Some(true));
    anyhow::ensure!(
        email.snapshot().await?.value == Some(AutomationValue::Text("not-an-email".into()))
    );
    email.click().await?;
    email
        .set_value(AutomationValue::Text("broker@example.com".into()))
        .await?;
    save(&ui, &mut states, "valid-email", true).await?;
    anyhow::ensure!(
        states.last().unwrap()["entries"][0] == json!(["execution", "broker@example.com"])
    );
    ui.find_by_id("next").await?.click().await?;
    ui.wait_for_id("fixed").visible().await?;
    ui.find_by_id("previous").await?.click().await?;
    ui.wait_for_id("other").visible().await?;
    anyhow::ensure!(
        email.snapshot().await?.value == Some(AutomationValue::Text("broker@example.com".into()))
    );
    ui.find_by_id("limit").await?.click().await?;
    ui.find_by_id("next").await?.click().await?;
    ui.wait_for_id("fixed").visible().await?;
    anyhow::ensure!(ui.find_by_id("risk").await?.snapshot().await?.checked == Some(true));
    ui.find_by_id("skip").await?.click().await?;
    ui.wait_for_id("note").visible().await?;
    save(&ui, &mut states, "skipped", true).await?;
    anyhow::ensure!(states.last().unwrap()["entries"] == json!([["execution", "limit"]]));
    ui.find_by_id("note").await?.click().await?;
    ui.type_text("Test the limit price").await?;
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let submitted = entries(
        snapshot
            .unique_node_by_automation_id("submitted")
            .and_then(|node| node.value.as_ref()),
    )?;
    anyhow::ensure!(
        submitted == json!([["execution", "limit"], ["notes", "Test the limit price"]]),
        "Submission: {submitted}"
    );
    ui.invoke_command("questionnaire.reset").await?;
    ui.wait_for_id("market").visible().await?;
    save(&ui, &mut states, "reset", false).await?;
    anyhow::ensure!(states.last().unwrap()["entries"] == json!([]));
    anyhow::ensure!(
        states.last().unwrap()["draft"] == "broker@example.com",
        "reset discarded detached draft"
    );
    std::fs::write(
        format!(
            "artifacts/native-questionnaire-{}.json",
            Case::current().key()
        ),
        serde_json::to_vec_pretty(&states)?,
    )?;
    println!("{}: {} states", Case::current().key(), states.len());
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<scene::Scene>,
}
fn main() -> anyhow::Result<()> {
    let case = Case::current();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Questionnaire".into(),
        width: case.width,
        height: 560,
        pixel_align: true,
        base_color: Tokens::neutral(case.mode).background,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-questionnaire")
                .step("Use the native questionnaire", verify),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
