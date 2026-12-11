//! Real Windows replay of manual exit ownership, retained focus and explicit release.
use anyhow::Context;
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        automation::AutomationScenario,
        build::Widget,
        elements::DynChildren,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::State,
    },
    select::{
        Select, SelectChangeReason, SelectContentProps, SelectEvents, SelectFinalFocus, SelectItem,
        SelectItemProps, SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{Mode, Theme},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

#[component(hierarchy:root {select trigger})]
struct Host {
    #[child]
    root: DynChildren,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

#[derive(Default)]
struct Record {
    mounted: usize,
    identity: Option<usize>,
    complete: Vec<bool>,
    requests: Vec<&'static str>,
}

impl Record {
    fn publish(&self, output: &State<String>) -> anyhow::Result<()> {
        output.set(serde_json::to_string(&serde_json::json!({
            "identity": self.identity,
            "complete": self.complete,
            "requests": self.requests,
        }))?);
        Ok(())
    }
}

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_SELECT_MANUAL_UNMOUNT").is_some()
}

fn case(style: Style) -> anyhow::Result<serde_json::Value> {
    let name = std::env::var("SHADCN_SELECT_MANUAL_UNMOUNT")?;
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-manual-unmount-browser.json"
    ))?;
    cases
        .into_iter()
        .find(|case| case["name"] == name && case["style"] == style)
        .context("unknown manual Select acceptance case")
}

pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let spec = case(style)?;
    let preserve = spec["preserve"] == true;
    let controlled = matches!(spec["callback"].as_str(), Some("accept" | "defer"))
        && spec["name"] != "callback-cold";
    let callback = spec["callback"].as_str().map(str::to_owned);
    root.width(px(760.)).height(px(640.));
    let theme = Theme::new(Mode::Light, style);
    theme.motion.set(MotionPolicy::Instant);
    root.surface_mut().color(theme.tokens.get_val().background);
    let command_owner = root.id();
    root.handle()
        .push_with::<Host, _>(move |host, ctx| {
            let state = SelectState::single_with(Some("apple".to_owned()), Clone::clone)
                .with_manual_unmount();
            let open = state.open.clone();
            let state = if controlled {
                state.with_controlled_open(open.clone())
            } else {
                state
            };
            state.modal.set(false);
            let owner = host.select.context();
            let release = owner.clone();
            let records = Rc::new(RefCell::new(Record::default()));
            let output = State::new(String::new());
            records.borrow().publish(&output)?;
            host.root
                .automation_id("manual-root")
                .semantic_value(&output);
            let completed = records.clone();
            let report = output.clone();
            let requests = records.clone();
            let request_report = output.clone();
            host.select.configure(
                ctx,
                &state,
                SelectEvents {
                    on_open_change: Some(Rc::new(move |next, event| {
                        if !next && let Some(callback) = callback.as_deref() {
                            anyhow::ensure!(event.reason == SelectChangeReason::EscapeKey);
                            {
                                let mut record = requests.borrow_mut();
                                record.requests.push("escape-key");
                                record.publish(&request_report)?;
                            }
                            release.unmount()?;
                            if callback == "cancel" {
                                event.cancel();
                            } else if callback == "accept" && controlled {
                                open.set(false);
                            }
                        }
                        Ok(())
                    })),
                    on_open_change_complete: Some(Rc::new(move |open| {
                        let mut record = completed.borrow_mut();
                        record.complete.push(open);
                        record.publish(&report)
                    })),
                    ..Default::default()
                },
            )?;
            host.trigger
                .configure(ctx, &theme, &owner, SelectTriggerProps::default())?;
            host.trigger
                .automation_id("select-trigger")
                .position(absolute())
                .inset_left(px(48.))
                .inset_top(px(48.));
            host.trigger
                .content_mut()
                .configure(ctx, &owner, "Choose")?;
            let palette = theme.clone();
            host.select.set_content::<SelectItem, _>(
                ctx,
                &theme,
                SelectContentProps {
                    align_item_with_trigger: false,
                    ..Default::default()
                },
                move |content, ctx, owner| {
                    if preserve {
                        content.set_final_focus(SelectFinalFocus::Preserve);
                    }
                    content.popup_mut().automation_id("select-content");
                    content.body_mut().automation_id("select-item").configure(
                        ctx,
                        &palette,
                        owner,
                        SelectItemProps::new("apple".into(), "Apple"),
                    )?;
                    let identity = Rc::new(Cell::new(None));
                    let mounted_identity = identity.clone();
                    let mounted_records = records.clone();
                    let mounted_output = output.clone();
                    content.popup_mut().on_mounted(ctx, move |_| {
                        let mut record = mounted_records.borrow_mut();
                        record.mounted += 1;
                        record.identity = Some(record.mounted);
                        mounted_identity.set(record.identity);
                        record.publish(&mounted_output)
                    });
                    let records = records.clone();
                    let output = output.clone();
                    ctx.on_unmount(content.popup_id(), move |_| {
                        let mut record = records.borrow_mut();
                        if identity.get().is_some() && record.identity == identity.get() {
                            record.identity = None;
                            record.publish(&output)?;
                        }
                        Ok(())
                    })?;
                    Ok(())
                },
            )?;
            let [open, close] =
                [("manual-open", true), ("manual-close", false)].map(|(id, open)| {
                    let state = state.open.clone();
                    Command::new(id, id, move |_| {
                        state.set(open);
                        Ok(())
                    })
                });
            let release = Command::new("manual-release", "Release Select popup", move |_| {
                owner.unmount()
            });
            host.root.on_mounted(ctx, move |event| {
                let mut ctx = event.build_context()?;
                for command in [&open, &close, &release] {
                    ctx.register_command(command_owner, command)?;
                }
                Ok(())
            });
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}

pub fn scenario(style: &str) -> AutomationScenario {
    let style = if style == "vega" {
        Style::Vega
    } else {
        Style::Nova
    };
    AutomationScenario::new("native-select-manual-unmount").step(
        "source focus, mounted identity and completion order",
        move |ui| async move {
            let spec = case(style)?;
            ui.wait_for_id("select-trigger").visible().await?;
            if spec["warm"] == true {
                ui.find_by_id("select-trigger").await?.focus().await?;
            }
            for (step, expected) in spec["frames"].as_array().unwrap().iter().enumerate() {
                let action = expected["action"].as_str().unwrap();
                let command = match action {
                    "initial" | "escape" => None,
                    "open" => Some("manual-open"),
                    "close" | "close-in-flight" => Some("manual-close"),
                    "release" => Some("manual-release"),
                    _ => anyhow::bail!("unknown manual Select action {action}"),
                };
                if let Some(command) = command {
                    ui.invoke_command(command).await?;
                } else if action == "escape" {
                    ui.press_key(Key::Named(NamedKey::Escape)).await?;
                }
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                let root = snapshot
                    .unique_node_by_automation_id("manual-root")
                    .unwrap();
                let trigger = snapshot
                    .unique_node_by_automation_id("select-trigger")
                    .unwrap();
                let Some(AutomationValue::Text(value)) = &root.value else {
                    anyhow::bail!("missing manual Select observations");
                };
                let record: serde_json::Value = serde_json::from_str(value)?;
                if expected.get("requests").is_some() {
                    anyhow::ensure!(
                        record["requests"] == expected["requests"],
                        "{:?}/{} step {step}: close requests differ",
                        style,
                        spec["name"]
                    );
                }
                let focus = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.focused)
                    .and_then(|node| node.automation_id.as_deref());
                let observed = serde_json::json!({
                    "identity": record["identity"],
                    "complete": record["complete"],
                    "open": trigger.expanded,
                    "painted": snapshot.unique_node_by_automation_id("select-content").is_some(),
                    "focus": focus,
                });
                for (key, value) in observed.as_object().unwrap() {
                    anyhow::ensure!(
                        value == &expected[key],
                        "{:?}/{} step {step} {action} {key}: {value} != {}",
                        style,
                        spec["name"],
                        expected[key],
                    );
                }
            }
            println!("{:?}/{} matched manual exit replay", style, spec["name"]);
            Ok(())
        },
    )
}
