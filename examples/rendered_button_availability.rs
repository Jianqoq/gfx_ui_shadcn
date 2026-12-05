//! Actual native focus and pointer behavior of disabled rendered controls.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::ChangeDecision,
    field::{FieldSet, GroupKind},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::Rect,
        input::{Key, KeyInput, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue},
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};
use serde_json::Value;
use std::time::Duration;

fn parameters() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_RENDERED_BUTTON").unwrap_or_else(|_| "button-custom".into()),
    )
}

#[component(hierarchy:root {before fieldset after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    fieldset: FieldSet,
    #[child]
    after: Button,
}

fn configure_toggle(
    toggle: &mut Box<Toggle>,
    ctx: &mut BuildContext<'_>,
    theme: &Theme,
    state: &ToggleState,
    native_button: bool,
    count: StateCell<u32>,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    toggle.configure(
        ctx,
        theme,
        state,
        ToggleProps {
            label: "Subject",
            variant: ToggleVariant::Outline,
            native_button,
            ..Default::default()
        },
        ToggleEvents::new(move |_, _| {
            count.set(count.get_val() + 1);
            Ok(ChangeDecision::Accept)
        }),
    )?;
    toggle.automation_id("subject");
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext<'_>, _: ()) -> anyhow::Result<()> {
        let (style, mode, profile) = parameters();
        let theme = Theme::new(
            if mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        let disabled = StateCell::new(true);
        let fieldset_disabled = StateCell::new(false);
        let count = StateCell::new(0_u32);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.root.automation_id("scene").semantic_value(&count);
        for (widget, id, label) in [
            (&mut self.before, "before", "Before"),
            (&mut self.after, "after", "After"),
        ] {
            widget.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            widget.automation_id(id);
        }
        self.fieldset
            .configure(&theme, Some(&fieldset_disabled), GroupKind::Default);
        self.fieldset.width(px(190.0));
        let native_button = !profile.ends_with("-custom");
        let handle = self.fieldset.content.handle();
        let own = disabled.clone();
        if profile.starts_with("group-") {
            handle.push_with::<ToggleGroup, _>(move |group, _| {
                group.configure(
                    &theme,
                    &ToggleGroupState::default(),
                    ToggleGroupProps {
                        spacing: 0.0,
                        variant: Some(ToggleVariant::Outline),
                        ..Default::default()
                    },
                    ToggleGroupEvents::default(),
                )?;
                let children = group.handle();
                let subject_theme = theme.clone();
                children
                    .push_with("subject", move |toggle, ctx| {
                        let state = ToggleState {
                            disabled: own,
                            ..Default::default()
                        };
                        configure_toggle(toggle, ctx, &subject_theme, &state, native_button, count)
                    })
                    .map_err(anyhow::Error::new)?;
                children
                    .push_with("peer", move |peer, ctx| {
                        peer.configure(
                            ctx,
                            &theme,
                            &ToggleState::default(),
                            ToggleProps {
                                label: "Peer",
                                ..Default::default()
                            },
                            ToggleEvents::default(),
                        )?;
                        peer.automation_id("peer");
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
                Ok(())
            })?;
        } else if profile.starts_with("toggle-") {
            handle.push_with::<Toggle, _>(move |toggle, ctx| {
                let state = ToggleState {
                    disabled: own,
                    ..Default::default()
                };
                configure_toggle(toggle, ctx, &theme, &state, native_button, count)
            })?;
        } else {
            let focusable_when_disabled = profile == "button-focusable";
            handle.push_with::<Button, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Subject",
                        variant: ButtonVariant::Outline,
                        disabled: Some(&own),
                        native_button,
                        focusable_when_disabled,
                        ..Default::default()
                    },
                    ButtonEvents::new(move |_| {
                        count.set(count.get_val() + 1);
                        Ok(())
                    }),
                )?;
                button.automation_id("subject");
                Ok(())
            })?;
        }
        for (name, disable) in [("enable", false), ("disable", true)] {
            let disabled = disabled.clone();
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    disabled.set(disable);
                    Ok(())
                }),
            )?;
        }
        ctx.register_command(
            self.id(),
            &Command::new("gate", "Disable fieldset", move |_| {
                fieldset_disabled.set(true);
                Ok(())
            }),
        )?;
        Ok(())
    }
}

