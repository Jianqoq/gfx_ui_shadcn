//! Compares rich Select option layout and input with the pinned official Chromium scene.
#[path = "support/select_enter_modifiers.rs"]
mod enter_modifiers;

use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect, Svg, Text},
        input::{Key, KeyInput, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationNode, AutomationSnapshot, AutomationValue, SemanticRole},
        var::StateCell,
    },
    select::{
        Select, SelectContentProps, SelectEvents, SelectItem, SelectItemContent, SelectItemProps,
        SelectItemRender, SelectState, SelectTrigger, SelectTriggerProps, SelectValue,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::{rc::Rc, time::Duration};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path fill="currentColor" d="M1 1H15V15H1Z"/></svg>"#;

struct Profile {
    style: String,
    mode: String,
    native: bool,
    aligned: bool,
}

impl Profile {
    fn read() -> Self {
        Self {
            style: std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
            mode: std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
            native: std::env::var("SHADCN_SELECT_NATIVE").as_deref() == Ok("1"),
            aligned: std::env::var("SHADCN_SELECT_ALIGNED").as_deref() == Ok("1"),
        }
    }

    fn name(&self) -> String {
        format!(
            "{}-{}-{}-{}",
            self.style, self.mode, self.native, self.aligned
        )
    }
}

#[derive(Clone, Default)]
struct Sources {
    disabled: StateCell<bool>,
    stopped: StateCell<bool>,
    veto: StateCell<bool>,
    counts: StateCell<u32>,
}

#[component(hierarchy:root {text})]
struct Label {
    #[child]
    root: Rect,
    #[child]
    text: Text,
}

#[component(hierarchy:root {icon})]
struct Trailing {
    #[child]
    root: Rect,
    #[child]
    icon: Svg,
}

fn compose(
    item: &mut SelectItemContent,
    sources: Sources,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    item.content_mut().automation_id("body");
    let host = item.content().handle();
    host.push_with::<Svg, _>(|icon, _| {
        icon.automation_id("icon");
        icon.data(ICON)?;
        Ok(())
    })
    .map_err(anyhow::Error::new)?;
    host.push_with::<Label, _>(move |label, ctx| {
        label.root.automation_id("green-label");
        label.text.text("Green Apple".to_owned());
        label.root.on_clicked(ctx, MouseButton::Left, move |event| {
            sources.counts.set(sources.counts.get_val() + 1);
            if sources.stopped.get_val() {
                event.stop_propagation();
            }
            Ok(())
        });
        Ok(())
    })
    .map_err(anyhow::Error::new)?;
    host.push_with::<Trailing, _>(|trailing, _| {
        trailing
            .root
            .automation_id("trailing")
            .height(px(20.))
            .align_items(align_center());
        trailing
            .icon
            .automation_id("compact")
            .width(px(8.))
            .height(px(8.));
        trailing.icon.data(ICON)?;
        Ok(())
    })
    .map_err(anyhow::Error::new)?;
    Ok(())
}

#[component(hierarchy:root {select trigger})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let profile = Profile::read();
        let theme = Theme::new(
            if profile.mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile.style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let sources = Sources::default();
        self.root
            .automation_id("scene")
            .semantic_value(&sources.counts)
            .width(pct(100.))
            .height(pct(100.))
            .pad_left(px(48.))
            .pad_top(px(132.))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        let state = SelectState::single_with(Some("b".to_owned()), |value| {
            if value == "g" {
                "Green Apple"
            } else {
                "Banana"
            }
            .into()
        });
        state.modal.set(false);
        let counts = sources.counts.clone();
        self.select.configure(
            ctx,
            &state,
            SelectEvents {
                on_value_change: Some(Rc::new(move |_, _| {
                    counts.set(counts.get_val() + 10);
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
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
        )?;
        self.trigger.automation_id("trigger").width(px(180.));
        self.trigger.content_mut().automation_id("value");
        self.trigger.content_mut().configure(ctx, &owner, "")?;
        let render = if profile.native {
            SelectItemRender::Button
        } else {
            SelectItemRender::Default
        };
        let item_theme = theme.clone();
        let item_sources = sources.clone();
        self.select.set_content::<DynChildren, _>(
            ctx,
            &theme,
            SelectContentProps {
                align_item_with_trigger: profile.aligned,
                viewport: Some(StateCell::new((480., 410.))),
                ..Default::default()
            },
            move |popup, _, owner| {
                let host = popup.body_mut().handle();
                let plain_theme = item_theme.clone();
                let plain_owner = owner.clone();
                host.push_with::<SelectItem, _>(move |item, ctx| {
                    item.automation_id("banana");
                    item.configure(
                        ctx,
                        &plain_theme,
                        &plain_owner,
                        SelectItemProps::new("b".into(), "Banana"),
                    )
                })
                .map_err(anyhow::Error::new)?;
                let item_sources = item_sources.clone();
                let item_theme = item_theme.clone();
                let owner = owner.clone();
                host.push_with::<SelectItemContent, _>(move |item, ctx| {
                    item.automation_id("green");
                    let sources = item_sources.clone();
                    item.on_activated(ctx, move |event| {
                        if sources.veto.get_val() {
                            sources.counts.set(sources.counts.get_val() + 100);
                            event.prevent_component_action();
                        }
                        Ok(())
                    });
                    item.configure(
                        ctx,
                        &item_theme,
                        &owner,
                        SelectItemProps {
                            value: "g".into(),
                            label: "Green Apple",
                            disabled: Some(&item_sources.disabled),
                        },
                        render,
                    )?;
                    compose(item, item_sources)
                })
                .map_err(anyhow::Error::new)?;
                Ok(())
            },
        )?;
        for (id, cell) in [
            ("stop", sources.stopped),
            ("disable", sources.disabled),
            ("veto", sources.veto),
        ] {
            ctx.register_command(
                self.id(),
                &Command::new(id, id, move |_| {
                    cell.set(!cell.get_val());
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

async fn snapshot(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(ui.semantics_snapshot().await?)
}

fn node<'a>(snapshot: &'a AutomationSnapshot, id: &'a str) -> &'a AutomationNode {
    snapshot.unique_node_by_automation_id(id).unwrap()
}

fn compare_state(snapshot: &AutomationSnapshot, expected: &Value) {
    let trigger = node(snapshot, "trigger");
    assert_eq!(trigger.expanded, expected["open"].as_bool());
    assert_eq!(
        trigger.value,
        Some(AutomationValue::Text(
            expected["value"].as_str().unwrap().to_owned()
        ))
    );
    let counts = expected["counts"].as_array().unwrap();
    let count = counts[0].as_f64().unwrap() * 10.
        + counts[1].as_f64().unwrap()
        + expected["vetoes"].as_f64().unwrap_or_default() * 100.;
    assert_eq!(
        node(snapshot, "scene").value,
        Some(AutomationValue::Number(count))
    );
}

fn compare_option(snapshot: &AutomationSnapshot, expected: &Value) {
    let item = node(snapshot, "green");
    let has_flag = |flag| {
        expected["flags"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == flag)
    };
    assert_eq!(item.role, SemanticRole::ListBoxOption);
    assert_eq!(item.name.as_deref(), Some("Green Apple"));
    assert_eq!(item.disabled, has_flag("disabled"));
    assert_eq!(item.selected, Some(has_flag("selected")));
    assert_eq!(item.focused, expected["focused"].as_bool().unwrap());
}

fn compare_layout(snapshot: &AutomationSnapshot, expected: &Value) {
    let root = node(snapshot, "green").bounds;
    for id in ["root", "body", "icon", "green-label", "trailing", "compact"] {
        let rect = if id == "root" {
            root
        } else {
            node(snapshot, id).bounds
        };
        let actual = [rect.x - root.x, rect.y - root.y, rect.width, rect.height];
        for (axis, (actual, expected)) in actual
            .into_iter()
            .zip(expected[id].as_array().unwrap())
            .enumerate()
        {
            let expected = expected.as_f64().unwrap();
            assert!(
                (f64::from(actual) - expected).abs() < 0.21,
                "{id}[{axis}] native={actual} browser={expected}"
            );
        }
    }
}

async fn reopen(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.find_by_id("trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    snapshot(ui).await
}

async fn click_label(ui: &UiAutomation) -> anyhow::Result<()> {
    let layout = snapshot(ui).await?;
    let label = node(&layout, "green-label").bounds;
    ui.click(
        (label.x + label.width / 2., label.y + label.height / 2.),
        MouseButton::Left,
    )
    .await?;
    Ok(())
}

async fn drag_over_other_row(
    ui: &UiAutomation,
    from: &str,
    destination: &str,
) -> anyhow::Result<(f32, f32)> {
    let layout = snapshot(ui).await?;
    let center = |id| {
        let bounds = node(&layout, id).bounds;
        (bounds.x + bounds.width / 2., bounds.y + bounds.height / 2.)
    };
    let from = center(from);
    let to = center(destination);
    ui.mouse_down_at(from, MouseButton::Left).await?;
    for step in 1..=8 {
        let fraction = step as f32 / 8.;
        ui.move_mouse((
            from.0 + (to.0 - from.0) * fraction,
            from.1 + (to.1 - from.1) * fraction,
        ))
        .await?;
    }
    Ok(to)
}

async fn verify_enter_modifiers(ui: &UiAutomation, native: bool) -> anyhow::Result<()> {
    let enter = KeyInput::pressed(Key::Named(NamedKey::Enter));
    for (modifiers, browser_native_chooses) in enter_modifiers::CASES {
        reopen(ui).await?;
        ui.press_key(Key::Named(NamedKey::Home)).await?;
        ui.press_key(Key::Named(NamedKey::Enter)).await?;
        reopen(ui).await?;
        ui.press_key(Key::Named(NamedKey::End)).await?;
        let initial = snapshot(ui).await?;
        assert!(node(&initial, "green").focused);
        let Some(AutomationValue::Number(calls)) = node(&initial, "scene").value else {
            anyhow::bail!("Select fixture did not publish its activation count");
        };

        ui.set_modifiers(modifiers).await?;
        ui.key(enter.clone()).await?;
        let down = snapshot(ui).await?;
        ui.key(enter.released_version()).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        let up = snapshot(ui).await?;

        let chooses = !native || browser_native_chooses;
        let expected_value =
            AutomationValue::Text(if chooses { "Green Apple" } else { "Banana" }.into());
        let expected_calls = AutomationValue::Number(if chooses { calls + 10. } else { calls });
        for frame in [&down, &up] {
            let trigger = node(frame, "trigger");
            anyhow::ensure!(
                trigger.expanded == Some(!chooses)
                    && trigger.value.as_ref() == Some(&expected_value)
                    && node(frame, "scene").value.as_ref() == Some(&expected_calls),
                "Enter with {modifiers:?} on native option={native}: expected selection={chooses}, value={:?}, expanded={:?}",
                trigger.value,
                trigger.expanded,
            );
            if !chooses {
                assert!(node(frame, "green").focused);
            }
        }
        if !chooses {
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
        }
    }
    Ok(())
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let profile = Profile::read();
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/select-item-content-browser.json"
    ))?;
    let reference = fixture["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|value| {
            value["style"] == profile.style
                && value["mode"] == profile.mode
                && value["native"] == profile.native
                && value["aligned"] == profile.aligned
        })
        .unwrap();
    let initial = reopen(&ui).await?;
    compare_option(&initial, &reference["initial"]);
    compare_layout(&initial, &reference["layout"]);
    let label = node(&initial, "green-label").id;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    let focused = snapshot(&ui).await?;
    compare_option(&focused, &reference["focused"]);
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-select-item-{}.png",
        profile.name()
    ))?;

    let space = KeyInput::pressed(Key::Named(NamedKey::Space));
    ui.key(space.clone()).await?;
    compare_state(&snapshot(&ui).await?, &reference["down"]);
    ui.key(space.released_version()).await?;
    compare_state(&snapshot(&ui).await?, &reference["down"]);

    let selected = reopen(&ui).await?;
    compare_option(&selected, &reference["selected"]);
    assert_eq!(node(&selected, "green-label").id, label);
    if profile.aligned {
        let body = node(&selected, "body").bounds;
        let value = node(&selected, "value").bounds;
        let alignment = [
            body.x - value.x,
            body.y + body.height / 2. - value.y - value.height / 2.,
        ];
        for (actual, expected) in alignment
            .into_iter()
            .zip(reference["alignment"].as_array().unwrap())
        {
            let expected = expected.as_f64().unwrap();
            assert!(
                (f64::from(actual) - expected).abs() < 0.25,
                "rich ItemText alignment native={actual} browser={expected}"
            );
        }
    }

    ui.press_key(Key::Named(NamedKey::Home)).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    reopen(&ui).await?;
    ui.invoke_command("stop").await?;
    click_label(&ui).await?;
    compare_state(&snapshot(&ui).await?, &reference["stopped"]);
    ui.invoke_command("stop").await?;
    click_label(&ui).await?;
    compare_state(&snapshot(&ui).await?, &reference["picked"]);

    reopen(&ui).await?;
    ui.invoke_command("disable").await?;
    ui.press_key(Key::Named(NamedKey::End)).await?;
    compare_option(&snapshot(&ui).await?, &reference["disabled"]);
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    let mut expected = reference["picked"].clone();
    expected["open"] = Value::Bool(true);
    compare_state(&snapshot(&ui).await?, &expected);

    ui.invoke_command("disable").await?;
    drag_over_other_row(&ui, "green-label", "banana").await?;
    compare_state(&snapshot(&ui).await?, &reference["dragHeld"]);
    ui.reset_input().await?;
    compare_state(&snapshot(&ui).await?, &reference["dragHeld"]);
    let destination = drag_over_other_row(&ui, "green-label", "banana").await?;
    compare_state(&snapshot(&ui).await?, &reference["dragHeld"]);
    ui.mouse_up_at(destination, MouseButton::Left).await?;
    compare_state(&snapshot(&ui).await?, &reference["dragReleased"]);

    reopen(&ui).await?;
    ui.invoke_command("veto").await?;
    click_label(&ui).await?;
    compare_state(&snapshot(&ui).await?, &reference["vetoed"]);
    ui.invoke_command("veto").await?;
    click_label(&ui).await?;
    compare_state(&snapshot(&ui).await?, &reference["afterVeto"]);

    reopen(&ui).await?;
    ui.press_key(Key::Named(NamedKey::Home)).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    reopen(&ui).await?;
    ui.invoke_command("veto").await?;
    let destination = drag_over_other_row(&ui, "banana", "green-label").await?;
    ui.mouse_up_at(destination, MouseButton::Left).await?;
    compare_state(&snapshot(&ui).await?, &reference["dragVetoed"]);
    ui.invoke_command("veto").await?;
    let destination = drag_over_other_row(&ui, "banana", "green-label").await?;
    ui.mouse_up_at(destination, MouseButton::Left).await?;
    compare_state(&snapshot(&ui).await?, &reference["dragAfterVeto"]);

    verify_enter_modifiers(&ui, profile.native).await?;
    println!("Rich Select item verified for {}", profile.name());
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Rich Select item".into(),
        width: 480,
        height: 410,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("select-item-content").step("Chromium comparison", verify),
    );
    AppRunner::new(Demo { window }).run(())
}
