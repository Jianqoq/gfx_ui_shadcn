//! Paired native/browser shadow compositing and retained active-recipe acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        self, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[component(hierarchy:root {normal disabled})]
struct Row {
    #[child]
    root: Rect,
    #[child]
    normal: Button,
    #[child]
    disabled: Button,
}
impl Row {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        variant: ButtonVariant,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.flex_direction(flex_row()).gap(px(16.0));
        let name = format!("{variant:?}").to_lowercase();
        for (button, disabled) in [(&mut self.normal, false), (&mut self.disabled, true)] {
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label: &name,
                    variant,
                    disabled: Some(&StateCell::new(disabled)),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            button.automation_id(format!(
                "{prefix}-{name}-{}",
                if disabled { "disabled" } else { "normal" }
            ));
        }
        Ok(())
    }
}
#[component(hierarchy:root {toggle animated})]
struct Controls {
    #[child]
    root: Rect,
    #[child]
    toggle: Button,
    #[child]
    animated: Button,
}
impl Controls {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.flex_direction(flex_row()).gap(px(16.0));
        let variant = StateCell::new(ButtonVariant::Ghost);
        let source = variant.clone();
        self.toggle.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Switch recipe",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                source.set(if source.get_val() == ButtonVariant::Ghost {
                    ButtonVariant::Outline
                } else {
                    ButtonVariant::Ghost
                });
                Ok(())
            }),
        )?;
        self.toggle.automation_id(format!("{prefix}-trigger"));
        let animated_theme = Theme::new(theme.tokens.get_val().mode, theme.style.get_val());
        self.animated.configure(
            ctx,
            &animated_theme,
            ButtonProps {
                label: "Animated",
                variant_source: Some(&variant),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.animated.automation_id(format!("{prefix}-animated"));
        Ok(())
    }
}
#[component(hierarchy:root {heading rows controls})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    rows: DynChildren,
    #[child]
    controls: Controls,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
        style: Style,
    ) -> anyhow::Result<()> {
        let theme = Theme::new(mode, style);
        theme
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .color(if mode == Mode::Dark {
                Color::rgb(128, 128, 128)
            } else {
                theme.tokens.get_val().background
            });
        self.heading
            .text("Button shadows".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        self.rows.flex_direction(flex_column()).gap(px(16.0));
        for variant in [
            ButtonVariant::Default,
            ButtonVariant::Outline,
            ButtonVariant::Secondary,
            ButtonVariant::Ghost,
            ButtonVariant::Destructive,
            ButtonVariant::Link,
        ] {
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.rows.handle().push_with::<Row, _>(move |row, ctx| {
                row.configure(ctx, &theme, variant, &prefix)
                    .map_err(Into::into)
            })?;
        }
        self.controls.configure(ctx, &theme, prefix)?;
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Matrix {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Matrix {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        self.light.configure(ctx, Mode::Light, "light", style)?;
        self.dark.configure(ctx, Mode::Dark, "dark", style)?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct ShadowsApp {
    window: Window<Matrix>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui Native Button shadows".into(),
        width: 1040,
        height: 520,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-button-shadows").step(
                "Real opacity, shadow pixels and retained recipe changes",
                |ui| async move {
                    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                        "vega"
                    } else {
                        "nova"
                    };
                    let timeout = Duration::from_secs(5);
                    ui.wait_for_id("light-outline-normal").visible().await?;
                    ui.move_mouse((1020.0, 500.0)).await?;
                    ui.wait_until_idle(timeout).await?;
                    let image = ui.screenshot_full().await?;
                    image.save(format!("artifacts/native-button-shadows-{style}.png"))?;
                    let sample = |x: f32, y: f32| pixel(&image, x, y);
                    let mut pixels = Vec::new();
                    let mut geometry = Vec::new();
                    for mode in ["light", "dark"] {
                        for variant in [
                            "default",
                            "outline",
                            "secondary",
                            "ghost",
                            "destructive",
                            "link",
                        ] {
                            for state in ["normal", "disabled"] {
                                let id = format!("{mode}-{variant}-{state}");
                                let node = ui.find_by_id(&id).await?.snapshot().await?;
                                let b = node.bounds;
                                pixels.push(serde_json::json!({"id":id,
                            "body":sample(b.x+4.0, b.y+b.height/2.0),
                            "below":sample(b.x+b.width/2.0, b.y+b.height+1.0)}));
                                geometry.push(serde_json::json!({"id":id,"x":b.x,"y":b.y,
                            "width":b.width,"height":b.height}));
                            }
                        }
                    }
                    let actual = serde_json::json!({"pixels":pixels,"nodes":geometry});
                    std::fs::write(
                        format!("artifacts/native-button-shadows-{style}.json"),
                        serde_json::to_string_pretty(&actual)?,
                    )?;
                    compare(style, &actual);
                    let target = ui.find_by_id("light-animated").await?;
                    let before = target.snapshot().await?;
                    ui.find_by_id("light-trigger").await?.click().await?;
                    ui.move_mouse((1020.0, 500.0)).await?;
                    ui.wait_until_idle(timeout).await?;
                    let after = target.snapshot().await?;
                    assert_eq!(before.id, after.id);
                    assert_eq!(before.bounds, after.bounds);
                    let image = ui.screenshot_full().await?;
                    image.save(format!(
                        "artifacts/native-button-shadows-active-{style}.png"
                    ))?;
                    let b = after.bounds;
                    let below = pixel(&image, b.x + b.width / 2.0, b.y + b.height + 1.0)[0];
                    let expected = if style == "vega" { 251 } else { 255 };
                    assert!(
                        (i16::from(below) - expected).abs() <= 1,
                        "retained {style} shadow: {below}"
                    );
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(ShadowsApp { window }).run(())
}

fn pixel(image: &gfx_ui::automation::Screenshot, x: f32, y: f32) -> Vec<u8> {
    let scale = image.width() as f32 / 1040.0;
    let x = (x * scale).floor() as usize;
    let y = (y * scale).floor() as usize;
    image.rgba8()[(y * image.width() as usize + x) * 4..][..4].to_vec()
}

fn compare(style: &str, actual: &serde_json::Value) {
    let reference: serde_json::Value = serde_json::from_str(if style == "vega" {
        include_str!("../docs/screenshots/browser-button-shadows-vega.json")
    } else {
        include_str!("../docs/screenshots/browser-button-shadows-nova.json")
    })
    .unwrap();
    for (group, fields, tolerance) in [
        ("pixels", &["body", "below"][..], 1.0),
        ("nodes", &["x", "y", "width", "height"][..], 0.02),
    ] {
        for node in actual[group].as_array().unwrap() {
            let expected = reference[group]
                .as_array()
                .unwrap()
                .iter()
                .find(|n| n["id"] == node["id"])
                .unwrap();
            for field in fields {
                if group == "pixels" {
                    for channel in 0..4 {
                        let a = node[field][channel].as_f64().unwrap();
                        let b = expected[field][channel].as_f64().unwrap();
                        assert!(
                            (a - b).abs() <= tolerance,
                            "{style} {} {field}[{channel}]: native {a}, browser {b}",
                            node["id"]
                        );
                    }
                } else {
                    let a = node[field].as_f64().unwrap();
                    let b = expected[field].as_f64().unwrap();
                    assert!(
                        (a - b).abs() <= tolerance,
                        "{style} {} {field}: native {a}, browser {b}",
                        node["id"]
                    );
                }
            }
        }
    }
}
