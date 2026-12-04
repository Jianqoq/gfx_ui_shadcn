//! Toggle rendering and native pointer/keyboard/lifecycle acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::SemanticRole,
        text::TextWeight,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toggle::{
        Toggle, ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState,
        ToggleVariant,
    },
};
use std::time::Duration;
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 4h8a4 4 0 0 1 0 8H6m0 0h9a4 4 0 0 1 0 8H6V4"/></svg>"#;
#[component(hierarchy:root {text})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    text: Text,
}
#[component(hierarchy:root {heading rows icons {icon leading trailing} custom reconfigure cancel status},prepare:prepare)]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    rows: DynChildren,
    #[child]
    icons: Rect,
    #[child]
    icon: Toggle,
    #[child]
    leading: Toggle,
    #[child]
    trailing: Toggle,
    #[child]
    custom: Toggle,
    #[child]
    reconfigure: Button,
    #[child]
    cancel: Toggle,
    #[child]
    status: Text,
    #[default(Theme::default())]
    theme: Theme,
    #[default(ToggleState::default())]
    custom_state: ToggleState,
    #[default(StateCell::new(0u64))]
    generation: StateCell<u64>,
    #[default(0u64)]
    installed_generation: u64,
    #[default(State::new("Ready".to_owned()))]
    message: State<String>,
}
impl Panel {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let generation = self.generation.get_val();
        if generation != self.installed_generation {
            self.custom.configure(
                ctx,
                &self.theme,
                &self.custom_state,
                ToggleProps {
                    custom: true,
                    accessible_name: Some("Custom content"),
                    ..Default::default()
                },
                ToggleEvents::default(),
            )?;
            self.installed_generation = generation;
        }
        Ok(())
    }
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.theme.set_mode(mode);
        self.theme.motion.set(MotionPolicy::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            self.theme.style.set(Style::Vega);
        }
        let theme = &self.theme;
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(12.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(Tokens::neutral(mode).background);
        self.heading
            .text("Toggle".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(Tokens::neutral(mode).foreground);
        self.rows
            .width(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(12.0));
        for (label, pressed, disabled, invalid, variant, size) in [
            (
                "Default",
                false,
                false,
                false,
                ToggleVariant::Default,
                ToggleSize::Default,
            ),
            (
                "Pressed",
                true,
                false,
                false,
                ToggleVariant::Default,
                ToggleSize::Default,
            ),
            (
                "Outline",
                false,
                false,
                false,
                ToggleVariant::Outline,
                ToggleSize::Default,
            ),
            (
                "Outline pressed",
                true,
                false,
                false,
                ToggleVariant::Outline,
                ToggleSize::Default,
            ),
            (
                "Disabled",
                false,
                true,
                false,
                ToggleVariant::Default,
                ToggleSize::Default,
            ),
            (
                "Disabled pressed",
                true,
                true,
                false,
                ToggleVariant::Default,
                ToggleSize::Default,
            ),
            (
                "Invalid",
                false,
                false,
                true,
                ToggleVariant::Default,
                ToggleSize::Default,
            ),
            (
                "Invalid outline",
                false,
                false,
                true,
                ToggleVariant::Outline,
                ToggleSize::Default,
            ),
            (
                "Small",
                false,
                false,
                false,
                ToggleVariant::Default,
                ToggleSize::Sm,
            ),
            (
                "Large",
                false,
                false,
                false,
                ToggleVariant::Default,
                ToggleSize::Lg,
            ),
        ] {
            let t = theme.clone();
            let id = format!("{prefix}-toggle-{label}");
            self.rows
                .handle()
                .push_with::<Toggle, _>(move |toggle, c| {
                    let state = ToggleState::new(pressed);
                    state.disabled.set(disabled);
                    state.invalid.set(invalid);
                    toggle.configure(
                        c,
                        &t,
                        &state,
                        ToggleProps {
                            label,
                            variant,
                            size,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )?;
                    toggle.automation_id(id.as_str());
                    Ok(())
                })?;
        }
        self.icons
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(12.0));
        let message = self.message.clone();
        self.icon.configure(
            ctx,
            theme,
            &ToggleState::default(),
            ToggleProps {
                icon: Some(ICON),
                accessible_name: Some("Bold"),
                ..Default::default()
            },
            ToggleEvents::new(move |pressed, _| {
                message.set(if pressed { "Bold on" } else { "Bold off" }.to_owned());
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.icon
            .automation_id(format!("{prefix}-toggle-icon").as_str());
        self.leading.configure(
            ctx,
            theme,
            &ToggleState::default(),
            ToggleProps {
                label: "Bold text",
                icon: Some(ICON),
                icon_position: ToggleIconPosition::InlineStart,
                ..Default::default()
            },
            ToggleEvents::default(),
        )?;
        self.trailing.configure(
            ctx,
            theme,
            &ToggleState::default(),
            ToggleProps {
                label: "Bold text",
                size: ToggleSize::Sm,
                icon: Some(ICON),
                icon_position: ToggleIconPosition::InlineEnd,
                ..Default::default()
            },
            ToggleEvents::default(),
        )?;
        self.custom.configure(
            ctx,
            theme,
            &self.custom_state,
            ToggleProps {
                custom: true,
                accessible_name: Some("Custom content"),
                ..Default::default()
            },
            ToggleEvents::default(),
        )?;
        self.custom
            .automation_id(format!("{prefix}-toggle-custom").as_str());
        let message = self.message.clone();
        let color = Tokens::neutral(mode).foreground;
        let id = format!("{prefix}-toggle-custom-child");
        self.custom
            .content
            .handle()
            .push_with::<Content, _>(move |child, c| {
                child
                    .root
                    .color(gfx_ui::Color::TRANSPARENT)
                    .flex_direction(flex_row())
                    .automation_id(id.as_str());
                child
                    .text
                    .text("Custom content".to_owned())
                    .family(FONT_FAMILY)
                    .font_size(14.0)
                    .line_height(20.0)
                    .weight(TextWeight::MEDIUM)
                    .color(color);
                child.root.on_clicked(c, MouseButton::Left, move |event| {
                    event.stop_propagation();
                    message.set("Custom clicked".to_owned());
                    Ok(())
                });
                Ok(())
            })?;
        let generation = self.generation.clone();
        let message = self.message.clone();
        self.reconfigure.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Reconfigure",
                ..Default::default()
            },
            ButtonEvents::new(move |e| {
                generation.set(generation.get_val() + 1);
                message.set("Ready".to_owned());
                e.request_redraw();
                Ok(())
            }),
        )?;
        self.reconfigure
            .automation_id(format!("{prefix}-toggle-reconfigure").as_str());
        let message = self.message.clone();
        self.cancel.configure(
            ctx,
            theme,
            &ToggleState::default(),
            ToggleProps {
                label: "Cancel change",
                variant: ToggleVariant::Outline,
                ..Default::default()
            },
            ToggleEvents::new(move |_, _| {
                message.set("Canceled".to_owned());
                Ok(ChangeDecision::Cancel)
            }),
        )?;
        self.cancel
            .automation_id(format!("{prefix}-toggle-cancel").as_str());
        self.status
            .text(&self.message)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(Tokens::neutral(mode).foreground)
            .semantic_role(SemanticRole::Label)
            .semantic_value(&self.message)
            .automation_id(format!("{prefix}-toggle-status").as_str());
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Toggles {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Toggles {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct TogglesApp {
    window: Window<Toggles>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Toggle".into(),
        width: 1040,
        height: 840,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let suffix = if std::env::var_os("SHADCN_VEGA").is_some() {
            "-vega"
        } else {
            ""
        };
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-toggles").step(
                "Toggle pointer/keyboard and retained custom content",
                move |ui| async move {
                    ui.wait_for_id("light-toggle-icon").visible().await?;
                    ui.move_mouse((1020.0, 820.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let image = ui.screenshot_full().await?;
                    image.save(format!("artifacts/native-toggles{suffix}.png"))?;
                    // CSS outer shadows never tint the transparent interior of Outline controls.
                    for id in ["light-toggle-Outline"] {
                        let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
                        let scale = image.width() as f32 / 1040.0;
                        let x = ((b.x + 4.0) * scale).floor() as usize;
                        let y = ((b.y + b.height / 2.0) * scale).floor() as usize;
                        let offset = (y * image.width() as usize + x) * 4;
                        assert_eq!(&image.rgba8()[offset..][..4], &[255; 4], "{id} interior");
                    }
                    let icon = ui.find_by_id("light-toggle-icon").await?;
                    let original = icon.snapshot().await?;
                    assert_eq!(original.pressed, Some(false));
                    assert_eq!(original.bounds.width, 36.0);
                    icon.click().await?;
                    ui.wait_for_id("light-toggle-icon").pressed(true).await?;
                    ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Space))
                        .await?;
                    ui.wait_for_id("light-toggle-icon").pressed(false).await?;
                    ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Enter))
                        .await?;
                    ui.wait_for_id("light-toggle-icon").pressed(true).await?;
                    assert_eq!(icon.snapshot().await?.id, original.id);
                    ui.find_by_id("light-toggle-cancel").await?.click().await?;
                    ui.wait_for_id("light-toggle-cancel").pressed(false).await?;
                    ui.wait_for_id("light-toggle-status")
                        .value("Canceled")
                        .await?;
                    ui.find_by_id("light-toggle-Invalid outline")
                        .await?
                        .focus()
                        .await?;
                    ui.move_mouse((1020.0, 820.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-toggles-focus{suffix}.png"))?;
                    ui.find_by_id("light-toggle-custom").await?.focus().await?;
                    let child = ui.find_by_id("light-toggle-custom-child").await?;
                    let old = child.snapshot().await?;
                    child.click().await?;
                    ui.wait_for_id("light-toggle-custom").pressed(false).await?;
                    ui.wait_for_id("light-toggle-status")
                        .value("Custom clicked")
                        .await?;
                    ui.find_by_id("light-toggle-reconfigure")
                        .await?
                        .click()
                        .await?;
                    ui.wait_for_id("light-toggle-status").value("Ready").await?;
                    assert_eq!(child.snapshot().await?.id, old.id);
                    child.click().await?;
                    ui.wait_for_id("light-toggle-custom").pressed(false).await?;
                    ui.wait_for_id("light-toggle-status")
                        .value("Custom clicked")
                        .await?;
                    ui.move_mouse((1020.0, 820.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-toggles-updated{suffix}.png"))?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(TogglesApp { window }).run(())
}
