//! Real native fixture for standalone Toggle ownership and Windows UI Automation.
use std::time::Duration;

use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleSize, ToggleState, ToggleVariant},
};

#[component(hierarchy:root {controlled uncontrolled custom veto disabled publish disable trace})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    controlled: Toggle,
    #[child]
    uncontrolled: Toggle,
    #[child]
    custom: Toggle,
    #[child]
    veto: Toggle,
    #[child]
    disabled: Toggle,
    #[child]
    publish: Button,
    #[child]
    disable: Button,
    #[child]
    trace: Text,
}

fn record(trace: &State<String>, id: &'static str, decision: ChangeDecision) -> ToggleEvents {
    let trace = trace.clone();
    ToggleEvents::new(move |next, _| {
        trace.update(|line| {
            if line == "Ready" {
                line.clear();
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(id);
            line.push(':');
            line.push(if next { '1' } else { '0' });
        });
        Ok(decision)
    })
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        let trace = State::new("Ready".to_owned());
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(16.0))
            .gap(px(8.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;

        let controlled = ToggleState::default();
        self.controlled.configure_controlled(
            ctx,
            &theme,
            &controlled,
            ToggleProps {
                label: "Bold",
                accessible_name: Some("Controlled bold"),
                variant: ToggleVariant::Outline,
                size: ToggleSize::Lg,
                ..Default::default()
            },
            record(&trace, "controlled", ChangeDecision::Accept),
        )?;
        self.controlled.automation_id("controlled");
        self.uncontrolled.configure(
            ctx,
            &theme,
            &ToggleState::default(),
            ToggleProps {
                label: "Italic",
                size: ToggleSize::Sm,
                ..Default::default()
            },
            record(&trace, "uncontrolled", ChangeDecision::Accept),
        )?;
        self.uncontrolled.automation_id("uncontrolled");

        let custom = ToggleState::default();
        self.custom.configure(
            ctx,
            &theme,
            &custom,
            ToggleProps {
                native_button: false,
                custom: true,
                ..Default::default()
            },
            record(&trace, "custom", ChangeDecision::Accept),
        )?;
        self.custom.automation_id("custom");
        // Keep a strict reproduction of the renderer's missing automatic text semantics.
        let plain_text = std::env::var_os("SHADCN_TOGGLE_PLAIN_TEXT").is_some();
        self.custom
            .content
            .handle()
            .push_with::<Text, _>(move |text, _| {
                let label = "Custom underline";
                text.text(label.to_owned());
                if !plain_text {
                    text.semantic_role(SemanticRole::Label)
                        .semantic_value(label);
                }
                Ok(())
            })?;

        self.veto.configure(
            ctx,
            &theme,
            &ToggleState::default(),
            ToggleProps {
                label: "Veto",
                variant: ToggleVariant::Outline,
                ..Default::default()
            },
            record(&trace, "veto", ChangeDecision::Cancel),
        )?;
        self.veto.automation_id("veto");

        let disabled = ToggleState::new(true);
        disabled.disabled.set(true);
        self.disabled.configure(
            ctx,
            &theme,
            &disabled,
            ToggleProps {
                label: "Disabled",
                ..Default::default()
            },
            record(&trace, "disabled", ChangeDecision::Accept),
        )?;
        self.disabled.automation_id("disabled");

        let pressed = controlled.pressed.clone();
        self.publish.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Publish pressed",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                pressed.set(true);
                Ok(())
            }),
        )?;
        self.publish.automation_id("publish");
        self.disable.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Disable controls",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                controlled.disabled.set(true);
                custom.disabled.set(true);
                Ok(())
            }),
        )?;
        self.disable.automation_id("disable");
        self.trace
            .text(&trace)
            .semantic_role(SemanticRole::Label)
            .semantic_value(&trace)
            .automation_id("trace");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Standalone Toggle acceptance".into(),
        width: 350,
        height: 370,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_TOGGLE_KEYS").is_some() {
        use gfx_ui_shadcn::gfx_ui::{
            automation::AutomationScenario,
            input::{Key, NamedKey},
        };

        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("standalone-toggle-input").step(
                "Controlled activation from click, Space and Enter",
                |ui| async move {
                    ui.wait_for_id("controlled").visible().await?;
                    let controlled = ui.find_by_id("controlled").await?;
                    let identity = controlled.snapshot().await?.id;
                    controlled.click().await?;
                    ui.wait_for_id("trace").value("controlled:1").await?;
                    assert_eq!(controlled.snapshot().await?.pressed, Some(false));

                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("trace")
                        .value("controlled:1 controlled:1")
                        .await?;
                    assert_eq!(controlled.snapshot().await?.pressed, Some(false));

                    ui.find_by_id("publish").await?.click().await?;
                    ui.wait_for_id("controlled").pressed(true).await?;
                    controlled.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    let trace = "controlled:1 controlled:1 controlled:0";
                    ui.wait_for_id("trace").value(trace).await?;
                    assert_eq!(controlled.snapshot().await?.pressed, Some(true));
                    assert_eq!(controlled.snapshot().await?.id, identity);

                    if let Some(path) = std::env::var_os("SHADCN_TOGGLE_SCREENSHOT") {
                        ui.move_mouse((330.0, 348.0)).await?;
                        ui.wait_until_idle(Duration::from_secs(2)).await?;
                        ui.screenshot_full().await?.save(path)?;
                    }
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(App { window }).run(())
}
