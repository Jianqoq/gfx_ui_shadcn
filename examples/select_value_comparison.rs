//! Compares directional value matching, actual focus and submission with Chromium.
use anyhow::Context;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildId, DynChildren, DynChildrenHandle, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemProps, SelectSelection,
        SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, time::Duration};

#[derive(Clone, PartialEq)]
struct Choice {
    key: &'static str,
    item: bool,
}

fn stored(key: &'static str) -> Choice {
    Choice { key, item: false }
}

fn title(value: &Choice) -> String {
    format!(
        "{} {}",
        if value.item { "Option" } else { "Stored" },
        value.key.to_ascii_uppercase()
    )
}

fn wire(value: &Choice) -> String {
    format!(
        "{}:{}",
        if value.item { "option" } else { "stored" },
        value.key
    )
}

fn json_selection(value: &SelectSelection<Choice>) -> Value {
    let project = |value: &Choice| json!({"key": value.key, "item": value.item});
    match value {
        SelectSelection::Single(value) => value.as_ref().map_or(Value::Null, project),
        SelectSelection::Multiple(values) => Value::Array(values.iter().map(project).collect()),
    }
}

struct Profile {
    style: String,
    multiple: bool,
    aligned: bool,
}

impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            multiple: std::env::var("SHADCN_SELECT_MULTIPLE").as_deref() == Ok("1"),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }
}

struct Rows {
    host: DynChildrenHandle,
    c: DynChildId,
    d: Option<DynChildId>,
}

