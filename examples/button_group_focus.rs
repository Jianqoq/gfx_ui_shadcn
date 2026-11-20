//! Compare native Tab traversal with Chromium's installed Base ButtonGroup.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupProps, ButtonGroupSeparator, ButtonGroupSeparatorProps,
        ButtonGroupState, ButtonGroupText, ButtonGroupTextProps, Orientation,
    },
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, ModifiersState, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        props::BorderWidths,
        semantics::SemanticRole,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[component(hierarchy:root {label})]
struct AuthoredButton {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}

impl AuthoredButton {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        let focused = StateCell::new(false);
        let token = theme.tokens.get_val().foreground;
        self.root
            .align_items(align_center())
            .justify_content(justify_center())
            .pad_left(px(8.))
            .pad_right(px(8.))
            .min_height(px(24.))
            .automation_id("authored")
            .accessible_name("Authored")
            .semantic_role(SemanticRole::Button)
            .border_widths(BorderWidths::all(1.0));
        self.root
            .border_color(gfx_ui::var::Derived::computed_eq([focused.dependency()], {
                let focused = focused.clone();
                move || {
                    gfx_ui::Brush::Solid(if focused.get_val() {
                        token
                    } else {
                        Color::TRANSPARENT
                    })
                }
            }));
        let active = focused.clone();
        self.root.on_focused(ctx, move |event| {
            active.set_if_changed(event.event.focus_visible);
            Ok(())
        });
        self.root.on_blurred(ctx, move |_| {
            focused.set_if_changed(false);
            Ok(())
        });
        self.root.on_activated(ctx, |_| Ok(()));
        self.label.text("Authored".to_owned()).color(token);
    }
}

fn action(
    button: &mut Box<Button>,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &'static str,
    label: &'static str,
) -> gfx_ui::errors::Result<()> {
    let disabled = StateCell::new(id == "disabled");
    button.configure(
        ctx,
        theme,
        ButtonProps {
            label,
            variant: ButtonVariant::Outline,
            disabled: Some(&disabled),
            ..Default::default()
        },
        ButtonEvents::default(),
    )?;
    button.automation_id(id);
    Ok(())
}

#[component(hierarchy:root {before group after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    group: ButtonGroup,
    #[child]
    after: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let [style, mode, orientation] = profile();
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
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(16.))
            .pad(px(24.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;
        action(&mut self.before, ctx, &theme, "before", "Before")?;
        action(&mut self.after, ctx, &theme, "after", "After")?;
        let state = ButtonGroupState::default();
        let column = orientation == "vertical";
        if column {
            state.orientation.set(Orientation::Vertical);
        }
        self.group.configure(
            &theme,
            &state,
            ButtonGroupProps {
                accessible_name: Some("Modifiers"),
            },
        );
        let group = self.group.handle();
        let tokens = theme.clone();
        group.push_with::<ButtonGroupText, _>(move |part, _| {
            part.configure(
                &tokens,
                ButtonGroupTextProps {
                    text: "Filter",
                    ..Default::default()
                },
            )?;
            part.automation_id("text");
            Ok(())
        })?;
        let tokens = theme.clone();
        group.push_with::<Button, _>(move |button, ctx| {
            action(button, ctx, &tokens, "left", "Left")
        })?;
        let tokens = theme.clone();
        group.push_with::<ButtonGroupSeparator, _>(move |part, _| {
            part.configure(
                &tokens,
                ButtonGroupSeparatorProps {
                    orientation: if column {
                        Orientation::Horizontal
                    } else {
                        Orientation::Vertical
                    },
                },
            );
            part.automation_id("separator");
            Ok(())
        })?;
        group.push_plain_with::<Text, _>(move |part, _| {
            part.text("or".to_owned())
                .width(px(24.))
                .min_height(px(24.))
                .automation_id("plain");
            Ok(())
        })?;
        let tokens = theme.clone();
        group.push_plain_with::<AuthoredButton, _>(move |part, ctx| {
            part.configure(ctx, &tokens);
            Ok(())
        })?;
        for (id, label) in [("disabled", "Disabled"), ("right", "Right")] {
            let tokens = theme.clone();
            group.push_with::<Button, _>(move |button, ctx| {
                action(button, ctx, &tokens, id, label)
            })?;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Example {
    window: Window<Scene>,
}

fn profile() -> [String; 3] {
    [
        ("SHADCN_STYLE", "nova"),
        ("SHADCN_MODE", "light"),
        ("SHADCN_ORIENTATION", "horizontal"),
    ]
    .map(|(key, default)| std::env::var(key).unwrap_or_else(|_| default.to_owned()))
}

async fn check(ui: &UiAutomation) -> anyhow::Result<()> {
    let [style, mode, orientation] = profile();
    let fixture: Value = serde_json::from_str(include_str!(
        "../tests/fixtures/button-group-focus-browser.json"
    ))?;
    let project = Path::new(env!("CARGO_MANIFEST_DIR"));
    for (relative, expected) in fixture["sources"].as_object().unwrap() {
        let bytes = std::fs::read(project.join(relative))?;
        anyhow::ensure!(
            format!("{:x}", Sha256::digest(bytes)) == expected.as_str().unwrap(),
            "Pinned source changed: {relative}"
        );
    }
    let expected = fixture["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|sample| {
            sample["style"] == style
                && sample["mode"] == mode
                && sample["orientation"] == orientation
        })
        .ok_or_else(|| anyhow::anyhow!("Missing browser profile {style}/{mode}/{orientation}"))?;
    ui.wait_for_id("right").visible().await?;
    for phase in ["forward", "reverse"] {
        if phase == "reverse" {
            ui.set_modifiers(ModifiersState::SHIFT).await?;
        }
        for target in expected[phase].as_array().unwrap() {
            let id = target["id"].as_str().unwrap();
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            ui.wait_for_id(id).focused(true).await?;
            if phase == "forward" && id == "authored" {
                std::fs::create_dir_all("artifacts")?;
                ui.screenshot_full().await?.save(format!(
                    "artifacts/native-button-group-focus-{style}-{mode}-{orientation}.png"
                ))?;
            }
        }
    }
    ui.set_modifiers(ModifiersState::empty()).await?;
    println!("{style}/{mode}/{orientation}: nine Tab transfers agree with Chromium");
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Native ButtonGroup focus".into(),
        width: 520,
        height: 420,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("button-group-focus").step(
            "Compare Tab and Shift+Tab with official ButtonGroup",
            |ui| async move { check(&ui).await },
        ),
    );
    AppRunner::new(Example { window }).run(())
}
