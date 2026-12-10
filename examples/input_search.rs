//! Replays the pinned Search Input reference in a real DX12 window.
use gfx_ui_shadcn::{
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Ime, Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::State,
    },
    input::{Input, InputEvents, InputProps, InputState},
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::rc::Rc;

const OUTPUT: &str = "artifacts/input-search";
type Entries = Vec<(String, String)>;

fn record(entries: &State<String>, kind: &str, value: &str) -> anyhow::Result<()> {
    let mut log: Entries = serde_json::from_str(&entries.get_ref())?;
    log.push((kind.to_owned(), value.to_owned()));
    entries.set(serde_json::to_string(&log)?);
    Ok(())
}

#[component(hierarchy:root {form {input}})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    input: Input,
}

#[component(hierarchy:direction)]
struct Scene {
    #[child]
    direction: LayoutDirectionProvider<Body>,
}

impl WidgetInit for Scene {
    type Args<'a> = Value;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Value) -> anyhow::Result<()> {
        self.direction.configure(
            ctx,
            if profile["dir"] == "rtl" {
                LayoutDirection::Rtl
            } else {
                LayoutDirection::Ltr
            },
        )?;
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let scene = &mut self.direction.root;
        let entries = State::new("[]".to_owned());
        scene
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background)
            .automation_id("fixture")
            .semantic_value(&entries);
        scene
            .form
            .position(absolute())
            .width(px(280.0))
            .inset_left(px(24.0))
            .inset_top(px(24.0));
        let state = InputState::new("market");
        state.read_only.set(profile["availability"] == "readonly");
        state.disabled.set(profile["availability"] == "disabled");
        let change = entries.clone();
        let search = entries.clone();
        scene.input.configure_search(
            ctx,
            &theme,
            &state,
            InputProps {
                accessible_name: "Input",
                ..Default::default()
            },
            InputEvents::new(move |event| record(&change, "input", event.value)),
            Rc::new(move |value| record(&search, "search", value)),
        )?;
        scene.input.automation_id("input");
        scene.form.context().bind(
            ctx,
            scene.input.as_ref(),
            FieldProps {
                name: Some("input"),
            },
        )?;
        scene.form.configure(
            ctx,
            FormProps::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |form, _| {
                    let value = form
                        .get_all("input")
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("Missing submitted query"))?;
                    record(&entries, "submit", value)
                })),
                ..Default::default()
            },
        )?;
        Ok(())
    }
}

async fn reading(ui: &UiAutomation, name: &str, consumed: &mut usize) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let input = snapshot.unique_node_by_automation_id("input").unwrap();
    let fixture = snapshot.unique_node_by_automation_id("fixture").unwrap();
    let Some(AutomationValue::Text(value)) = &input.value else {
        anyhow::bail!("Missing native Search value");
    };
    let Some(AutomationValue::Text(log)) = &fixture.value else {
        anyhow::bail!("Missing native Search event log");
    };
    let events: Entries = serde_json::from_str(log)?;
    let unseen = &events[*consumed..];
    *consumed = events.len();
    Ok(json!({"name": name, "value": value, "focused": input.focused, "events": unseen}))
}

async fn replay(ui: UiAutomation, profile: Value) -> anyhow::Result<()> {
    let prefix = format!(
        "{OUTPUT}/native-{}-{}-{}-{}",
        profile["style"].as_str().unwrap(),
        profile["mode"].as_str().unwrap(),
        profile["dir"].as_str().unwrap(),
        profile["availability"].as_str().unwrap(),
    );
    ui.wait_for_id("input").visible().await?;
    let [x, y, width, height]: [f32; 4] = serde_json::from_value(profile["clearBox"].clone())?;
    let point = (x + width / 2.0, y + height / 2.0);
    let mut consumed = 0;
    let steps = profile["steps"].as_array().unwrap();
    for expected in steps {
        let name = expected["name"].as_str().unwrap();
        match name {
            "idle" => ui.move_mouse((500.0, 128.0)).await?,
            "hover" => ui.move_mouse(point).await?,
            "click" => ui.click(point, MouseButton::Left).await?,
            "undo-clear" => {
                ui.set_modifiers(ModifiersState::CONTROL).await?;
                ui.press_key(Key::Character("z".into())).await?;
                ui.set_modifiers(ModifiersState::empty()).await?;
            }
            "type" => ui.type_text("s").await?,
            "enter" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            "escape" | "escape-again" => ui.press_key(Key::Named(NamedKey::Escape)).await?,
            unexpected => anyhow::bail!("Unknown Search Input step: {unexpected}"),
        }
        let actual = reading(&ui, name, &mut consumed).await?;
        anyhow::ensure!(
            &actual == expected,
            "{prefix}: expected {expected:?}, got {actual:?}"
        );
        if matches!(name, "idle" | "hover") {
            ui.screenshot_full()
                .await?
                .save(format!("{prefix}-{name}.png"))?;
        }
    }
    if profile["availability"] == "editable" {
        ui.type_text("market").await?;
        let committed = reading(&ui, "committed", &mut consumed).await?;
        ui.ime(Ime::Preedit("日本".into(), Some((6, 6)))).await?;
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        let after_ime = reading(&ui, "ime-escape", &mut consumed).await?;
        anyhow::ensure!(
            after_ime["value"] == committed["value"] && after_ime["events"] == json!([]),
            "Escape during IME must retain the accepted query: {after_ime:?}"
        );
    }
    println!("{prefix} matched {} browser steps", steps.len());
    Ok(())
}

#[app(hierarchy:window,args:Value)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let reference: Value =
        serde_json::from_str(include_str!("../tests/fixtures/input-search-browser.json"))?;
    let index = std::env::var("SHADCN_SEARCH_PROFILE")
        .unwrap_or_else(|_| "0".into())
        .parse::<usize>()?;
    let profile = &reference["profiles"][index];
    let test_profile = profile.clone();
    std::fs::create_dir_all(OUTPUT)?;
    let window = Window::new(WindowConfig {
        title: "Native Search Input".into(),
        width: 900,
        height: 180,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("search-input").step("Replay official Search Input", move |ui| {
            replay(ui, test_profile.clone())
        }),
    );
    AppRunner::new(Demo { window }).run(profile.clone())
}
