//! Exercise the installed ButtonGroupText source contract in a live native window.
#[path = "support/button_group_text_fixture.rs"]
mod fixture;

use fixture::AuthoredAction;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupProps, ButtonGroupState, ButtonGroupText, ButtonGroupTextProps,
        ButtonGroupTextRender, ButtonGroupTextRenderProps,
    },
    data::SourceElement,
    gfx_ui::{
        self, Brush, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildrenHandle, Rect, Svg, Text},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::{TextStyle, TextWeight},
        var::{State, StateCell},
    },
    input::{Input, InputState},
    label::{Label, LabelProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc, time::Duration};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"><rect width="24" height="24" fill="currentColor"/></svg>"#;

#[component(hierarchy:root {group account presses})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: ButtonGroup,
    #[child]
    account: ButtonGroup,
    #[child]
    presses: Text,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let [style, mode] = profile();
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
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        let ink = State::new(TextStyle {
            family: Some(FONT_FAMILY),
            font_size: Some(24.),
            line_height: Some(32.0.into()),
            weight: Some(TextWeight::BOLD),
            color: Some(Brush::Solid(Color::rgb(174, 25, 57))),
            ..Default::default()
        });
        ctx.provide_text_style(self.root.id(), &ink)?;

        let activations = StateCell::new(0u32);
        let display = activations.map_state(|n| n.to_string());
        self.presses
            .semantic_value(&display)
            .text(display)
            .automation_id("presses");
        self.group.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps::default(),
        );
        let children = self.group.handle();
        let host = Rc::new(RefCell::new(None::<DynChildrenHandle>));
        let prefix_host = host.clone();
        let color = theme.clone();
        children.push_with::<ButtonGroupText, _>(move |part, _| {
            part.configure(
                &color,
                ButtonGroupTextProps {
                    text: "Prefix",
                    custom: true,
                    ..Default::default()
                },
            )?;
            part.automation_id("prefix");
            part.text.automation_id("prefix-label");
            *prefix_host.borrow_mut() = Some(part.content.handle());
            Ok(())
        })?;

        let authored = State::new(TextStyle::default());
        let style_source = authored.clone();
        let color = theme.clone();
        children.push_with::<ButtonGroupTextRender<AuthoredAction>, _>(move |part, ctx| {
            part.root.configure(ctx, &activations);
            ctx.provide_text_style(part.id(), &style_source)?;
            part.configure_render(
                ctx,
                &color,
                ButtonGroupTextRenderProps {
                    element: Some(SourceElement::Button),
                    ..Default::default()
                },
            )
        })?;
        self.account.configure(
            &theme,
            &ButtonGroupState::default(),
            ButtonGroupProps {
                accessible_name: Some("Account controls"),
            },
        );
        let account = self.account.handle();
        let editor = Rc::new(RefCell::new(None));
        let mounted_editor = editor.clone();
        let skin = theme.clone();
        account.push_with::<Input, _>(move |input, ctx| {
            input.configure(
                ctx,
                &skin,
                &InputState::default(),
                Default::default(),
                Default::default(),
            )?;
            input.width(px(136.)).automation_id("account-input");
            *mounted_editor.borrow_mut() = Some((input.id(), input.semantics_handle()));
            Ok(())
        })?;
        let skin = theme.clone();
        account.insert_with::<ButtonGroupTextRender<Label>, _>(0, move |part, ctx| {
            let editor = editor.borrow();
            let (target, semantics) = editor
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("Account editor is not mounted"))?;
            part.root.configure(
                ctx,
                &skin,
                LabelProps {
                    text: "Account",
                    target: Some(*target),
                    ..Default::default()
                },
            )?;
            part.automation_id("account-label");
            part.root.text.automation_id("account-caption");
            semantics.set_labelled_by([part.id()]);
            part.configure_render(ctx, &skin, Default::default())
        })?;
        children.push_with::<Button, _>(move |button, ctx| {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "After",
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id("after");
            button.label.automation_id("after-label");
            Ok(())
        })?;

        let late = Command::new("group-text.late", "Insert and recolor", move |_| {
            let content = host
                .borrow()
                .clone()
                .ok_or_else(|| anyhow::anyhow!("Prefix is not mounted"))?;
            content.push_with::<Text, _>(|text, _| {
                text.text("Late child".to_owned())
                    .automation_id("late-label");
                Ok(())
            })?;
            for (name, authored_size) in [("default-icon", false), ("authored-icon", true)] {
                content.push_with::<Svg, _>(move |svg, _| {
                    svg.data(ICON)?;
                    svg.automation_id(name);
                    if authored_size {
                        svg.width(px(20.)).height(px(18.));
                    }
                    Ok(())
                })?;
            }
            let mut next = ink.get_ref().clone();
            next.color = Some(Brush::Solid(Color::rgb(23, 75, 171)));
            ink.set(next);
            Ok(())
        });
        let owner = self.root.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &late)?;
            for (phase, font_size, line_height) in [
                ("authored", 17., 24.),
                ("fractional", 17.375, 24.),
                ("off-grid", 22.37, 32.),
                ("capped", 34., 42.),
                ("below-minimum", 13.75, 20.),
            ] {
                let authored = authored.clone();
                let command = Command::new(
                    format!("group-text.{phase}"),
                    "Apply authored style",
                    move |_| {
                        authored.set(TextStyle {
                            color: Some(Brush::Solid(Color::rgb(71, 105, 31))),
                            font_size: Some(font_size),
                            line_height: Some(line_height.into()),
                            weight: Some(TextWeight(600)),
                            ..Default::default()
                        });
                        Ok(())
                    },
                );
                ctx.register_command(owner, &command)?;
            }
            Ok(())
        });
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}

