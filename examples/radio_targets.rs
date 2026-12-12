//! Compare real pointer routing with the pinned RadioGroupItem, including overlapping targets.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
    },
    radio_group::{
        RadioGroup, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps, RadioGroupItemState,
        RadioGroupProps, RadioGroupState,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

fn fixture() -> Value {
    serde_json::from_str(include_str!("../tests/fixtures/radio-targets.json")).unwrap()
}

#[component(hierarchy:root {group})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: RadioGroup,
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
        let changes = Rc::new(RefCell::new(Vec::<String>::new()));
        let output = changes.clone();
        self.root
            .pad(px(32.))
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("changes")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(json!(&*output.borrow()).to_string())
            }));
        self.group.configure(
            ctx,
            &theme,
            &RadioGroupState::new(Some("small".to_owned())),
            RadioGroupProps {
                name: Some("target"),
                ..Default::default()
            },
            RadioGroupEvents::new(move |value: &String, _| {
                changes.borrow_mut().push(value.clone());
                Ok(ChangeDecision::Accept)
            }),
        )?;
        for spec in fixture()["items"].as_array().unwrap() {
            let id = spec["id"].as_str().unwrap().to_owned();
            let width = spec["width"].as_f64().unwrap() as f32;
            let height = spec["height"].as_f64().unwrap() as f32;
            let group = self.group.context();
            let theme = theme.clone();
            self.group
                .handle()
                .push_with::<RadioGroupItem, _>(move |item, ctx| {
                    let state = RadioGroupItemState::default();
                    state
                        .disabled
                        .set(matches!(id.as_str(), "disabled" | "button"));
                    state.read_only.set(id == "readonly");
                    item.configure(
                        ctx,
                        &theme,
                        &state,
                        RadioGroupItemProps {
                            group: Some(&group),
                            accessible_name: Some(&id),
                            native_button: id == "button",
                            ..RadioGroupItemProps::new(id.clone())
                        },
                    )?;
                    item.root
                        .width(px(width))
                        .height(px(height))
                        .automation_id(id);
                    Ok(())
                })?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let directory = PathBuf::from(std::env::var("SHADCN_RADIO_TARGETS")?);
    let fixture = fixture();
    let ids: Vec<_> = fixture["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    ui.wait_for_id("small").checked(true).await?;
    let mut bounds = Vec::new();
    let mut states = Vec::new();
    for step in fixture["steps"].as_array().unwrap() {
        let name = step[0].as_str().unwrap();
        if let Some(id) = step[1].as_str() {
            let area = ui.find_by_id(id).await?.snapshot().await?.bounds;
            let point = (
                area.x + step[2].as_f64().unwrap() as f32,
                area.y + step[3].as_f64().unwrap() as f32,
            );
            ui.click(point, MouseButton::Left).await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut checked = Vec::new();
        let mut focus = None;
        for &id in &ids {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            anyhow::ensure!(node.role == SemanticRole::RadioButton);
            if name == "initial" {
                let b = node.bounds;
                bounds.push([b.x, b.y, b.width, b.height]);
            }
            if node.checked == Some(true) {
                checked.push(id);
            }
            if node.focused {
                focus = Some(id);
            }
        }
        let Some(AutomationValue::Text(text)) = &snapshot
            .unique_node_by_automation_id("changes")
            .unwrap()
            .value
        else {
            anyhow::bail!("Missing change journal")
        };
        let changes: Value = serde_json::from_str(text)?;
        states.push(json!({"name":name,"checked":checked,"focus":focus,"changes":changes}));
        if matches!(name, "initial" | "large-right-in" | "wide-right-in") {
            ui.screenshot_logical((0, 0, 160, 260))
                .await?
                .save(directory.join(format!("native-{name}.png")))?;
        }
    }
    std::fs::write(
        directory.join("native.json"),
        serde_json::to_vec_pretty(&json!({"bounds":bounds,"states":states}))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Radio targets".into(),
        width: 320,
        height: 260,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_RADIO_TARGETS").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("radio-targets")
                .step("Pointer boundary, overlap and availability", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
