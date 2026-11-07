//! A plain Button and a Button configured with an application-owned style.
use gfx_ui_shadcn::{
    button::{
        Button, ButtonEvents, ButtonLayout, ButtonProps, ButtonSize, ButtonStyle,
        ButtonVisualState, ControlColors,
    },
    gfx_ui::{
        Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, Screenshot, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue},
        var::{Dependency, State, StateCell},
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::{cell::Cell, time::Duration};

const WIDTH: u32 = 340;

struct RunButtonStyle {
    hover: StateCell<Color>,
    scale: StateCell<f32>,
}
impl ButtonStyle for RunButtonStyle {
    fn metrics_dependencies(&self) -> Vec<Dependency> {
        vec![self.scale.dependency()]
    }

    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.hover.dependency()]
    }

    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        if state.disabled {
            base.background = Color::rgba(208, 32, 128, 1.0);
        } else if state.pressed {
            base.background = Color::rgba(29, 78, 216, 1.0);
        } else if state.hovered {
            base.background = self.hover.get_val();
        }
        if state.focus_visible {
            base.ring = Color::rgba(0, 142, 88, 1.0);
        }
        base
    }

    fn metrics(&self, _: ButtonSize, mut base: ButtonLayout) -> ButtonLayout {
        let scale = self.scale.get_val();
        base.height = 40.0 * scale;
        base.padding_left = 18.0 * scale;
        base.padding_right = 18.0 * scale;
        base.radius = 6.0 * scale;
        base.font *= scale;
        base.line *= scale;
        base.icon *= scale;
        base.gap *= scale;
        base
    }
}

#[component(hierarchy:root {run density toggle})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    run: Button,
    #[child]
    density: Button,
    #[child]
    toggle: Button,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::default();
        let activations = State::new("0".to_owned());
        let count = Cell::new(0);
        let changed = activations.clone();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(Color::WHITE)
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .automation_id("demo")
            .semantic_value(&activations);
        let disabled = StateCell::new(false);
        let hover = StateCell::new(Color::rgb(37, 99, 235));
        let scale = StateCell::new(1.0);
        let density = scale.clone();
        ctx.register_command(
            self.root.id(),
            &Command::new("button.density", "Increase density scale", move |_| {
                density.set_if_changed(1.2);
                Ok(())
            }),
        )?;
        let color = hover.clone();
        ctx.register_command(
            self.root.id(),
            &Command::new("button.recolor", "Change hover color", move |_| {
                color.set_if_changed(Color::rgb(0, 142, 88));
                Ok(())
            }),
        )?;
        self.run.configure_with_style(
            ctx,
            &theme,
            ButtonProps {
                label: "Run backtest",
                disabled: Some(&disabled),
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                count.set(count.get() + 1);
                changed.set(count.get().to_string());
                Ok(())
            }),
            RunButtonStyle {
                hover,
                scale: scale.clone(),
            },
        )?;
        self.run.automation_id("run");
        self.density.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle density",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                scale.set(if scale.get_val() > 1.0 { 1.0 } else { 1.2 });
                Ok(())
            }),
        )?;
        self.density.automation_id("density");
        let toggle = disabled.clone();
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle disabled",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                toggle.set(!toggle.get_val());
                Ok(())
            }),
        )?;
        self.toggle.automation_id("toggle");
        Ok(())
    }
}

fn pixel(frame: &Screenshot, x: f32, y: f32) -> [u8; 3] {
    let scale = frame.width() as f32 / WIDTH as f32;
    let x = (x * scale).floor() as usize;
    let y = (y * scale).floor() as usize;
    frame.rgba8()[(y * frame.width() as usize + x) * 4..][..3]
        .try_into()
        .unwrap()
}

async fn capture(
    ui: &UiAutomation,
    phase: &str,
    bounds: AutomationBounds,
) -> anyhow::Result<[u8; 3]> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let image = ui.screenshot_full().await?;
    image.save(format!("artifacts/native-button-style-{phase}.png"))?;
    Ok(pixel(&image, bounds.x + bounds.width / 2.0, bounds.y + 4.0))
}

async fn verify(ui: UiAutomation) -> anyhow::Result<()> {
    let run = ui.wait_for_id("run").visible().await?;
    let idle = run.snapshot().await?.bounds;
    anyhow::ensure!(idle.height == 40.0);
    anyhow::ensure!(capture(&ui, "idle", idle).await? == [23, 23, 23]);
    ui.move_mouse(idle.center().unwrap()).await?;
    anyhow::ensure!(capture(&ui, "hover", idle).await? == [37, 99, 235]);
    anyhow::ensure!(run.snapshot().await?.bounds == idle, "Hover changed layout");
    ui.invoke_command("button.recolor").await?;
    anyhow::ensure!(capture(&ui, "hover-recolor", idle).await? == [0, 142, 88]);
    anyhow::ensure!(
        run.snapshot().await?.bounds == idle,
        "Live recoloring changed layout"
    );
    ui.mouse_down(MouseButton::Left).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let pressed = run.snapshot().await?.bounds;
    anyhow::ensure!(pressed.y == idle.y + 1.0 && pressed.width == idle.width);
    anyhow::ensure!(capture(&ui, "pressed", pressed).await? == [29, 78, 216]);
    ui.mouse_up(MouseButton::Left).await?;
    ui.move_mouse((310.0, 145.0)).await?;
    // A Tab round trip sets visible keyboard focus on the retained button.
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(gfx_ui_shadcn::gfx_ui::input::ModifiersState::SHIFT)
        .await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.set_modifiers(Default::default()).await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    anyhow::ensure!(run.snapshot().await?.focused);
    let image = ui.screenshot_full().await?;
    image.save("artifacts/native-button-style-focus.png")?;
    anyhow::ensure!(pixel(&image, idle.x + idle.width / 2.0, idle.y - 1.5) == [0, 142, 88]);
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    let owner = run.snapshot().await?.id;
    ui.invoke_command("button.density").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let resized = run.snapshot().await?;
    anyhow::ensure!(resized.id == owner && resized.focused);
    anyhow::ensure!(resized.bounds.height == 48.0);
    capture(&ui, "roomy", resized.bounds).await?;
    ui.find_by_id("density").await?.click().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    anyhow::ensure!(run.snapshot().await?.id == owner && run.snapshot().await?.bounds == idle);
    ui.find_by_id("toggle").await?.click().await?;
    let disabled = capture(&ui, "disabled", idle).await?;
    anyhow::ensure!(
        disabled[0] > disabled[2] && disabled[2] > disabled[1],
        "Disabled override did not reach the painted surface"
    );
    anyhow::ensure!(run.snapshot().await?.disabled);
    ui.click(idle.center().unwrap(), MouseButton::Left).await?;
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        snapshot
            .unique_node_by_automation_id("demo")
            .and_then(|node| node.value.as_ref())
            == Some(&AutomationValue::Text("2".to_owned())),
        "Custom styling changed pointer, keyboard or disabled activation"
    );
    println!(
        "Button style verified paint, live geometry, retained focus, pointer/keyboard activation and disabled."
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Custom Button style".into(),
        width: WIDTH,
        height: 236,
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
            AutomationScenario::new("native-button-style").step("Paint and native input", verify),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
