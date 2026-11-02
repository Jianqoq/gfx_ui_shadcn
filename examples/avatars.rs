//! Native window geometry and real decoded-image/blend paint acceptance for all six Avatar parts.
#[path = "support/capture.rs"]
mod capture;
#[path = "support/avatar_fixture.rs"]
mod fixture;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::time::Duration;
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        fixture::populate(
            &mut self.root,
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        )?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Avatar".into(),
        width: 1040,
        height: 1000,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            "vega"
        } else {
            "nova"
        };
        std::fs::create_dir_all("artifacts")?;
        let scenario = gfx_ui::automation::AutomationScenario::new("native-avatars").step(
            "source geometry, image fallback and passive semantics",
            move |ui| async move {
                ui.wait_for_id("light-portrait-image").visible().await?;
                ui.move_mouse((1000.0, 950.0)).await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                for mode in ["light", "dark"] {
                    let get = |suffix: &str| {
                        snapshot.nodes.iter().find(|n| {
                            n.automation_id.as_deref() == Some(format!("{mode}-{suffix}").as_str())
                        })
                    };
                    assert_eq!(get("default").unwrap().bounds.width, 32.0);
                    assert_eq!(get("small").unwrap().bounds.width, 24.0);
                    assert_eq!(get("large").unwrap().bounds.width, 40.0);
                    assert!(get("portrait-fallback").is_none());
                    assert!(get("missing-fallback").is_some());
                    assert_eq!(get("group-mixed-count").unwrap().bounds.width, 24.0);
                    assert_eq!(get("group-hidden-count").unwrap().bounds.width, 24.0);
                }
                assert!(snapshot.nodes.iter().all(|n| !n.focusable && !n.invokable));
                std::fs::write(
                    format!("artifacts/native-avatars-{style}.json"),
                    serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                )?;
                ui.screenshot_full()
                    .await?
                    .save(format!("artifacts/native-avatars-{style}.png"))?;
                Ok(())
            },
        );
        window = window.spawn_automation_test(1, scenario);
    }
    AppRunner::new(Demo { window }).run(())
}
