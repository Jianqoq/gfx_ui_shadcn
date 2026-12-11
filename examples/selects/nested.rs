//! Windows replay of composed Select focus, dismissal, and outside activation.
use anyhow::Context;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    dialog::{
        Dialog, DialogActionEvents, DialogChangeReason, DialogDescription, DialogEvents,
        DialogProps, DialogState, DialogTitle, DialogTrigger,
    },
    gfx_ui::{
        Command,
        automation::AutomationScenario,
        build::{BuildContext, Widget},
        elements::{DynChildren, Rect},
        errors::Result,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::State,
    },
    select::{
        Select, SelectChangeReason, SelectContentProps, SelectEvents, SelectItem, SelectItemProps,
        SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, time::Duration};

#[derive(Clone)]
struct Observations {
    value: State<String>,
    record: Rc<RefCell<Record>>,
}
#[derive(Default)]
struct Record {
    events: Vec<Value>,
    outside: u32,
}
impl Observations {
    fn change(&self, f: impl FnOnce(&mut Record)) -> anyhow::Result<()> {
        let mut record = self.record.borrow_mut();
        f(&mut record);
        self.value.set(serde_json::to_string(&json!({
            "events": record.events,
            "outside": record.outside,
        }))?);
        Ok(())
    }
    fn event(&self, layer: &str, open: bool, reason: &str) -> anyhow::Result<()> {
        self.change(|record| {
            record
                .events
                .push(json!({ "layer": layer, "open": open, "reason": reason }))
        })
    }
}

#[derive(Clone, Copy)]
struct InnerProps {
    held: bool,
    modal: bool,
}

