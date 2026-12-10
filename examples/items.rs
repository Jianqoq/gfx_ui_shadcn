//! Real native Item compositions compared with untouched pinned generated Item parts.
#[path = "support/item_acceptance.rs"]
mod acceptance;
#[path = "support/item_direction.rs"]
mod direction_evidence;
#[path = "support/item_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    data::DataAttributes,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::DynChildren,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: LayoutDirectionProvider<DataAttributes<DynChildren>>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad_left(px(24.))
            .pad_top(px(24.))
            .flex_direction(flex_column());
        self.root
            .root
            .root
            .surface_mut()
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        let command_owner = self.id();
        let capture_direction = std::env::var_os("SHADCN_ITEM_DIRECTION").is_some();
        let default = if capture_direction {
            "sections"
        } else {
            "default-default"
        };
        let name = std::env::var("SHADCN_ITEM").unwrap_or_else(|_| default.into());
        let spec = fixture::cases()
            .into_iter()
            .find(|case| case["name"] == name)
            .ok_or_else(|| anyhow::anyhow!("unknown Item case {name}"))?;
        if capture_direction {
            self.root.pad_right(px(24.));
            let direction = StateCell::new(LayoutDirection::Ltr);
            self.root.configure(ctx, &direction)?;
            for (name, value) in [
                ("items.rtl", LayoutDirection::Rtl),
                ("items.ltr", LayoutDirection::Ltr),
            ] {
                let direction = direction.clone();
                ctx.register_command(
                    command_owner,
                    &Command::new(name, name, move |_| {
                        direction.set(value);
                        Ok(())
                    }),
                )?;
            }
        }
        fixture::populate(&mut self.root.root.root, &theme, spec, command_owner)?;
        Ok(())
    }
}

async fn capture_direction(ui: UiAutomation) -> anyhow::Result<()> {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let name = std::env::var("SHADCN_ITEM").unwrap_or_else(|_| "sections".into());
    let reference = direction_evidence::reference();
    let profile = reference["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| {
            profile["style"] == style && profile["mode"] == mode && profile["name"] == name
        })
        .ok_or_else(|| anyhow::anyhow!("Unknown Item direction profile {style} {mode} {name}"))?;
    ui.wait_for_id("item").visible().await?;
    for expected in profile["states"].as_array().unwrap() {
        let phase = expected["phase"].as_str().unwrap();
        let target = expected["focused"].as_str().unwrap();
        match phase {
            "ltr" => ui.press_key(Key::Named(NamedKey::Tab)).await?,
            "rtl" => ui.invoke_command("items.rtl").await?,
            "keyboard" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            "pointer" => {
                let b = ui.find_by_id(target).await?.snapshot().await?.bounds;
                ui.click((b.x + b.width / 2., b.y + b.height / 2.), MouseButton::Left)
                    .await?;
            }
            "restored" => ui.invoke_command("items.ltr").await?,
            _ => anyhow::bail!("Unknown Item direction phase {phase}"),
        }
        let snapshot = ui.semantics_snapshot().await?;
        direction_evidence::check_layout(&snapshot, expected)?;
        anyhow::ensure!(
            snapshot
                .unique_node_by_automation_id(target)
                .unwrap()
                .focused,
            "{phase} lost focus on {target}"
        );
        let count = snapshot
            .unique_node_by_automation_id("item-state")
            .and_then(|node| node.value.as_ref());
        let activations = expected["activations"].to_string();
        anyhow::ensure!(
            matches!(count, Some(AutomationValue::Text(actual)) if *actual == activations),
            "{phase}: expected {activations} Item activations, found {count:?}"
        );
        if phase == "rtl" {
            ui.screenshot_full().await?.save(format!(
                "artifacts/item-direction/native-{style}-{mode}-{name}-rtl.png"
            ))?;
        }
    }
    println!("Item direction and activation matched Chromium for {style} {mode} {name}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Item".into(),
        width: 760,
        height: 540,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_ITEM_DIRECTION").is_some() {
        std::fs::create_dir_all("artifacts/item-direction")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("item-direction")
                .step("Replay Item writing direction", capture_direction),
        );
    } else if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(1, acceptance::scenario());
    }
    AppRunner::new(Demo { window }).run(())
}
