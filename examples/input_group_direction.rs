//! Replays the retained Input Group direction and focus cases in a real Windows window.
#[path = "../tests/support/input_group_direction.rs"]
mod support;

use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        input::{Key, MouseButton, NamedKey},
        macros::{app, component},
        semantics::AutomationValue,
        var::StateCell,
    },
    layout_direction::LayoutDirection,
    theme::{FONT_FAMILY, FONT_INTER},
};
use serde_json::Value;
use support::{GroupScene, PARTS, check_layout, reference};

const OUTPUT: &str = "artifacts/input-group-direction";

#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: GroupScene,
}

impl WidgetInit for Scene {
    type Args<'a> = Value;

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, profile: Value) -> anyhow::Result<()> {
        let direction = StateCell::new(LayoutDirection::Ltr);
        self.root.configure_view(ctx, &profile, &direction)?;
        let rtl = direction.clone();
        let switch = Command::new("group.rtl", "RTL", move |_| {
            rtl.set(LayoutDirection::Rtl);
            Ok(())
        });
        let restore = Command::new("group.ltr", "LTR", move |_| {
            direction.set(LayoutDirection::Ltr);
            Ok(())
        });
        let owner = self.id();
        self.root.layout.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            ctx.register_command(owner, &switch)?;
            ctx.register_command(owner, &restore)?;
            Ok(())
        });
        Ok(())
    }
}

async fn replay(ui: UiAutomation, profile: Value) -> anyhow::Result<()> {
    let style = profile["style"].as_str().unwrap();
    let mode = profile["mode"].as_str().unwrap();
    ui.wait_for_id("query").visible().await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    let mut ids = None;
    for expected in profile["states"].as_array().unwrap() {
        let phase = expected["phase"].as_str().unwrap();
        match phase {
            "mirrored" => ui.invoke_command("group.rtl").await?,
            "restored" => ui.invoke_command("group.ltr").await?,
            _ => {}
        }
        let snapshot = ui.semantics_snapshot().await?;
        check_layout(&snapshot, expected)?;
        let current = PARTS.map(|name| snapshot.unique_node_by_automation_id(name).unwrap().id);
        anyhow::ensure!(
            *ids.get_or_insert(current) == current,
            "Direction remounted a part"
        );
        let focused = expected["focused"].as_str().unwrap();
        anyhow::ensure!(
            snapshot
                .unique_node_by_automation_id(focused)
                .unwrap()
                .focused,
            "{phase} lost focus on {focused}"
        );
        ui.screenshot_full()
            .await?
            .save(format!("{OUTPUT}/native-{style}-{mode}-{phase}.png"))?;
    }
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    anyhow::ensure!(
        ui.find_by_id("action").await?.snapshot().await?.focused,
        "Tab must follow the original source order"
    );
    let swatch = ui.find_by_id("first").await?.snapshot().await?.bounds;
    ui.click(
        (swatch.x + swatch.width / 2., swatch.y + swatch.height / 2.),
        MouseButton::Left,
    )
    .await?;
    anyhow::ensure!(
        ui.find_by_id("query").await?.snapshot().await?.focused,
        "Clicking the prefix should focus the search field"
    );
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    let query = ui.find_by_id("query").await?.snapshot().await?;
    anyhow::ensure!(
        query.focused
            && matches!(query.value, Some(AutomationValue::Text(ref value)) if value.is_empty()),
        "Escape must clear the grouped search and retain its focus"
    );
    println!("Input Group direction matched Chromium for {style} {mode}");
    Ok(())
}

#[app(hierarchy:window,args:Value)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let index = std::env::var("SHADCN_INPUT_GROUP_DIRECTION_PROFILE")
        .unwrap_or_else(|_| "0".into())
        .parse::<usize>()?;
    let profile = reference()["profiles"]
        .get(index)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Unknown Input Group profile"))?;
    let test = profile.clone();
    std::fs::create_dir_all(OUTPUT)?;
    let window = Window::new(WindowConfig {
        title: "Native Input Group direction".into(),
        width: 900,
        height: 180,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("input-group-direction")
            .step("Replay Input Group direction", move |ui| {
                replay(ui, test.clone())
            }),
    );
    AppRunner::new(Demo { window }).run(profile)
}