#[component(hierarchy:root {select trigger})]
struct Choice {
    #[child]
    root: Rect,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

impl Choice {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        observed: &Observations,
        props: InnerProps,
        nested: bool,
    ) -> Result<()> {
        let layer = if nested { "outer" } else { "inner" };
        let mut state = SelectState::single_with(Some("apple".to_owned()), Clone::clone);
        if !nested && props.held {
            state = state.with_manual_unmount();
        }
        state.modal.set(!nested && props.modal);
        let report = observed.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_open_change: Some(Rc::new(move |open, event| {
                    let reason = match event.reason {
                        SelectChangeReason::TriggerPress => "trigger-press",
                        SelectChangeReason::EscapeKey => "escape-key",
                        SelectChangeReason::OutsidePress => "outside-press",
                        SelectChangeReason::FocusOut => "focus-out",
                        SelectChangeReason::CancelOpen => "cancel-open",
                        _ => anyhow::bail!("unexpected Select change: {:?}", event.reason),
                    };
                    report.event(layer, open, reason)
                })),
                ..Default::default()
            },
        )?;
        let owner = self.select.context();
        self.trigger
            .configure(ctx, theme, &owner, SelectTriggerProps::default())?;
        self.trigger.automation_id(format!("{layer}-trigger"));
        self.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")?;
        self.root.align_items(align_start());
        let palette = theme.clone();
        let observed = observed.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            theme,
            SelectContentProps {
                align_item_with_trigger: false,
                ..Default::default()
            },
            move |content, ctx, owner| {
                content.popup_mut().automation_id(format!("{layer}-popup"));
                if !nested && props.held {
                    let popup = content.popup_id();
                    let owner = owner.clone();
                    let release =
                        Command::new("nested-release", "Release Select", move |_| owner.unmount());
                    content.popup_mut().on_mounted(ctx, move |event| {
                        event.build_context()?.register_command(popup, &release)?;
                        Ok(())
                    });
                }
                let body = content.body_mut();
                body.flex_direction(flex_column())
                    .align_items(align_start());
                for (value, label) in [("apple", "Apple"), ("banana", "Banana")] {
                    let theme = palette.clone();
                    let owner = owner.clone();
                    body.handle()
                        .push_with::<SelectItem, _>(move |item, ctx| {
                            item.automation_id(format!("{layer}-{value}"));
                            item.configure(
                                ctx,
                                &theme,
                                &owner,
                                SelectItemProps::new(value.into(), label),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                }
                if nested {
                    let theme = palette.clone();
                    let observed = observed.clone();
                    body.handle()
                        .push_with::<Choice, _>(move |inner, ctx| {
                            inner.configure(ctx, &theme, &observed, props, false)
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )
    }
}

#[component(hierarchy:root {title description before inner after})]
struct DialogBody {
    #[child]
    root: Rect,
    #[child]
    title: DialogTitle,
    #[child]
    description: DialogDescription,
    #[child]
    before: Button,
    #[child]
    inner: Choice,
    #[child]
    after: Button,
}

#[component(hierarchy:root {dialog trigger})]
struct DialogLayer {
    #[child]
    root: Rect,
    #[child]
    dialog: Dialog,
    #[child]
    trigger: DialogTrigger<Button>,
}

impl DialogLayer {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        observed: &Observations,
        props: InnerProps,
    ) -> Result<()> {
        let events = observed.clone();
        let capture = observed.clone();
        self.dialog.configure::<DialogBody, _>(
            ctx,
            theme,
            &DialogState::new(false),
            DialogProps {
                show_close_button: false,
                ..Default::default()
            },
            DialogEvents::new(move |open, event| {
                let reason = match event.reason {
                    DialogChangeReason::TriggerPress => "trigger-press",
                    DialogChangeReason::EscapeKey => "escape-key",
                    DialogChangeReason::OutsidePress => "outside-press",
                    DialogChangeReason::FocusOut => "focus-out",
                    _ => anyhow::bail!("unexpected Dialog change: {:?}", event.reason),
                };
                events.event("outer", open, reason)
            }),
            move |body, ctx, owner| {
                let theme = owner.theme()?;
                owner
                    .popup_semantics()
                    .context("dialog popup")?
                    .set_automation_id("outer-popup");
                body.root
                    .flex_direction(flex_column())
                    .align_items(align_start())
                    .gap(px(8.));
                body.root
                    .automation_id("dialog-log")
                    .semantic_value(&capture.value);
                body.title.configure_in(ctx, &theme, "Options", owner)?;
                body.description
                    .configure_in(ctx, &theme, "Choose a value", owner)?;
                for (button, id, label) in [
                    (&mut body.before, "before", "Before"),
                    (&mut body.after, "after", "After"),
                ] {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label,
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )?;
                    button.automation_id(id);
                }
                body.inner.configure(ctx, &theme, &capture, props, false)
            },
        )?;
        self.trigger.configure(
            ctx,
            theme,
            &self.dialog.context(),
            ButtonProps {
                label: "Open dialog",
                ..Default::default()
            },
            None,
            DialogActionEvents::default(),
        )?;
        self.trigger.automation_id("outer-trigger");
        self.root.align_items(align_start());
        Ok(())
    }
}

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_SELECT_NESTED").is_some()
}

fn case(style: Style) -> anyhow::Result<Value> {
    let name = std::env::var("SHADCN_SELECT_NESTED")?;
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../tests/fixtures/select-nested-browser.json"
    ))?;
    cases
        .into_iter()
        .find(|scene| scene["style"] == style && scene["name"] == name)
        .context("unknown nested Select case")
}

