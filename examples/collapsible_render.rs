//! Real-window comparison for the pinned Collapsible author-render contract.
#[path = "collapsible_render/dimensions.rs"]
mod dimensions;
#[path = "collapsible_render/keyframes.rs"]
mod keyframes;
#[path = "collapsible_render/parts.rs"]
mod parts;
#[path = "collapsible_render/presence.rs"]
mod presence;
use gfx_ui_shadcn::{
    collapsible::{
        Collapsible, CollapsibleContent, CollapsibleEvents, CollapsibleState,
        CollapsibleTriggerRender, CollapsibleTriggerRenderLink, CollapsibleTriggerRenderProps,
    },
    data::Attributes,
    field::{FieldSet, GroupKind},
    form::{ButtonFormProps, ButtonType, Form, FormEvents},
    gfx_ui::{
        Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use serde_json::{Value, json};
use std::{rc::Rc, time::Duration};

#[derive(Clone, Default)]
struct Log {
    events: State<Vec<String>>,
    navigated: StateCell<bool>,
}
impl Log {
    fn push(&self, event: impl Into<String>) {
        self.events.update(|events| events.push(event.into()));
    }
}

#[component(hierarchy:surface {caption})]
struct Authored {
    #[child]
    surface: Rect,
    #[child]
    caption: Text,
}

#[component(hierarchy:root {trigger panel})]
struct Disclosure {
    #[child]
    root: Collapsible,
    #[child]
    trigger: CollapsibleTriggerRender<Authored>,
    #[child]
    panel: CollapsibleContent,
}

impl Disclosure {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        scenario: &str,
        log: &Log,
    ) -> anyhow::Result<()> {
        let is_link = scenario.starts_with("link");
        let is_div = scenario.ends_with("div");
        let report = log.clone();
        let veto = scenario == "veto";
        self.root.configure(
            ctx,
            &CollapsibleState::default(),
            CollapsibleEvents::new(move |open, event| {
                report.push(if open { "open" } else { "close" });
                if veto {
                    event.cancel();
                }
                Ok(())
            }),
        )?;
        let context = self.root.context();
        let authored = self.trigger.content_mut();
        authored
            .surface
            .width(px(224.0))
            .height(px(38.0))
            .pad_left(px(12.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .color(Color::rgb(220, 230, 244))
            .automation_id("trigger")
            .accessible_name("Authored disclosure");
        authored
            .caption
            .text("Custom disclosure".to_owned())
            .automation_id("caption");
        let author = log.clone();
        let cancel_component = scenario == "link-component-cancel";
        let cancel_default = scenario == "link-default-cancel";
        authored.surface.on_activated(ctx, move |event| {
            author.push("author");
            if cancel_component {
                event.prevent_component_action();
            }
            if cancel_default {
                event.prevent_default();
            }
            Ok(())
        });
        let navigation = log.navigated.clone();
        let link = CollapsibleTriggerRenderLink::new("#destination", move |destination, event| {
            anyhow::ensure!(destination == "#destination");
            navigation.set(true);
            event.request_clear_focus();
            Ok(())
        });
        let attributes = State::new(Attributes::default().with("slot", "authored-trigger"));
        self.trigger.configure(
            ctx,
            &context,
            CollapsibleTriggerRenderProps {
                native_button: !is_link && !is_div,
                disabled: Some(scenario.starts_with("disabled")),
                attributes: Some(&attributes),
                link: is_link.then_some(&link),
                form: if scenario == "submit" {
                    ButtonFormProps {
                        button_type: ButtonType::Submit,
                        name: Some("source"),
                        value: "trigger",
                        ..Default::default()
                    }
                } else {
                    ButtonFormProps::default()
                },
                ..Default::default()
            },
        )?;
        self.panel.automation_id("panel");
        self.panel
            .configure::<Text, _>(ctx, &context, Default::default(), |text, _| {
                text.text("Expanded details".to_owned());
                Ok(())
            })?;
        Ok(())
    }
}

#[component(hierarchy:form {fieldset})]
struct Scene {
    #[child]
    form: Form,
    #[child]
    fieldset: FieldSet,
}
impl WidgetInit for Scene {
    type Args<'a> = String;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, scenario: String) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.provide_text_style(ctx, self.id())?;
        let log = Log::default();
        let submitted = log.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, _| {
                    submitted.push(format!("submit:{}", data.get("source").unwrap_or_default()));
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let report = log.clone();
        self.form
            .pad(px(20.0))
            .automation_id("fixture")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(json!({
                    "events": &*report.events.get_ref(), "navigated": report.navigated.get_val(),
                }).to_string())
            }));
        self.fieldset.configure(
            &theme,
            Some(&StateCell::new(scenario.starts_with("fieldset"))),
            GroupKind::Default,
        );
        let content = self.fieldset.content.handle();
        if scenario.starts_with("parts-") {
            self.form.width(pct(100.0)).height(pct(100.0));
            self.form.root.surface_mut().color(Color::WHITE);
            if scenario.starts_with("parts-mounted") {
                content.push_with::<presence::Disclosure, _>(move |body, ctx| {
                    body.configure(ctx, &scenario)?;
                    Ok(())
                })?;
            } else {
                content.push_with::<parts::Disclosure, _>(move |body, ctx| {
                    body.configure(ctx, &scenario)?;
                    Ok(())
                })?;
            }
        } else {
            content.push_with::<Disclosure, _>(move |body, ctx| {
                body.configure(ctx, &scenario, &log)?;
                Ok(())
            })?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation, scenario: String) -> anyhow::Result<()> {
    let browser: Value =
        serde_json::from_slice(&std::fs::read("artifacts/browser-collapsible-render.json")?)?;
    let expected = browser[&scenario].as_array().unwrap();
    ui.wait_for_id("trigger").visible().await?;
    let trigger = ui.find_by_id("trigger").await?;
    let identity = trigger.snapshot().await?.id;
    for step in expected {
        let action = step["action"].as_str().unwrap();
        match action {
            "initial" => {}
            "enter" => {
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.press_key(Key::Named(NamedKey::Enter)).await?;
            }
            "space" => {
                if scenario.starts_with("link") {
                    trigger.focus().await?;
                }
                ui.press_key(Key::Named(NamedKey::Space)).await?;
            }
            "child-click" => {
                let caption = ui.find_by_id("caption").await?.snapshot().await?;
                ui.click(caption.bounds.center().unwrap(), MouseButton::Left)
                    .await?;
            }
            _ => anyhow::bail!("Unknown fixture action {action}"),
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let owner = snapshot.unique_node_by_automation_id("trigger").unwrap();
        anyhow::ensure!(owner.id == identity, "{scenario}: replaced authored root");
        anyhow::ensure!(
            owner.role == SemanticRole::Button
                && owner.name.as_deref() == Some("Authored disclosure")
        );
        let log = match &snapshot
            .unique_node_by_automation_id("fixture")
            .unwrap()
            .value
        {
            Some(AutomationValue::Text(value)) => serde_json::from_str::<Value>(value)?,
            _ => anyhow::bail!("Missing authored Trigger event log"),
        };
        let actual = json!({
            "width": owner.bounds.width, "height": owner.bounds.height, "focused": owner.focused,
            "expanded": owner.expanded, "disabled": owner.disabled, "controls": !owner.controls.is_empty(),
            "events": log["events"], "navigated": log["navigated"],
        });
        for (key, value) in actual.as_object().unwrap() {
            let equal = if matches!(key.as_str(), "width" | "height") {
                (value.as_f64().unwrap() - step[key].as_f64().unwrap()).abs() < 0.03
            } else {
                *value == step[key]
            };
            anyhow::ensure!(
                equal,
                "{scenario}/{action} {key}: native {value}, Chromium {}",
                step[key]
            );
        }
    }
    println!(
        "{scenario}: {} authored trigger states match Chromium",
        expected.len()
    );
    Ok(())
}

#[app(hierarchy:window,args:String)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let case = std::env::var("SHADCN_CASE").unwrap_or_else(|_| "button".into());
    let scenario = case.clone();
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Authored Collapsible".into(),
        width: 360,
        height: 220,
        default_font: Some(FONT_FAMILY),
        base_color: Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("collapsible-render").step(
            "Use the authored disclosure",
            move |ui| {
                let scenario = scenario.clone();
                async move {
                    if scenario == "parts-keyframes" {
                        keyframes::capture(ui).await
                    } else if scenario == "parts-dimensions" {
                        dimensions::capture(ui).await
                    } else if scenario.starts_with("parts-") {
                        parts::capture(ui, &scenario).await
                    } else {
                        capture(ui, scenario).await
                    }
                }
            },
        ),
    );
    AppRunner::new(Demo { window }).run(case)
}