#[component(hierarchy:root {select trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: Select<Choice>,
    #[child]
    trigger: SelectTrigger<Choice, SelectValue>,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let profile = Profile::read();
        let theme = Theme::new(
            Mode::Light,
            if profile.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let metadata = State::new(String::new());
        self.root
            .automation_id("comparison")
            .semantic_value(&metadata)
            .width(pct(100.))
            .height(pct(100.))
            .align_items(align_start())
            .pad_left(px(48.))
            .pad_top(px(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;

        let multiple = profile.multiple;
        let value = State::new(if multiple {
            SelectSelection::Multiple(vec![stored("a"), stored("b")])
        } else {
            SelectSelection::Single(Some(stored("b")))
        });
        let state = SelectState::controlled_with_serializers(value.clone(), title, wire)
            .with_comparison(|item, selected| item.item && item.key == selected.key);
        state.modal.set(false);
        let events = Rc::new(RefCell::new(Vec::<Value>::new()));
        let output = value.clone();
        let log = events.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |next, event| {
                    let reason = format!("{:?}", event.reason).to_ascii_lowercase();
                    log.borrow_mut()
                        .push(json!({"value": json_selection(next), "reason": reason}));
                    output.set(next.clone());
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let owner = self.select.context();
        self.trigger.configure(
            ctx,
            &theme,
            &owner,
            SelectTriggerProps {
                accessible_name: Some("Comparison"),
                ..Default::default()
            },
        )?;
        self.trigger.automation_id("trigger").width(px(240.));
        self.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")?;

        let rows = Rc::new(RefCell::new(None::<Rows>));
        let order = Rc::new(RefCell::new(vec!["a", "b", "c", "d"]));
        let mounted = rows.clone();
        let visible_order = order.clone();
        let item_theme = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: profile.aligned,
                viewport: Some(StateCell::new((520., 410.))),
                ..Default::default()
            },
            move |popup, _, owner| {
                let host = popup.body_mut().handle();
                let keys = visible_order.borrow().clone();
                let mut c = None;
                let mut d = None;
                for key in keys {
                    let theme = item_theme.clone();
                    let owner = owner.clone();
                    let (id, _) = host
                        .push_with::<SelectItem<Choice>, _>(move |item, ctx| {
                            let value = Choice { key, item: true };
                            let title = title(&value);
                            item.automation_id(key);
                            item.configure(ctx, &theme, &owner, SelectItemProps::new(value, &title))
                        })
                        .map_err(anyhow::Error::new)?;
                    match key {
                        "c" => c = Some(id),
                        "d" => d = Some(id),
                        _ => {}
                    }
                }
                mounted.replace(Some(Rows {
                    host,
                    c: c.expect("C remains mounted"),
                    d,
                }));
                Ok(())
            },
        )?;
        let publish = value.clone();
        ctx.register_command(
            self.id(),
            &Command::new("publish", "Publish", move |_| {
                publish.set(if multiple {
                    SelectSelection::Multiple(vec![stored("b"), stored("c")])
                } else {
                    SelectSelection::Single(Some(stored("c")))
                });
                Ok(())
            }),
        )?;
        let clear = value.clone();
        ctx.register_command(
            self.id(),
            &Command::new("clear", "Clear", move |_| {
                clear.set(SelectSelection::Single(None));
                Ok(())
            }),
        )?;
        let reorder = rows.clone();
        let reordered = order.clone();
        ctx.register_command(
            self.id(),
            &Command::new("reorder", "Reorder", move |_| {
                let rows = reorder.borrow();
                let rows = rows.as_ref().context("options not mounted")?;
                rows.host
                    .move_child(rows.c, 0)
                    .map_err(anyhow::Error::new)?;
                let mut order = reordered.borrow_mut();
                order.retain(|key| *key != "c");
                order.insert(0, "c");
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("remove-unselected", "Remove D", move |_| {
                let rows = rows.borrow();
                let rows = rows.as_ref().context("options not mounted")?;
                rows.host
                    .remove(rows.d.context("D is not mounted")?)
                    .map_err(anyhow::Error::new)?;
                order.borrow_mut().retain(|key| *key != "d");
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read", move |_| {
                let form = owner.form_snapshot(Some("comparison"))?;
                metadata.set(serde_json::to_string(&json!({
                "value": json_selection(&value.get_ref()),
                "events": &*events.borrow(),
                "submitted": form.entries.into_iter().map(|(_, entry)| entry).collect::<Vec<_>>(),
            }))?);
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn sample(ui: &UiAutomation) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let trigger = snapshot
        .unique_node_by_automation_id("trigger")
        .context("missing trigger")?;
    let meta = snapshot
        .unique_node_by_automation_id("comparison")
        .context("missing state")?;
    let Some(AutomationValue::Text(meta)) = &meta.value else {
        anyhow::bail!("missing selection metadata");
    };
    let mut reading: Value = serde_json::from_str(meta)?;
    let options = snapshot
        .nodes
        .iter()
        .filter(|node| node.role == SemanticRole::ListBoxOption);
    let order = options
        .clone()
        .filter_map(|node| node.automation_id.as_deref())
        .collect::<Vec<_>>();
    let selected = options
        .filter(|node| node.selected == Some(true))
        .filter_map(|node| node.automation_id.as_deref())
        .collect::<Vec<_>>();
    let focused = snapshot
        .nodes
        .iter()
        .find(|node| node.focused)
        .and_then(|node| {
            node.automation_id
                .as_deref()
                .or_else(|| (node.role == SemanticRole::ListBox).then_some("list"))
        });
    let Some(AutomationValue::Text(display)) = &trigger.value else {
        anyhow::bail!("missing semantic selection text");
    };
    reading["open"] = json!(trigger.expanded.context("missing expanded state")?);
    reading["display"] = json!(if display.is_empty() {
        "Choose"
    } else {
        display
    });
    reading["order"] = json!(order);
    reading["selected"] = json!(selected);
    reading["focused"] = json!(focused);
    Ok(reading)
}

async fn compare(ui: &UiAutomation, expected: &Value, stage: &str) -> anyhow::Result<()> {
    let actual = sample(ui).await?;
    let mut expected = expected[stage].clone();
    for event in expected["events"].as_array_mut().unwrap() {
        event["reason"] = json!(event["reason"].as_str().unwrap().replace('-', ""));
    }
    for key in [
        "value",
        "events",
        "submitted",
        "open",
        "display",
        "order",
        "selected",
        "focused",
    ] {
        assert_eq!(actual[key], expected[key], "{stage}: {key}");
    }
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let profile = Profile::read();
    let value: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-value-comparison-browser.json"
    ))?;
    let cases = value["reports"].as_array().unwrap();
    let expected = &cases
        .iter()
        .find(|case| {
            case["style"] == profile.style
                && case["multiple"] == profile.multiple
                && case["aligned"] == profile.aligned
        })
        .context("missing comparison profile")?["phases"];
    ui.find_by_id("trigger").await?.focus().await?;
    compare(&ui, expected, "initial").await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    compare(&ui, expected, "open").await?;
    if profile.multiple {
        ui.invoke_command("remove-unselected").await?;
        compare(&ui, expected, "remove-unselected").await?;
    }
    for phase in ["publish", "reorder"] {
        ui.invoke_command(phase).await?;
        compare(&ui, expected, phase).await?;
    }
    ui.press_key(Key::Named(NamedKey::End)).await?;
    if !profile.multiple {
        ui.press_key(Key::Named(NamedKey::ArrowUp)).await?;
    }
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    compare(&ui, expected, "choose-b").await?;
    if profile.multiple {
        ui.press_key(Key::Named(NamedKey::Home)).await?;
        ui.press_key(Key::Named(NamedKey::Enter)).await?;
        compare(&ui, expected, "choose-c").await?;
    } else {
        ui.invoke_command("clear").await?;
        compare(&ui, expected, "clear").await?;
        ui.find_by_id("trigger").await?.focus().await?;
        ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
        compare(&ui, expected, "open-empty").await?;
    }
    println!(
        "Select value comparison verified for {}-{}-{}",
        profile.style, profile.multiple, profile.aligned
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Select value comparison".into(),
        width: 520,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-value-comparison").step("Chromium comparison", run),
    );
    AppRunner::new(Demo { window }).run(())
}