pub fn populate(root: &mut DynChildren, style: Style) -> Result<()> {
    let case = case(style)?;
    let props = InnerProps {
        held: case["held"] == true,
        modal: case["innerModal"] == true,
    };
    let theme = Theme::new(Mode::Light, style);
    theme.motion.set(MotionPolicy::Instant);
    root.flex_direction(flex_row())
        .align_items(align_start())
        .gap(px(8.))
        .pad_left(px(32.))
        .pad_top(px(32.));
    root.surface_mut().color(theme.tokens.get_val().background);
    let observed = Observations {
        value: State::new(String::new()),
        record: Rc::new(RefCell::new(Record::default())),
    };
    observed.change(|_| {})?;
    let palette = theme.clone();
    let capture = observed.clone();
    root.handle()
        .push_with::<Button, _>(move |button, ctx| {
            let count = capture.clone();
            button.configure(
                ctx,
                &palette,
                ButtonProps {
                    label: "Outside",
                    ..Default::default()
                },
                ButtonEvents::new(move |_| count.change(|record| record.outside += 1)),
            )?;
            button
                .automation_id("outside")
                .semantic_value(&capture.value);
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    if case["nested"] == "dialog" {
        root.handle()
            .push_with::<DialogLayer, _>(move |dialog, ctx| {
                dialog.configure(ctx, &theme, &observed, props)
            })
            .map_err(anyhow::Error::from)?;
    } else {
        root.handle()
            .push_with::<Choice, _>(move |choice, ctx| {
                choice.configure(ctx, &theme, &observed, props, true)
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

pub fn scenario(style: &str) -> AutomationScenario {
    let style = if style == "vega" {
        Style::Vega
    } else {
        Style::Nova
    };
    AutomationScenario::new("native-select-nested").step(
        "match nested source checkpoints",
        move |ui| async move {
            let spec = case(style)?;
            ui.wait_for_id("outer-trigger").visible().await?;
            let actions = spec["actions"].as_array().unwrap();
            let mut differences = Vec::new();
            for (step, expected) in spec["checkpoints"].as_array().unwrap().iter().enumerate() {
                if let Some(action) = step.checked_sub(1).and_then(|i| actions.get(i)) {
                    match action["type"].as_str().unwrap() {
                        "click" | "quick-click" => {
                            ui.find_by_id(action["target"].as_str().unwrap())
                                .await?
                                .click()
                                .await?
                        }
                        "held-click" => {
                            let target = ui.find_by_id(action["target"].as_str().unwrap()).await?;
                            let point = target
                                .snapshot()
                                .await?
                                .bounds
                                .center()
                                .context("trigger center")?;
                            ui.move_mouse(point).await?;
                            ui.mouse_down(MouseButton::Left).await?;
                            ui.render_frame().await?;
                            ui.mouse_up(MouseButton::Left).await?;
                        }
                        "key" => {
                            let key = match action["key"].as_str().unwrap() {
                                "Escape" => NamedKey::Escape,
                                "Tab" => NamedKey::Tab,
                                _ => anyhow::bail!("unknown nested key"),
                            };
                            ui.press_key(Key::Named(key)).await?;
                        }
                        "outside" => ui.click((60., 48.), MouseButton::Left).await?,
                        "release" => ui.invoke_command("nested-release").await?,
                        other => anyhow::bail!("unknown nested action {other}"),
                    }
                }
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                let node = |id| snapshot.unique_node_by_automation_id(id);
                let log = node("dialog-log")
                    .or_else(|| node("outside"))
                    .context("missing nested observation")?;
                let Some(AutomationValue::Text(record)) = &log.value else {
                    anyhow::bail!("missing nested Select observations")
                };
                let record: Value = serde_json::from_str(record)?;
                let focus = snapshot
                    .nodes
                    .iter()
                    .find(|node| node.focused)
                    .and_then(|node| node.automation_id.as_deref());
                let outer_visible = node("outer-popup").is_some();
                let outer_expanded = if spec["nested"] == "dialog" && outer_visible {
                    // Modal semantics isolate the Dialog's underlying trigger.
                    Some(true)
                } else {
                    node("outer-trigger").and_then(|node| node.expanded)
                };
                let actual = json!({
                    "outerExpanded": outer_expanded,
                    "innerExpanded": node("inner-trigger").and_then(|node| node.expanded),
                    "outerVisible": outer_visible,
                    "innerVisible": node("inner-popup").is_some(),
                    "focus": focus,
                    "events": record["events"],
                    "outside": record["outside"],
                });
                for (field, value) in actual.as_object().unwrap() {
                    if value != &expected[field] {
                        differences.push(format!(
                            "step {step} {field}: {value} != {}",
                            expected[field]
                        ));
                    }
                }
            }
            anyhow::ensure!(
                differences.is_empty(),
                "{:?}/{} {}",
                style,
                spec["name"],
                differences.join("\n")
            );
            println!(
                "{:?}/{} matched the nested Select replay",
                style, spec["name"]
            );
            Ok(())
        },
    )
}
