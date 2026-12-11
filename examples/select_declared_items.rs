//! Compares labels declared independently of mounted rows with the pinned browser.
use anyhow::Context;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemLabel, SelectItemProps,
        SelectSelection, SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, fmt, rc::Rc, time::Duration};

#[derive(Clone, Copy, PartialEq, Eq)]
struct Choice(Option<&'static str>);
impl fmt::Display for Choice {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output.write_str(self.0.unwrap_or_default())
    }
}

const A: Choice = Choice(Some("a"));
const B: Choice = Choice(Some("b"));
const NULL: Choice = Choice(None);

struct Profile {
    style: String,
    mode: String,
    aligned: bool,
}
impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_ITEMS_MODE").unwrap_or_else(|_| "flat".into()),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }

    fn multiple(&self) -> bool {
        self.mode == "multiple"
    }

    fn nullable(&self) -> bool {
        self.mode == "nullable"
    }
}

fn selection(value: &SelectSelection<Choice>) -> Value {
    match value {
        SelectSelection::Single(value) => json!(value.and_then(|value| value.0)),
        SelectSelection::Multiple(values) => {
            json!(values.iter().map(|value| value.0).collect::<Vec<_>>())
        }
    }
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
            .automation_id("readout")
            .semantic_value(&metadata)
            .width(pct(100.))
            .height(pct(100.))
            .align_items(align_start())
            .pad_left(px(48.))
            .pad_top(px(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;

        let nullable = profile.nullable();
        let mut initial_labels = vec![
            SelectItemLabel::new(A, "Catalog alpha"),
            SelectItemLabel::new(A, "Duplicate alpha"),
            SelectItemLabel::new(B, "Catalog bravo"),
        ];
        if nullable {
            initial_labels.insert(0, SelectItemLabel::new(NULL, "No preference"));
        }
        let mut renamed = initial_labels.clone();
        renamed[0].label = Some(if nullable { "Automatic" } else { "" }.into());
        renamed.last_mut().unwrap().label = Some("Renamed bravo".into());
        let removed = vec![SelectItemLabel::new(B, "Catalog bravo")];
        let items = State::new(initial_labels.clone());
        let value = State::new(match profile.mode.as_str() {
            "multiple" => SelectSelection::Multiple(vec![B, A]),
            "nullable" => SelectSelection::Single(None),
            "comparison" => SelectSelection::Single(Some(Choice(Some("A")))),
            _ => SelectSelection::Single(Some(A)),
        });
        let mut state = match profile.mode.as_str() {
            "formatter" => SelectState::controlled_with(value.clone(), |choice: &Choice| {
                format!("Formatted {}", choice.to_string().to_uppercase())
            }),
            "comparison" => {
                SelectState::controlled(value.clone()).with_comparison(|item, selected| {
                    item.0
                        .zip(selected.0)
                        .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
                })
            }
            "nullable" => SelectState::controlled(value.clone()).with_null_item(NULL, None),
            _ => SelectState::controlled(value.clone()),
        };
        if profile.mode != "bare" {
            state = state.with_items(items.clone());
        }
        state.modal.set(false);
        state.required.set(true);
        let events = Rc::new(RefCell::new(Vec::<Value>::new()));
        let log = events.clone();
        let output = value.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |next, event| {
                    let reason = format!("{:?}", event.reason).to_ascii_lowercase();
                    log.borrow_mut()
                        .push(json!({"value": selection(next), "reason": reason}));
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
                accessible_name: Some("Choice"),
                ..Default::default()
            },
        )?;
        self.trigger.automation_id("trigger").width(px(240.));
        self.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")?;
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
                for (id, value, label) in [
                    ("a", A, "Mounted alpha"),
                    ("null", NULL, "Mounted none"),
                    ("b", B, "Mounted bravo"),
                ] {
                    if value == NULL && !nullable {
                        continue;
                    }
                    let owner = owner.clone();
                    let theme = item_theme.clone();
                    popup
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem<Choice>, _>(move |item, ctx| {
                            item.automation_id(id);
                            item.configure(ctx, &theme, &owner, SelectItemProps::new(value, label))
                        })
                        .map_err(anyhow::Error::new)?;
                }
                Ok(())
            },
        )?;

        for (command, labels) in [
            ("rename-closed", renamed),
            ("remove-label", removed),
            ("restore-labels", initial_labels),
        ] {
            let items = items.clone();
            ctx.register_command(
                self.id(),
                &Command::new(command, command, move |_| {
                    items.set(labels.clone());
                    Ok(())
                }),
            )?;
        }
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read form state", move |_| {
                let form = owner.form_snapshot(Some("choice"))?;
                metadata.set(json!({
                "value": selection(&value.get_ref()),
                "events": &*events.borrow(),
                "submitted": form.entries.into_iter().map(|(_, entry)| entry).collect::<Vec<_>>(),
                "valueMissing": form.value_missing,
            }).to_string());
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn compare(ui: &UiAutomation, expected: &Value, phase: &str) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let trigger = snapshot
        .unique_node_by_automation_id("trigger")
        .context("missing trigger")?;
    let info = snapshot
        .unique_node_by_automation_id("readout")
        .context("missing state")?;
    let Some(AutomationValue::Text(info)) = &info.value else {
        anyhow::bail!("missing state value")
    };
    let mut actual: Value = serde_json::from_str(info)?;
    let open = trigger.expanded.context("missing expanded state")?;
    actual["open"] = json!(open);
    actual["focused"] = json!(
        snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| {
                node.automation_id
                    .as_deref()
                    .or_else(|| (node.role == SemanticRole::ListBox).then_some("list"))
            })
    );
    let options = snapshot
        .nodes
        .iter()
        .filter(|node| open && node.role == SemanticRole::ListBoxOption);
    actual["order"] = json!(
        options
            .clone()
            .filter_map(|node| node.automation_id.as_deref())
            .collect::<Vec<_>>()
    );
    actual["selected"] = json!(
        options
            .filter(|node| node.selected == Some(true))
            .filter_map(|node| node.automation_id.as_deref())
            .collect::<Vec<_>>()
    );
    let Some(AutomationValue::Text(value)) = &trigger.value else {
        anyhow::bail!("missing semantic selection text")
    };
    // The native accessibility value is empty when the stock placeholder is painted.
    actual["display"] = json!(if expected["display"] == "Choose" && value.is_empty() {
        "Choose"
    } else {
        value
    });
    let mut expected = expected.clone();
    for event in expected["events"].as_array_mut().unwrap() {
        event["reason"] = event["reason"].as_str().unwrap().replace('-', "").into();
    }
    for key in [
        "value",
        "events",
        "submitted",
        "valueMissing",
        "open",
        "display",
        "order",
        "selected",
        "focused",
    ] {
        assert_eq!(actual[key], expected[key], "{phase}: {key}");
    }
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    use NamedKey::{ArrowDown, End, Enter, Escape};
    let profile = Profile::read();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-declared-items-browser.json"
    ))?;
    let expected = &browser["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| {
            case["style"] == profile.style
                && case["mode"] == profile.mode
                && case["aligned"] == profile.aligned
        })
        .context("missing browser scenario")?["phases"];
    compare(&ui, &expected["initial"], "initial").await?;
    ui.invoke_command("rename-closed").await?;
    compare(&ui, &expected["rename-closed"], "rename-closed").await?;
    ui.find_by_id("trigger").await?.focus().await?;
    ui.press_key(Key::Named(ArrowDown)).await?;
    compare(&ui, &expected["open"], "open").await?;
    ui.invoke_command("remove-label").await?;
    compare(&ui, &expected["remove-label"], "remove-label").await?;
    ui.press_key(Key::Named(End)).await?;
    ui.press_key(Key::Named(Enter)).await?;
    compare(&ui, &expected["choose-b"], "choose-b").await?;
    if profile.multiple() {
        ui.press_key(Key::Named(Escape)).await?;
        compare(&ui, &expected["close"], "close").await?;
    }
    ui.invoke_command("restore-labels").await?;
    compare(&ui, &expected["restore-labels"], "restore-labels").await?;
    println!(
        "Declared Select items verified for {}/{}/{}",
        profile.style, profile.mode, profile.aligned
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Select declared items".into(),
        width: 520,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-declared-items").step("Chromium comparison", run),
    );
    AppRunner::new(Demo { window }).run(())
}