fn bool_at(reference: &Value, key: &str) -> bool {
    reference[key].as_bool().unwrap()
}

fn activation_count(snapshot: &AutomationSnapshot) -> f64 {
    match &snapshot
        .unique_node_by_automation_id("scene")
        .unwrap()
        .value
    {
        Some(AutomationValue::Number(count)) => *count,
        value => panic!("Expected an activation count, got {value:?}"),
    }
}

async fn snapshot(ui: &UiAutomation) -> anyhow::Result<AutomationSnapshot> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    Ok(ui.semantics_snapshot().await?)
}

async fn verify_space(ui: &UiAutomation, reference: &Value, identity: &str) -> anyhow::Result<()> {
    ui.move_mouse((480., 145.)).await?;
    let key = KeyInput::pressed(Key::Named(NamedKey::Space));
    for phase in reference["space"].as_array().unwrap() {
        let name = phase["name"].as_str().unwrap();
        ui.find_by_id("before").await?.focus().await?;
        if !name.starts_with("transfer") {
            ui.find_by_id("subject").await?.focus().await?;
        }
        let start = activation_count(&snapshot(ui).await?);
        ui.key(key.clone()).await?;
        let down = activation_count(&snapshot(ui).await?) - start;
        assert_eq!(
            down,
            phase["down"].as_f64().unwrap(),
            "{identity}/{name} down"
        );
        if name.starts_with("transfer") || name == "blur-return" {
            if name == "blur-return" {
                ui.find_by_id("before").await?.focus().await?;
            }
            ui.find_by_id("subject").await?.focus().await?;
        }
        if matches!(name, "transfer-repeat" | "hold") {
            ui.key(key.clone().repeat(true)).await?;
        }
        let repeated = activation_count(&snapshot(ui).await?) - start;
        assert_eq!(
            repeated,
            phase["repeated"].as_f64().unwrap(),
            "{identity}/{name} held"
        );
        if name.starts_with("disable") {
            ui.invoke_command("disable").await?;
            snapshot(ui).await?;
        }
        if name == "disable-enable" {
            ui.invoke_command("enable").await?;
            ui.find_by_id("subject").await?.focus().await?;
        }
        ui.key(key.released_version()).await?;
        let up = activation_count(&snapshot(ui).await?) - start;
        assert_eq!(
            up,
            phase["up"].as_f64().unwrap(),
            "{identity}/{name} release"
        );
        if name == "disable" {
            ui.invoke_command("enable").await?;
            snapshot(ui).await?;
        }
    }
    Ok(())
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, profile) = parameters();
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/rendered-button-availability-browser.json"
    ))?;
    let reference = fixture["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|report| {
            report["style"] == style && report["mode"] == mode && report["profile"] == profile
        })
        .ok_or_else(|| anyhow::anyhow!("Missing browser profile {style}/{mode}/{profile}"))?;
    ui.wait_for_id("subject").visible().await?;
    let initial = snapshot(&ui).await?;
    let subject = initial.unique_node_by_automation_id("subject").unwrap();
    assert!(subject.disabled && !subject.invokable);
    assert_eq!(
        subject.focusable,
        bool_at(reference, "programmaticallyFocusable")
    );
    let bounds = subject.bounds;
    let center = (
        bounds.x + bounds.width / 2.0,
        bounds.y + bounds.height / 2.0,
    );
    let sample = (
        (bounds.x + 5.0).round() as u32,
        center.1.round() as u32,
        1,
        1,
    );

    ui.find_by_id("before").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    let tab = snapshot(&ui).await?;
    assert!(
        tab.unique_node_by_automation_id(reference["tabTarget"].as_str().unwrap())
            .unwrap()
            .focused
    );
    ui.find_by_id("before").await?.focus().await?;
    let requested = ui.find_by_id("subject").await?.focus().await;
    assert_eq!(
        requested.is_ok(),
        bool_at(reference, "programmaticallyFocusable")
    );
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    snapshot(&ui).await?;
    let edge = (
        (center.0 - 3.0).round() as u32,
        bounds.y.round() as u32,
        6,
        3,
    );
    let before_space = ui.screenshot_logical(edge).await?;
    let space = KeyInput::pressed(Key::Named(NamedKey::Space));
    ui.key(space.clone()).await?;
    snapshot(&ui).await?;
    let held_space = ui.screenshot_logical(edge).await?;
    assert_eq!(
        before_space.rgba8() != held_space.rgba8(),
        bool_at(reference, "disabledKeyboardMoved"),
        "{profile} disabled Space paint"
    );
    ui.key(space.released_version()).await?;
    assert_eq!(
        activation_count(&snapshot(&ui).await?),
        reference["disabledKeyboardCount"].as_f64().unwrap()
    );

    ui.find_by_id("before").await?.focus().await?;
    ui.move_mouse((480.0, 145.0)).await?;
    snapshot(&ui).await?;
    let rest = ui.screenshot_logical(sample).await?;
    ui.move_mouse(center).await?;
    snapshot(&ui).await?;
    let hover = ui.screenshot_logical(sample).await?;
    assert_eq!(
        hover.rgba8() != rest.rgba8(),
        bool_at(reference, "hoverPaintChanged"),
        "{profile} hover paint"
    );
    ui.click(center, MouseButton::Left).await?;
    let pressed = snapshot(&ui).await?;
    assert!(
        !pressed
            .unique_node_by_automation_id("subject")
            .unwrap()
            .focused
    );
    assert_eq!(
        pressed
            .unique_node_by_automation_id("before")
            .unwrap()
            .focused,
        bool_at(reference, "retainedPointerFocus")
    );
    assert_eq!(
        activation_count(&pressed),
        reference["disabledPointerCount"].as_f64().unwrap()
    );

    ui.invoke_command("enable").await?;
    snapshot(&ui).await?;
    ui.click(center, MouseButton::Left).await?;
    let enabled = snapshot(&ui).await?;
    let subject = enabled.unique_node_by_automation_id("subject").unwrap();
    assert!(!subject.disabled && subject.focusable && subject.invokable);
    assert_eq!(subject.focused, bool_at(reference, "enabledFocused"));
    assert_eq!(
        activation_count(&enabled),
        reference["enabledCount"].as_f64().unwrap()
    );

    let identity = format!("{style}/{mode}/{profile}");
    verify_space(&ui, reference, &identity).await?;
    if profile == "button-native" && style == "nova" {
        ui.find_by_id("subject").await?.focus().await?;
        let rest = ui.screenshot_logical(edge).await?;
        let count = activation_count(&snapshot(&ui).await?);
        ui.key(space.clone()).await?;
        snapshot(&ui).await?;
        let pressed = ui.screenshot_logical(edge).await?;
        assert_ne!(
            pressed.rgba8(),
            rest.rgba8(),
            "native held Space moves the Button"
        );
        ui.reset_input().await?;
        snapshot(&ui).await?;
        let canceled = ui.screenshot_logical(edge).await?;
        assert_eq!(
            canceled.rgba8(),
            rest.rgba8(),
            "input reset clears pressed paint"
        );
        ui.key(space.released_version()).await?;
        assert_eq!(activation_count(&snapshot(&ui).await?), count);
    }
    let before_gate = activation_count(&snapshot(&ui).await?);
    ui.invoke_command("gate").await?;
    let fieldset = snapshot(&ui).await?;
    let subject = fieldset.unique_node_by_automation_id("subject").unwrap();
    let disabled = bool_at(&reference["fieldset"], "nativeDisabled");
    assert_eq!(subject.disabled, disabled);
    assert_eq!(subject.focused, bool_at(reference, "fieldsetFocused"));
    ui.find_by_id("before").await?.focus().await?;
    let requested = ui.find_by_id("subject").await?.focus().await;
    assert_eq!(requested.is_ok(), !disabled);
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    assert_eq!(
        activation_count(&snapshot(&ui).await?) - before_gate,
        reference["fieldsetCount"].as_f64().unwrap()
    );
    println!("Rendered button verified for {identity}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Rendered button availability".into(),
        width: 500,
        height: 160,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("rendered-button-availability").step(
            "Disabled interaction and paint follow the source element",
            verify,
        ),
    );
    AppRunner::new(Demo { window }).run(())
}