fn profile() -> [String; 2] {
    [("SHADCN_STYLE", "nova"), ("SHADCN_MODE", "light")]
        .map(|(key, default)| std::env::var(key).unwrap_or_else(|_| default.to_owned()))
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let [style, mode] = profile();
    let oracle: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-group-text-browser.json"
    ))?;
    let expected = oracle["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["style"] == style && p["mode"] == mode)
        .unwrap();
    ui.wait_for_id("rendered").visible().await?;
    ui.move_mouse((8., 8.)).await?;
    let original = ui.find_by_id("rendered").await?.snapshot().await?;
    anyhow::ensure!(
        original.focusable && original.invokable,
        "Authored action lost its native input"
    );
    let idle = Duration::from_secs(2);
    std::fs::create_dir_all("artifacts")?;
    let states = expected["states"].as_array().unwrap();
    for state in states {
        let phase = state["phase"].as_str().unwrap();
        if phase != "initial" {
            ui.invoke_command(format!("group-text.{phase}")).await?;
            ui.wait_for_id("late-label").visible().await?;
        }
        ui.wait_until_idle(idle).await?;
        anyhow::ensure!(ui.find_by_id("rendered").await?.snapshot().await?.id == original.id);
        for id in [
            "prefix-label",
            "late-label",
            "render-label",
            "default-icon",
            "authored-icon",
            "account-caption",
            "account-label",
            "account-input",
        ] {
            let case = &state["actual"][id];
            if case.is_null() {
                continue;
            }
            let node = ui.find_by_id(id).await?.snapshot().await?;
            let [_, _, w, h]: [f32; 4] = serde_json::from_value(case["box"].clone())?;
            anyhow::ensure!(
                (node.bounds.width - w).abs() <= 0.08 && (node.bounds.height - h).abs() <= 0.08,
                "{style}/{mode}/{phase} {id}: native {:?}, expected {w}x{h}",
                node.bounds
            );
            if id.ends_with("-icon") {
                let (x, y) = node.bounds.center().unwrap();
                let patch = ui.screenshot_logical((x as u32, y as u32, 1, 1)).await?;
                anyhow::ensure!(
                    patch
                        .rgba8()
                        .chunks_exact(4)
                        .all(|p| p == [23, 75, 171, 255]),
                    "{style}/{mode}/{phase} {id}: {:?}",
                    patch.rgba8()
                );
            }
        }
        let label = ui.find_by_id("after-label").await?.snapshot().await?.bounds;
        let cap = ui
            .screenshot_logical((
                label.x.floor() as u32,
                label.y.floor() as u32,
                label.width.ceil() as u32,
                label.height.ceil() as u32,
            ))
            .await?;
        let expected_ink: [u8; 3] = if phase == "initial" {
            [174, 25, 57]
        } else {
            [23, 75, 171]
        };
        anyhow::ensure!(
            cap.rgba8().chunks_exact(4).any(|pixel| {
                pixel
                    .iter()
                    .zip(expected_ink)
                    .all(|(actual, expected)| actual.abs_diff(expected) <= 36)
            }),
            "{style}/{mode}/{phase}: Outline label did not paint with the inherited foreground"
        );
        if phase != "initial" {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-button-group-text-{style}-{mode}-{phase}.png"
            ))?;
        }
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("rendered").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("presses").value("1").await?;
    let label = ui.find_by_id("account-label").await?.snapshot().await?;
    let editor = ui.find_by_id("account-input").await?.snapshot().await?;
    anyhow::ensure!(label.role == gfx_ui::semantics::SemanticRole::Label && !label.focusable);
    anyhow::ensure!(label.name.as_deref() == Some("Account"));
    anyhow::ensure!(editor.labelled_by == [label.id]);
    let caption = ui.find_by_id("account-caption").await?.snapshot().await?;
    ui.click(caption.bounds.center().unwrap(), MouseButton::Left)
        .await?;
    ui.wait_for_id("account-input").focused(true).await?;
    ui.type_text("archive").await?;
    ui.wait_for_id("account-input").value("archive").await?;
    println!(
        "{style}/{mode}: {} text composition states, authored focus, and label activation match",
        states.len()
    );
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroupText composition".into(),
        width: 600,
        height: 160,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-text").step(
            "Compare inherited and authored text, retained content, and native activation",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
