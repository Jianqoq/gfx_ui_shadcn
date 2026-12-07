use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationBounds,
};
use serde_json::{Map, Value, json};
use std::time::Duration;

const IDLE: Duration = Duration::from_secs(3);

fn bounds(rect: AutomationBounds) -> Value {
    json!({"x": rect.x, "y": rect.y, "width": rect.width, "height": rect.height})
}

struct Scrollport<'a> {
    ui: &'a UiAutomation,
    name: String,
    outer: AutomationBounds,
    grid: AutomationBounds,
}

impl Scrollport<'_> {
    async fn offset(&self) -> anyhow::Result<[f32; 2]> {
        self.ui.wait_until_idle(IDLE).await?;
        let node = self.ui.find_by_id(&format!("{}-table", self.name)).await?;
        let current = node.snapshot().await?.bounds;
        Ok([self.grid.x - current.x, self.grid.y - current.y])
    }

    async fn record(&self, trace: &mut Map<String, Value>, name: &str) -> anyhow::Result<()> {
        let offset = self.offset().await?;
        self.ui
            .wait_for_id(format!("{}-viewport", self.name))
            .focused(true)
            .await?;
        trace.insert(name.to_owned(), json!({"offset": offset, "focused": true}));
        Ok(())
    }

    async fn key(&self, key: NamedKey) -> anyhow::Result<()> {
        self.ui.press_key(Key::Named(key)).await?;
        Ok(())
    }

    async fn drive(&self, rtl: bool) -> anyhow::Result<Map<String, Value>> {
        self.ui
            .find_by_id(&format!("{}-viewport", self.name))
            .await?
            .focus()
            .await?;
        let mut trace = Map::new();
        for (name, key) in [
            ("ArrowDown", NamedKey::ArrowDown),
            ("PageDown", NamedKey::PageDown),
            ("End", NamedKey::End),
            ("PageUp", NamedKey::PageUp),
            ("Home", NamedKey::Home),
        ] {
            self.key(key).await?;
            self.record(&mut trace, name).await?;
        }
        let rect = self.outer;
        let rail_x = rect.x + if rtl { 7.5 } else { rect.width - 7.5 };
        for (name, y) in [("arrow-click", rect.height - 22.5), ("arrow-reset", 7.5)] {
            self.ui
                .click((rail_x, rect.y + y), MouseButton::Left)
                .await?;
            self.record(&mut trace, name).await?;
        }
        self.ui
            .drag((rail_x, rect.y + 22.0), (rail_x, rect.y + 34.0), 9)
            .await?;
        self.record(&mut trace, "thumb-drag").await?;
        self.key(NamedKey::Home).await?;
        self.record(&mut trace, "reset-after-drag").await?;
        self.ui.move_mouse((rect.x + 50.0, rect.y + 24.0)).await?;
        self.ui.scroll(0.0, -1.0).await?;
        self.record(&mut trace, "vertical-wheel").await?;
        self.ui.scroll(if rtl { 1.0 } else { -1.0 }, 0.0).await?;
        self.record(&mut trace, "horizontal-wheel").await?;
        Ok(trace)
    }
}

pub async fn run(ui: &UiAutomation, style: &str) -> anyhow::Result<()> {
    ui.wait_for_id("dark-dual-rtl-table").visible().await?;
    ui.move_mouse((1000.0, 1050.0)).await?;
    ui.wait_until_idle(IDLE).await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-table-dual-scroll-{style}.png"))?;
    let mut modes = Map::new();
    for mode in ["light", "dark"] {
        let mut cases = Map::new();
        for kind in ["vertical-only", "coupled-gutters", "dual-ltr", "dual-rtl"] {
            let name = format!("{mode}-{kind}");
            let outer = ui
                .find_by_id(&format!("{name}-viewport"))
                .await?
                .snapshot()
                .await?
                .bounds;
            let grid = ui
                .find_by_id(&format!("{name}-table"))
                .await?
                .snapshot()
                .await?
                .bounds;
            let port = Scrollport {
                ui,
                name,
                outer,
                grid,
            };
            let rtl = kind == "dual-rtl";
            let sign = if rtl { 1.0 } else { -1.0 };
            ui.move_mouse((outer.x + 50.0, outer.y + 2.0)).await?;
            ui.scroll(sign * 100.0, -100.0).await?;
            let [x, y] = port.offset().await?;
            ui.scroll(-sign * 100.0, 100.0).await?;
            anyhow::ensure!(
                port.offset().await? == [0.0, 0.0],
                "scrollport did not reset for {}",
                port.name
            );
            let trace = if kind.starts_with("dual") {
                port.drive(rtl).await?
            } else {
                Map::new()
            };
            cases.insert(kind.to_owned(), json!({
                "outer": bounds(outer),
                "grid": bounds(AutomationBounds { x: grid.x - outer.x, y: grid.y - outer.y, ..grid }),
                "client": [grid.width - x.abs(), grid.height - y],
                "range": [x.abs(), y],
                "trace": trace,
            }));
        }
        modes.insert(mode.to_owned(), Value::Object(cases));
    }
    std::fs::write(
        format!("artifacts/native-table-dual-scroll-{style}.json"),
        serde_json::to_string_pretty(&modes)?,
    )?;
    Ok(())
}
