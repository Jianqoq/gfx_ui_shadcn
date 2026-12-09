//! Reset the bound native radio inputs, then reactivate them through keyboard events.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::State,
    },
    radio_group::{
        RadioGroup, RadioGroupEvents, RadioGroupItem, RadioGroupItemProps, RadioGroupItemState,
        RadioGroupProps, RadioGroupState,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn style_name() -> String {
    std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into())
}

fn has_default() -> bool {
    std::env::var_os("SHADCN_RADIO_EMPTY").is_none()
}

#[component(hierarchy:root {form {group}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    group: RadioGroup,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if style_name() == "vega" {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(Mode::Light, style);
        let state = RadioGroupState::new(has_default().then(|| "b".to_owned()));
        state.required.set(true);
        let changes = Rc::new(RefCell::new(Vec::new()));
        let report_changes = changes.clone();
        self.root.pad(px(24.));
        self.form
            .configure(ctx, FormProps::default(), FormEvents::default())?;
        self.group.configure(
            ctx,
            &theme,
            &state,
            RadioGroupProps {
                name: Some("choice"),
                ..Default::default()
            },
            RadioGroupEvents::new(move |value: &String, _| {
                changes.borrow_mut().push(value.clone());
                Ok(ChangeDecision::Accept)
            }),
        )?;
        for (value, label) in [("a", "Form A"), ("b", "Form B"), ("c", "Form C")] {
            let group = self.group.context();
            let theme = theme.clone();
            self.group
                .handle()
                .push_with::<RadioGroupItem, _>(move |item, ctx| {
                    let state = RadioGroupItemState::default();
                    state.disabled.set(value == "c");
                    item.configure(
                        ctx,
                        &theme,
                        &state,
                        RadioGroupItemProps {
                            group: Some(&group),
                            accessible_name: Some(label),
                            ..RadioGroupItemProps::new(value.to_owned())
                        },
                    )?;
                    item.automation_id(value);
                    Ok(())
                })?;
        }
        let form = self.form.context();
        form.bind(
            ctx,
            self.group.as_ref(),
            FieldProps {
                name: Some("choice"),
            },
        )?;
        let reset = form.clone();
        ctx.register_command(
            self.id(),
            &Command::new("reset", "Reset form", move |event| {
                reset.reset(event)?;
                Ok(())
            }),
        )?;
        let report = State::new(String::new());
        let report_value = report.clone();
        let group = self.group.context();
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read form state", move |event| {
                let ctx = event.build_context()?;
                let selected = state
                    .value
                    .get_ref()
                    .as_deref()
                    .map(|value| format!("Form {}", value.to_uppercase()));
                let entries = form.data(&ctx)?.entries;
                let submission = group.submission().map(|value| (value.name, value.value));
                anyhow::ensure!(submission.iter().eq(entries.iter()));
                report_value.set(
                    json!({
                        "entries": entries,
                        "valid": form.check_validity(&ctx)?,
                        "selected": selected,
                        "changes": &*report_changes.borrow(),
                    })
                    .to_string(),
                );
                Ok(())
            }),
        )?;
        self.root.automation_id("report").semantic_value(&report);
        Ok(())
    }
}

async fn record(ui: &UiAutomation, phase: &str) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let Some(AutomationValue::Text(report)) = snapshot
        .unique_node_by_automation_id("report")
        .and_then(|node| node.value.as_ref())
    else {
        anyhow::bail!("missing form report");
    };
    let mut report: Value = serde_json::from_str(report)?;
    report["phase"] = json!(phase);
    for (id, label) in [("a", "Form A"), ("b", "Form B"), ("c", "Form C")] {
        let node = snapshot
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("missing radio {id}"))?;
        anyhow::ensure!(node.checked == Some(report["selected"] == label));
    }
    Ok(report)
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    async fn select(ui: &UiAutomation, id: &str) -> anyhow::Result<()> {
        ui.find_by_id(id).await?.focus().await?;
        ui.press_key(Key::Named(NamedKey::Space)).await?;
        Ok(())
    }
    ui.wait_for_id("a").visible().await?;
    let mut states = vec![record(&ui, "initial").await?];
    select(&ui, "a").await?;
    states.push(record(&ui, "selected").await?);
    ui.invoke_command("reset").await?;
    states.push(record(&ui, "reset").await?);
    select(&ui, "a").await?;
    states.push(record(&ui, "reactivated").await?);
    ui.invoke_command("reset").await?;
    select(&ui, "b").await?;
    states.push(record(&ui, "selected-default").await?);
    std::fs::write(
        format!(
            "artifacts/native-radio-reset-{}{}.json",
            style_name(),
            if has_default() { "" } else { "-empty" }
        ),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Radio form reset".into(),
        width: 400,
        height: 240,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("radio-form-reset")
                .step("Check reset and reactivation", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
