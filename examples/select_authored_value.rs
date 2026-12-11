//! Compare authored Value contents, typed updates and popup placement with Chromium.
use anyhow::Context;
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, DynSlot, Rect, Text},
        ids::ElementId,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        lib::taffy::LengthPercentage,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        text::TextWrap,
        var::{State, StateCell},
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemLabel, SelectItemProps,
        SelectSelection, SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
        SelectValueRootProps, SelectValueState, SelectValueWithRoot,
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

type Choice = &'static str;
const OPTIONS: [(Choice, &str); 2] = [("a", "Alpha"), ("b", "Bravo")];

struct Profile {
    style: String,
    mode: String,
    aligned: bool,
}
impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_VALUE_MODE").unwrap_or_else(|_| "rich".into()),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }

    fn multiple(&self) -> bool {
        self.mode == "multiple"
    }

    fn rich(&self) -> bool {
        self.mode == "rich" || self.multiple()
    }
}

fn caption(state: &SelectValueState<Choice>) -> String {
    match &state.value {
        SelectSelection::Single(Some(value)) => format!("Desk {}", value.to_uppercase()),
        SelectSelection::Single(None) => "Pick a desk".into(),
        SelectSelection::Multiple(values) => format!("Desk count {}", values.len()),
    }
}

fn selection(value: &SelectSelection<Choice>) -> Value {
    match value {
        SelectSelection::Single(value) => json!(value),
        SelectSelection::Multiple(values) => json!(values),
    }
}

#[component(hierarchy:root {glyph label})]
struct RichValue {
    #[child]
    root: Rect,
    #[child]
    glyph: Rect,
    #[child]
    label: Text,
}

