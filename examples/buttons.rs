//! Official Button state matrix and real native held-pointer / keyboard acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, NamedKey},
        interaction::{keyboard::input::KeyInput, mouse_handler::MouseButton},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::StateCell,
    },
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use std::time::Duration;
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg>"#;
#[component(hierarchy:root {heading buttons})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    buttons: DynChildren,
}
impl Panel {
    fn configure(self: &mut Box<Self>, mode: Mode, prefix: &str) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        self.root
            .flex_direction(flex_column())
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .pad(px(24.0))
            .gap(px(12.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Button states".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        self.buttons
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.0));
        for (name, variant, expanded, invalid, disabled, popup) in [
            (
                "Default",
                ButtonVariant::Default,
                false,
                false,
                false,
                false,
            ),
            (
                "Expanded outline",
                ButtonVariant::Outline,
                true,
                false,
                false,
                false,
            ),
            (
                "Expanded secondary",
                ButtonVariant::Secondary,
                true,
                false,
                false,
                false,
            ),
            (
                "Expanded ghost",
                ButtonVariant::Ghost,
                true,
                false,
                false,
                false,
            ),
            ("Invalid", ButtonVariant::Default, false, true, false, false),
            (
                "Disabled invalid",
                ButtonVariant::Default,
                false,
                true,
                true,
                false,
            ),
            ("Popup", ButtonVariant::Default, false, false, false, true),
            ("Link", ButtonVariant::Link, false, false, false, false),
            (
                "Add item",
                ButtonVariant::Default,
                false,
                false,
                false,
                false,
            ),
            ("Icon", ButtonVariant::Default, false, false, false, false),
            (
                "Destructive",
                ButtonVariant::Destructive,
                false,
                false,
                false,
                false,
            ),
        ] {
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.buttons
                .handle()
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label: if name == "Icon" { "" } else { name },
                            variant,
                            size: if name == "Icon" {
                                ButtonSize::IconSm
                            } else {
                                ButtonSize::Default
                            },
                            disabled: Some(&StateCell::new(disabled)),
                            invalid: Some(&StateCell::new(invalid)),
                            expanded: expanded.then(|| StateCell::new(true)).as_ref(),
                            has_popup: popup,
                            accessible_name: Some(name),
                            leading_icon: matches!(name, "Icon" | "Add item").then_some(PLUS),
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )?;
                    button.automation_id(format!("{prefix}-button-{name}"));
                    Ok(())
                })?;
        }
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Buttons {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Buttons {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        self.light.configure(Mode::Light, "light")?;
        self.dark.configure(Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct ButtonsApp {
    window: Window<Buttons>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native button states".into(),
        width: 920,
        height: 580,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-buttons").step(
                "Held pointer, Space, Enter and popup suppression",
                |ui| async move {
                    let timeout = Duration::from_secs(2);
                    let button = ui.wait_for_id("light-button-Default").visible().await?;
                    ui.wait_until_idle(timeout).await?;
                    let baseline = ui.screenshot_full().await?;
                    baseline.save("artifacts/native-buttons.png")?;
                    let original = button.snapshot().await?.bounds;
                    let scale = baseline.width() as f32 / 920.0;
                    let sample = |x: f32, y: f32| {
                        let x = (x * scale).floor() as usize;
                        let y = (y * scale).floor() as usize;
                        &baseline.rgba8()[(y * baseline.width() as usize + x) * 4..][..3]
                    };
                    // The official bg-clip-padding leaves its transparent 1px border unfilled.
                    // Check actual presented coverage, not just matching semantic/layout bounds.
                    assert_eq!(
                        sample(original.x + original.width * 0.5, original.y + 0.5),
                        [255, 255, 255],
                        "button background covered its transparent top border"
                    );
                    assert_eq!(
                        sample(original.x + 0.5, original.y + original.height * 0.5),
                        [255, 255, 255],
                        "button background covered its transparent left border"
                    );
                    assert_eq!(
                        sample(original.x + original.width * 0.5, original.y + 1.5),
                        [23, 23, 23]
                    );
                    // Background clipping must keep the outer border box in the hit target.
                    ui.mouse_down_at(
                        (original.x + 0.5, original.y + original.height * 0.5),
                        MouseButton::Left,
                    )
                    .await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(button.snapshot().await?.bounds.y, original.y + 1.0);
                    ui.move_mouse((919.0, 570.0)).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(button.snapshot().await?.bounds.y, original.y + 1.0);
                    ui.mouse_up(MouseButton::Left).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(button.snapshot().await?.bounds.y, original.y);
                    button.focus().await?;
                    ui.key(KeyInput::pressed(Key::Named(NamedKey::Space)))
                        .await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(button.snapshot().await?.bounds.y, original.y + 1.0);
                    ui.key(KeyInput::released(Key::Named(NamedKey::Space)))
                        .await?;
                    ui.wait_until_idle(timeout).await?;
                    ui.key(KeyInput::pressed(Key::Named(NamedKey::Enter)))
                        .await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(button.snapshot().await?.bounds.y, original.y);
                    ui.key(KeyInput::released(Key::Named(NamedKey::Enter)))
                        .await?;
                    let popup = ui.find_by_id("light-button-Popup").await?;
                    popup.focus().await?;
                    let y = popup.snapshot().await?.bounds.y;
                    ui.key(KeyInput::pressed(Key::Named(NamedKey::Space)))
                        .await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(popup.snapshot().await?.bounds.y, y);
                    ui.key(KeyInput::released(Key::Named(NamedKey::Space)))
                        .await?;
                    ui.find_by_id("dark-button-Destructive")
                        .await?
                        .focus()
                        .await?;
                    ui.wait_until_idle(timeout).await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-buttons-focus.png")?;
                    let link = ui.find_by_id("light-button-Link").await?;
                    let before = link.snapshot().await?.bounds;
                    ui.move_mouse(before.center().unwrap()).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(link.snapshot().await?.bounds, before);
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-buttons-link.png")?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(ButtonsApp { window }).run(())
}
