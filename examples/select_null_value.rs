//! Compares null option selection, focus, labels and form entries with the pinned browser.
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
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

type Choice = Option<&'static str>;
const OPTIONS: [(&str, Choice, &str); 3] = [
    ("a", Some("a"), "Alpha"),
    ("null", None, "None option"),
    ("b", Some("b"), "Bravo"),
];

struct Profile {
    style: String,
    mode: String,
    aligned: bool,
}

impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_NULL_MODE").unwrap_or_else(|_| "declared".into()),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }

    fn multiple(&self) -> bool {
        self.mode.starts_with("multiple")
    }

    fn null_label(&self) -> Option<&'static str> {
        (!self.mode.ends_with("mounted")).then_some("No preference")
    }
}

fn selection(value: &SelectSelection<Choice>) -> Value {
    match value {
        SelectSelection::Single(value) => json!(value.flatten()),
        SelectSelection::Multiple(values) => json!(values),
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
        let aligned = profile.aligned;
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
            .automation_id("metadata")
            .semantic_value(&metadata)
            .width(pct(100.))
            .height(pct(100.))
            .align_items(align_start())
            .pad_left(px(48.))
            .pad_top(px(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;

        let multiple = profile.multiple();
        let empty_wire = profile.mode == "empty-wire";
        let value = State::new(if multiple {
            SelectSelection::Multiple(vec![])
        } else {
            SelectSelection::Single(None)
        });
        let state = SelectState::controlled_with_serializers(
            value.clone(),
            |value: &Choice| {
                format!(
                    "Display {}",
                    value.expect("label received null").to_uppercase()
                )
            },
            move |value: &Choice| match value.expect("serialization received null") {
                "b" if empty_wire => String::new(),
                value => format!("wire:{value}"),
            },
        )
        .with_null_item(None, profile.null_label())
        .with_comparison(|item, selected| {
            item.expect("comparison received null") == selected.expect("comparison received null")
        });
        state.modal.set(false);
        state.required.set(true);
        let events = Rc::new(RefCell::new(Vec::<Value>::new()));
        let log = events.clone();
        let published = value.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |next, event| {
                    let reason = format!("{:?}", event.reason).to_ascii_lowercase();
                    log.borrow_mut()
                        .push(json!({"value": selection(next), "reason": reason}));
                    published.set_if_changed(next.clone());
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

        let null_first = Rc::new(Cell::new(false));
        let null_removed = Rc::new(Cell::new(false));
        let mounted = Rc::new(RefCell::new(None::<(DynChildrenHandle, DynChildId)>));
        let rows = mounted.clone();
        let reordered = null_first.clone();
        let removed = null_removed.clone();
        let item_theme = theme.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: aligned,
                viewport: Some(StateCell::new((520., 410.))),
                ..Default::default()
            },
            move |popup, _, owner| {
                let host = popup.body_mut().handle();
                let order = if reordered.get() {
                    [1, 0, 2]
                } else {
                    [0, 1, 2]
                };
                rows.replace(None);
                for index in order {
                    let (id, value, label) = OPTIONS[index];
                    if value.is_none() && removed.get() {
                        continue;
                    }
                    let theme = item_theme.clone();
                    let owner = owner.clone();
                    let (child, _) = host
                        .push_with::<SelectItem<Choice>, _>(move |item, ctx| {
                            item.automation_id(id);
                            item.configure(ctx, &theme, &owner, SelectItemProps::new(value, label))
                        })
                        .map_err(anyhow::Error::new)?;
                    if value.is_none() {
                        rows.replace(Some((host.clone(), child)));
                    }
                }
                Ok(())
            },
        )?;

        let rows = mounted.clone();
        ctx.register_command(
            self.id(),
            &Command::new("null-first", "Move null first", move |_| {
                let mounted = rows.borrow();
                let (host, id) = mounted.as_ref().context("null option not mounted")?;
                host.move_child(*id, 0).map_err(anyhow::Error::new)?;
                null_first.set(true);
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("remove-null", "Remove null", move |_| {
                let (host, id) = mounted.take().context("null option not mounted")?;
                host.remove(id).map_err(anyhow::Error::new)?;
                null_removed.set(true);
                Ok(())
            }),
        )?;
        let controlled = value.clone();
        ctx.register_command(
            self.id(),
            &Command::new("publish-null", "Publish null", move |_| {
                controlled.set(if multiple {
                    SelectSelection::Multiple(vec![Some("a"), None])
                } else {
                    SelectSelection::Single(None)
                });
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("read", "Read form state", move |_| {
                let form = owner.form_snapshot(Some("choice"))?;
                metadata.set(json!({
                "value": selection(&value.get_ref()),
                "events": &*events.borrow(),
                "submitted": form.entries.into_iter().map(|(_, value)| value).collect::<Vec<_>>(),
                "valueMissing": form.value_missing,
            }).to_string());
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn compare(
    ui: &UiAutomation,
    profile: &Profile,
    expected: &Value,
    phase: &str,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.invoke_command("read").await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let trigger = snapshot
        .unique_node_by_automation_id("trigger")
        .context("missing trigger")?;
    let meta = snapshot
        .unique_node_by_automation_id("metadata")
        .context("missing state")?;
    let Some(AutomationValue::Text(meta)) = &meta.value else {
        anyhow::bail!("missing form state")
    };
    let mut actual: Value = serde_json::from_str(meta)?;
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
    let Some(AutomationValue::Text(display)) = &trigger.value else {
        anyhow::bail!("missing semantic selection text")
    };
    // A stock placeholder is paint-only in the native accessibility value.
    actual["display"] = json!(if profile.null_label().is_none()
        && expected["placeholder"] == true
        && display.is_empty()
    {
        "Choose"
    } else {
        display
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
    use NamedKey::{ArrowDown, End, Enter, Home};
    let profile = Profile::read();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-null-value-browser.json"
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
    let single: &[(&str, &[NamedKey])] = &[
        ("choose-a", &[Home, Enter]),
        ("reopen-a", &[ArrowDown]),
        ("choose-null", &[ArrowDown, Enter]),
        ("reopen-null", &[ArrowDown]),
        ("null-first", &[]),
        ("choose-b", &[End, Enter]),
        ("reopen-b", &[ArrowDown]),
        ("publish-null", &[]),
        ("remove-null", &[]),
    ];
    let multiple: &[(&str, &[NamedKey])] = &[
        ("choose-null", &[ArrowDown, Enter]),
        ("choose-a", &[Home, Enter]),
        ("publish-null", &[]),
        ("null-first", &[]),
        ("toggle-null", &[End, Home, Enter]),
        ("restore-null", &[Home, Enter]),
        ("remove-null", &[]),
    ];
    ui.find_by_id("trigger").await?.focus().await?;
    compare(&ui, &profile, &expected["initial"], "initial").await?;
    ui.press_key(Key::Named(ArrowDown)).await?;
    compare(&ui, &profile, &expected["open"], "open").await?;
    for &(phase, keys) in if profile.multiple() { multiple } else { single } {
        if keys.is_empty() {
            ui.invoke_command(phase).await?;
        }
        for key in keys {
            ui.press_key(Key::Named(*key)).await?;
        }
        compare(&ui, &profile, &expected[phase], phase).await?;
    }
    println!(
        "Null Select verified for {}/{}/{}",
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
        title: "Select null value".into(),
        width: 520,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-null-value").step("Chromium comparison", run),
    );
    AppRunner::new(Demo { window }).run(())
}