#[component(hierarchy:root {select trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: Select<Choice>,
    #[child]
    trigger: SelectTrigger<Choice, DynSlot>,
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

        let multiple = profile.multiple();
        let empty = if multiple {
            SelectSelection::Multiple(vec![])
        } else {
            SelectSelection::Single(None)
        };
        let value = State::new(empty.clone());
        let optional = profile.mode == "optional";
        let state = SelectState::controlled(value.clone())
            .with_items(State::new(
                OPTIONS
                    .map(|(value, label)| SelectItemLabel::new(value, label))
                    .to_vec(),
            ))
            .with_submission(move |value| {
                if optional && *value == "b" {
                    String::new()
                } else {
                    value.to_string()
                }
            });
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
        let mounted = Rc::new(Cell::new(None::<[ElementId; 3]>));
        let value_host = self.trigger.content_mut().handle();
        let value_owner = owner.clone();
        if profile.rich() {
            let geometry = mounted.clone();
            let foreground = theme.tokens.get_val().foreground;
            value_host
                .set_with::<SelectValueWithRoot<RichValue>, _>(move |value, ctx| {
                    value.configure_rendered(
                        ctx,
                        &value_owner,
                        SelectValueRootProps::default(),
                        |part, value| {
                            let inset = value.bind(|state| {
                                LengthPercentage::length(if state.placeholder { 7. } else { 11. })
                            });
                            let text = value.bind_value(caption);
                            part.root.pad_left(&inset).gap(px(6.));
                            part.glyph
                                .automation_id("value-glyph")
                                .width(px(12.))
                                .height(px(12.))
                                .flex_shrink(0.)
                                .color(foreground);
                            part.label.text(&text).wrap(TextWrap::None);
                            value.set_semantic_value(text);
                            geometry.set(Some([part.root.id(), part.glyph.id(), part.label.id()]));
                        },
                    )
                })
                .map_err(anyhow::Error::new)?;
        } else {
            let mode = profile.mode.clone();
            value_host
                .set_with::<SelectValue, _>(move |value, ctx| match mode.as_str() {
                    "static" => value.configure_with(ctx, &value_owner, |_| "Trading desk".into()),
                    "text" => value.configure_with(ctx, &value_owner, caption),
                    _ => value.configure_optional(ctx, &value_owner, None),
                })
                .map_err(anyhow::Error::new)?;
        }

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
                popup.popup_mut().automation_id("popup");
                for (value, label) in OPTIONS {
                    let owner = owner.clone();
                    let theme = item_theme.clone();
                    popup
                        .body_mut()
                        .handle()
                        .push_with::<SelectItem<Choice>, _>(move |item, ctx| {
                            item.automation_id(value);
                            item.configure(ctx, &theme, &owner, SelectItemProps::new(value, label))
                        })
                        .map_err(anyhow::Error::new)?;
                }
                Ok(())
            },
        )?;

        let a = if multiple {
            SelectSelection::Multiple(vec!["b", "a"])
        } else {
            SelectSelection::Single(Some("a"))
        };
        let b = if multiple {
            SelectSelection::Multiple(vec!["b"])
        } else {
            SelectSelection::Single(Some("b"))
        };
        for (command, next) in [("publish-a", a), ("publish-b", b), ("clear", empty)] {
            let value = value.clone();
            ctx.register_command(
                self.id(),
                &Command::new(command, command, move |_| {
                    value.set_if_changed(next.clone());
                    Ok(())
                }),
            )?;
        }
        ctx.register_command(self.id(), &Command::new("read", "Read form state and geometry", move |event| {
            let form = owner.form_snapshot(Some("choice"))?;
            let authored = if let Some([root, glyph, label]) = mounted.get() {
                let (root_x, _) = event.global_pos(root).context("missing authored root")?;
                let (glyph_x, _) = event.global_pos(glyph).context("missing glyph")?;
                let (label_x, _) = event.global_pos(label).context("missing authored label")?;
                let (glyph_width, _) = event.size(glyph)?;
                Some(json!({"inset": glyph_x-root_x, "gap": label_x-glyph_x-glyph_width, "glyphWidth": glyph_width}))
            } else {
                None
            };
            metadata.set(json!({
                "value": selection(&value.get_ref()),
                "events": &*events.borrow(),
                "submitted": form.entries.into_iter().map(|(_, entry)| entry).collect::<Vec<_>>(),
                "valueMissing": form.value_missing,
                "authored": authored,
            }).to_string());
            Ok(())
        }))?;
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
    let meta = snapshot
        .unique_node_by_automation_id("readout")
        .context("missing form state")?;
    let Some(AutomationValue::Text(meta)) = &meta.value else {
        anyhow::bail!("missing state value")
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
    actual["selected"] = json!(
        snapshot
            .nodes
            .iter()
            .filter(|node| open
                && node.role == SemanticRole::ListBoxOption
                && node.selected == Some(true))
            .filter_map(|node| node.automation_id.as_deref())
            .collect::<Vec<_>>()
    );
    actual["overlapping"] = json!(if open {
        let popup = snapshot
            .unique_node_by_automation_id("popup")
            .context("missing open popup")?;
        Some(popup.bounds.y < trigger.bounds.y + trigger.bounds.height)
    } else {
        None
    });
    let Some(AutomationValue::Text(value)) = &trigger.value else {
        anyhow::bail!("missing accessible value")
    };
    actual["display"] = json!(value);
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
        "selected",
        "focused",
        "overlapping",
    ] {
        assert_eq!(actual[key], expected[key], "{phase}: {key}");
    }
    assert_eq!(
        actual["authored"].is_null(),
        expected["authored"].is_null(),
        "{phase}: authored contents"
    );
    if !expected["authored"].is_null() {
        for key in ["inset", "gap", "glyphWidth"] {
            let expected = expected["authored"][key].as_f64().unwrap();
            let actual = actual["authored"][key].as_f64().unwrap();
            assert!(
                (expected - actual).abs() < 0.1,
                "{phase}: {key} expected {expected}, got {actual}"
            );
        }
    }
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    use NamedKey::{ArrowDown, End, Enter, Escape};
    let profile = Profile::read();
    let browser: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-authored-value-browser.json"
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
    ui.find_by_id("trigger").await?.focus().await?;
    compare(&ui, &expected["initial"], "initial").await?;
    let phases: &[(&str, &[NamedKey])] = &[
        ("publish-a", &[]),
        ("open", &[ArrowDown]),
        ("publish-b", &[]),
        ("choose-b", &[End, Enter]),
        ("close", &[Escape]),
        ("clear", &[]),
        ("reopen", &[ArrowDown]),
        ("dismiss", &[Escape]),
    ];
    for &(phase, keys) in phases {
        if phase == "close" && !profile.multiple() {
            continue;
        }
        if keys.is_empty() {
            ui.invoke_command(phase).await?;
        }
        for &key in keys {
            ui.press_key(Key::Named(key)).await?;
        }
        compare(&ui, &expected[phase], phase).await?;
    }
    let snapshot = ui.semantics_snapshot().await?;
    let id = if profile.rich() {
        "value-glyph"
    } else {
        "trigger"
    };
    let bounds = snapshot
        .unique_node_by_automation_id(id)
        .context("missing pointer target")?
        .bounds;
    ui.click(
        (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.),
        MouseButton::Left,
    )
    .await?;
    compare(&ui, &expected["pointer-open"], "pointer-open").await?;
    ui.press_key(Key::Named(Escape)).await?;
    compare(&ui, &expected["pointer-dismiss"], "pointer-dismiss").await?;
    println!(
        "Authored Select Value verified for {}/{}/{}",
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
        title: "Authored Select Value".into(),
        width: 520,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-authored-value").step("Chromium comparison", run),
    );
    AppRunner::new(Demo { window }).run(())
}
