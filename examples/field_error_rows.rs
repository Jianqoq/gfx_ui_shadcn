//! Compare retained FieldError rows with the pinned browser recipe.
use gfx_ui_shadcn::{
    field::{FieldError, FieldErrorState},
    gfx_ui::{
        Brush, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        var::{StateCell, batch},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{collections::HashMap, path::PathBuf, time::Duration};

const SIZE: (u32, u32) = (376, 152);
const STEPS: &str = include_str!("../tests/fixtures/field-error-rows.json");

#[component(hierarchy:root {feedback})]
struct Scene {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    feedback: FieldError,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        let colors = theme.tokens.get_val();
        let direction = StateCell::new(LayoutDirection::Ltr);
        self.root.configure(ctx, &direction)?;
        self.root
            .root
            .width(pct(100.))
            .height(pct(100.))
            .color(colors.background);
        theme.provide_text_style(ctx, self.root.id())?;

        let state = FieldErrorState::default();
        self.feedback.configure(ctx, &theme, &state)?;
        self.feedback
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(px(328.));
        self.feedback
            .custom
            .handle()
            .set_with::<Text, _>(move |text, _| {
                text.text("Custom feedback".to_owned())
                    .color(Brush::Solid(colors.destructive))
                    .font_size(14.0)
                    .line_height(20.0)
                    .semantic_role(SemanticRole::Label)
                    .accessible_name("Custom feedback");
                Ok(())
            })?;

        for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
            let phase = step["phase"].as_str().expect("fixture phase");
            let messages = serde_json::from_value::<Vec<Option<String>>>(step["errors"].clone())?;
            let children = step["children"].as_str().map(str::to_owned);
            let custom = step["custom"].as_bool().unwrap_or(false);
            let flow = match step["direction"].as_str() {
                Some("rtl") => LayoutDirection::Rtl,
                _ => LayoutDirection::Ltr,
            };
            let direction = direction.clone();
            let state = state.clone();
            ctx.register_command(
                self.id(),
                &Command::new(
                    format!("feedback-{phase}"),
                    "Change Field feedback",
                    move |_| {
                        batch(|| {
                            state.errors.set_if_changed(messages.clone());
                            state.children.set_if_changed(children.clone());
                            state.has_custom_content.set_if_changed(custom);
                            direction.set_if_changed(flow);
                        });
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(std::env::var_os("SHADCN_FIELD_ERROR_ROWS_ARTIFACTS").unwrap());
    let mut states = Vec::new();
    let mut identities = HashMap::new();
    for step in serde_json::from_str::<Vec<Value>>(STEPS)? {
        let phase = step["phase"].as_str().expect("fixture phase");
        ui.invoke_command(format!("feedback-{phase}")).await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let visible = |role| {
            snapshot
                .nodes
                .iter()
                .find(|node| node.role == role && node.visible)
        };
        let alert = visible(SemanticRole::Alert);
        let list = visible(SemanticRole::List);
        let text = if list.is_none() {
            visible(SemanticRole::Label).and_then(|node| node.name.as_deref())
        } else {
            None
        };
        let rows: Vec<_> = snapshot
            .nodes
            .iter()
            .filter(|node| node.role == SemanticRole::ListItem && node.visible)
            .map(|node| {
                let next = identities.len() + 1;
                let id = *identities.entry(node.id).or_insert(next);
                let b = node.bounds;
                json!({"id": id, "text": node.name, "bounds": [b.x, b.y, b.width, b.height]})
            })
            .collect();
        states.push(json!({
            "phase": phase, "alert": alert.is_some(), "list": list.is_some(), "text": text, "rows": rows,
        }));
        if step["frame"].as_bool() == Some(true) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(output.join(format!("native-{phase}.png")))?;
        }
    }
    std::fs::write(
        output.join("native.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Field validation feedback".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("field-error-rows").step("Feedback changes", capture),
    );
    AppRunner::new(App { window }).run(())
}
