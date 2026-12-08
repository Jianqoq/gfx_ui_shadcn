//! DX12 acceptance for Checkbox's expanded hit region and ordinary click routing.
use gfx_ui_shadcn::{
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

const IDS: [&str; 4] = ["primary", "disabled", "read-only", "clipped"];

#[component(hierarchy:root {primary disabled read_only clipper {clipped}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    primary: Checkbox,
    #[child]
    disabled: Checkbox,
    #[child]
    read_only: Checkbox,
    #[child]
    clipper: Rect,
    #[child]
    clipped: Checkbox,
}

fn at(widget: &mut impl StyleExt, left: f32, top: f32) {
    widget
        .position(absolute())
        .inset_left(px(left))
        .inset_top(px(top));
}

fn appearance() -> (Style, Mode) {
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
    (style, mode)
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = appearance();
        let theme = Theme::new(mode, style);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        at(self.clipper.as_mut(), 56., 80.);
        self.clipper
            .width(px(44.))
            .height(px(40.))
            .clip_children(true);
        let changes = Rc::new([const { Cell::new(0_u32) }; 4]);
        for (index, (checkbox, left, top)) in [
            (&mut self.primary, 56., 32.),
            (&mut self.disabled, 120., 32.),
            (&mut self.read_only, 184., 32.),
            (&mut self.clipped, 24., 12.),
        ]
        .into_iter()
        .enumerate()
        {
            let id = IDS[index];
            let state = CheckableState::new(matches!(id, "disabled" | "read-only"));
            state.disabled.set(id == "disabled");
            state.read_only.set(id == "read-only");
            let before = changes.clone();
            checkbox.configure(
                ctx,
                &theme,
                &state,
                CheckboxProps {
                    accessible_name: id,
                    ..Default::default()
                },
                CheckableEvents::new(move |_, _| {
                    before[index].set(before[index].get() + 1);
                    Ok(ChangeDecision::Accept)
                }),
            )?;
            at(checkbox.as_mut(), left, top);
            checkbox.automation_id(id);
        }
        self.root
            .automation_id("changes")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(
                    json!(changes.iter().map(Cell::get).collect::<Vec<_>>()).to_string(),
                )
            }));
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(
        std::env::var_os("SHADCN_CHECKBOX_ARTIFACTS")
            .ok_or_else(|| anyhow::anyhow!("expected SHADCN_CHECKBOX_ARTIFACTS"))?,
    );
    let scene: Vec<Value> =
        serde_json::from_str(include_str!("../tests/fixtures/checkbox-surface.json"))?;
    let timeout = Duration::from_secs(4);
    ui.wait_for_id("primary").visible().await?;
    let mut states = Vec::new();
    let mut bounds = Vec::new();
    for step in scene {
        let name = step["name"].as_str().unwrap();
        if let Some(point) = step.get("point") {
            ui.click(serde_json::from_value(point.clone())?, MouseButton::Left)
                .await?;
        }
        if let Some(id) = step["focus"].as_str() {
            ui.find_by_id(id).await?.focus().await?;
        }
        if let Some(key) = step["key"].as_str() {
            let key = match key {
                "Space" => NamedKey::Space,
                "Enter" => NamedKey::Enter,
                "Tab" => NamedKey::Tab,
                _ => anyhow::bail!("unknown fixture key {key}"),
            };
            ui.press_key(Key::Named(key)).await?;
        }
        ui.wait_until_idle(timeout).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut checked = Vec::new();
        let mut focus = None;
        for id in IDS {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            assert_eq!(node.role, SemanticRole::Checkbox);
            checked.push(node.checked.unwrap());
            if node.focused {
                focus = Some(id);
            }
            if name == "initial" {
                let b = node.bounds;
                bounds.push([b.x, b.y, b.width, b.height]);
            }
        }
        let Some(AutomationValue::Text(changes)) = &snapshot
            .unique_node_by_automation_id("changes")
            .unwrap()
            .value
        else {
            anyhow::bail!("native callback readout is missing");
        };
        let changes: Value = serde_json::from_str(changes)?;
        states
            .push(json!({ "name": name, "checked": checked, "focus": focus, "changes": changes }));
        if matches!(name, "initial" | "corner" | "space") {
            ui.screenshot_logical((0, 0, 240, 132))
                .await?
                .save(output.join(format!("native-{name}.png")))?;
        }
    }
    std::fs::write(
        output.join("native.json"),
        serde_json::to_vec_pretty(&json!({ "bounds": bounds, "states": states }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Checkbox surface".into(),
        width: 240,
        height: 132,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CHECKBOX_ARTIFACTS").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("checkbox-surface").step("pointer route", capture),
        );
    }
    AppRunner::new(App { window }).run(())
}
