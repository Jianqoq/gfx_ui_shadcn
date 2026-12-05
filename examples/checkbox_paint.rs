use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps, CheckboxRenderProps},
    data::Attributes,
    gfx_ui::{
        Brush, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        text::TextStyle,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{path::PathBuf, time::Duration};

const CASES: &str = include_str!("../tests/fixtures/checkbox-paint.json");
const SIZE: (u32, u32) = (224, 124);
const FOCUS: &str = "invalid-authored-checked";

#[component(hierarchy:root {grid})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    grid: DynChildren,
}

#[component(hierarchy:root {checkbox})]
struct Sample {
    #[child]
    root: Rect,
    #[child]
    checkbox: Checkbox,
}

fn text_color(color: Color) -> TextStyle {
    TextStyle {
        color: Some(Brush::Solid(color)),
        ..Default::default()
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.grid.width(pct(100.0)).height(pct(100.0));

        let live = State::new(Attributes::default().with("checked", "true"));
        let ambient = State::new(text_color(Color::rgb(35, 117, 151)));
        let cases = serde_json::from_str::<Vec<Value>>(CASES)?;
        for (index, case) in cases.into_iter().enumerate() {
            let id = case["id"].as_str().unwrap().to_owned();
            let (live, ambient, theme) = (live.clone(), ambient.clone(), theme.clone());
            self.grid
                .handle()
                .push_with::<Sample, _>(move |sample, ctx| {
                    sample
                        .root
                        .position(absolute())
                        .inset_left(px(18.0 + 38.0 * (index % 5) as f32))
                        .inset_top(px(18.0 + 35.0 * (index / 5) as f32))
                        .width(px(20.0))
                        .height(px(20.0));
                    if case["ambient"] == true {
                        ctx.provide_text_style(sample.root.id(), &ambient)?;
                    }

                    let mut authored = Attributes::default();
                    if let Some(value) = case.get("dataChecked") {
                        authored = match value.as_str() {
                            Some(value) => authored.with("checked", value),
                            None => authored.without("checked"),
                        };
                    }
                    if let Some(value) = case["dataState"].as_str() {
                        authored = authored.with("state", value);
                    }
                    let authored = if id == "authored-checked" {
                        live
                    } else {
                        State::new(authored)
                    };
                    let state = CheckableState::new(case["checked"] == true);
                    state.invalid.set(case["invalid"] == true);
                    let mixed = StateCell::new(case["mixed"] == true);
                    sample.checkbox.configure_render(
                        ctx,
                        &theme,
                        &state,
                        CheckboxRenderProps {
                            checkbox: CheckboxProps {
                                accessible_name: &id,
                                indeterminate: Some(&mixed),
                                ..Default::default()
                            },
                            attributes: Some(&authored),
                            ..Default::default()
                        },
                        CheckableEvents::default(),
                    )?;
                    sample.checkbox.automation_id(id);
                    Ok(())
                })?;
        }
        ctx.register_command(
            self.id(),
            &Command::new(
                "update-paint",
                "Update authored Checkbox paint",
                move |_| {
                    live.set(Attributes::default().with("checked", "false"));
                    ambient.set(text_color(Color::rgb(112, 62, 161)));
                    Ok(())
                },
            ),
        )?;
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(std::env::var("SHADCN_CHECKBOX_PAINT_ARTIFACTS")?);
    let cases = serde_json::from_str::<Vec<Value>>(CASES)?;
    let timeout = Duration::from_secs(4);
    ui.wait_for_id("checked").visible().await?;
    let mut report = serde_json::Map::new();
    for phase in ["rest", "live", "focus"] {
        if phase == "live" {
            ui.invoke_command("update-paint").await?;
        } else if phase == "focus" {
            ui.find_by_id(FOCUS).await?.focus().await?;
        }
        ui.wait_until_idle(timeout).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let states: Vec<_> = cases
            .iter()
            .map(|case| {
                let id = case["id"].as_str().unwrap();
                let node = snapshot.unique_node_by_automation_id(id).unwrap();
                let size = node.bounds;
                let checked = if node.indeterminate == Some(true) {
                    "mixed"
                } else if node.checked == Some(true) {
                    "true"
                } else {
                    "false"
                };
                json!({ "id": id, "checked": checked, "focused": node.focused,
                "bounds": [size.x, size.y, size.width, size.height] })
            })
            .collect();
        report.insert(phase.to_owned(), json!(states));
        ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
            .await?
            .save(output.join(format!("native-{phase}.png")))?;
    }
    std::fs::write(
        output.join("native.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Checkbox selector paint".into(),
        width: SIZE.0,
        height: SIZE.1,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("checkbox-paint").step("Compare resolved selectors", capture),
    );
    AppRunner::new(App { window }).run(())
}
