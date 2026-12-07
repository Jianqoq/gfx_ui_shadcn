use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    semantics::AutomationBounds,
};
use serde_json::{Value, json};
use std::time::Duration;

fn bounds(boxes: AutomationBounds) -> Value {
    json!({ "x": boxes.x, "y": boxes.y, "width": boxes.width, "height": boxes.height })
}

struct Scrollport<'a> {
    ui: &'a UiAutomation,
    name: String,
    x: f32,
    y: f32,
    origin: f32,
}

impl Scrollport<'_> {
    async fn record(&self, steps: &mut Vec<Value>, name: &str, target: f32) -> anyhow::Result<()> {
        self.ui
            .wait_for_id(format!("{}-viewport", self.name))
            .focused(true)
            .await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let table = self
            .ui
            .find_by_id(&format!("{}-table", self.name))
            .await?
            .snapshot()
            .await?;
        let offset = self.origin - table.bounds.x;
        anyhow::ensure!(
            (offset - target).abs() <= 1.0,
            "{} {name}: measured {offset}, expected {target}",
            self.name
        );
        steps.push(json!({ "name": name, "offset": offset }));
        Ok(())
    }

    async fn click(&self, x: f32) -> anyhow::Result<()> {
        self.ui
            .click((self.x + x, self.y), MouseButton::Left)
            .await?;
        Ok(())
    }

    async fn drag(&self, start: f32, end: f32) -> anyhow::Result<()> {
        self.ui
            .drag((self.x + start, self.y), (self.x + end, self.y), 9)
            .await?;
        Ok(())
    }
}

pub async fn run(ui: &UiAutomation, style: &str) -> anyhow::Result<()> {
    ui.wait_for_id("dark-keyboard-controls-body-cell-0-4-control")
        .visible()
        .await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-table-scrollbar-{style}.png"))?;
    let mut modes = serde_json::Map::new();
    for mode in ["light", "dark"] {
        let mut boxes = serde_json::Map::new();
        let mut ports = Vec::new();
        for kind in ["passive", "rtl", "controls", "fit"] {
            let name = format!("{mode}-keyboard-{kind}");
            let clip = ui
                .find_by_id(&format!("{name}-viewport"))
                .await?
                .snapshot()
                .await?
                .bounds;
            let table = ui
                .find_by_id(&format!("{name}-table"))
                .await?
                .snapshot()
                .await?
                .bounds;
            let gutter = clip.height - table.height;
            let expected = if kind == "fit" { 0.0 } else { 15.0 };
            anyhow::ensure!(
                (gutter - expected).abs() < 0.05,
                "{name}: gutter {gutter}, expected {expected}"
            );
            boxes.insert(
                kind.to_owned(),
                json!({ "clip": bounds(clip), "table": bounds(table), "gutter": gutter }),
            );
            ports.push(Scrollport {
                ui,
                name,
                x: clip.x,
                y: clip.y + clip.height - 7.5,
                origin: table.x,
            });
        }
        let mut steps = Vec::new();
        let passive = &ports[0];
        ui.find_by_id(&format!("{mode}-keyboard-before"))
            .await?
            .focus()
            .await?;
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        passive.record(&mut steps, "passive-tab", 0.0).await?;
        ui.move_mouse((passive.x + 41.0, passive.y)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-table-scrollbar-{style}-{mode}-hover.png"
        ))?;
        passive.drag(41.0, 95.0).await?;
        passive.record(&mut steps, "thumb-drag", 158.0).await?;
        passive.click(172.0).await?;
        passive.record(&mut steps, "right-button", 198.0).await?;
        passive.click(8.0).await?;
        passive.record(&mut steps, "left-button", 158.0).await?;
        passive.click(30.0).await?;
        passive.record(&mut steps, "track-page", 1.0).await?;
        ui.move_mouse((passive.x + 174.0, passive.y)).await?;
        ui.scroll(-1.0, 0.0).await?;
        passive.record(&mut steps, "wheel-on-rail", 41.0).await?;
        ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
        passive
            .record(&mut steps, "keyboard-after-pointer", 81.0)
            .await?;
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        let rtl = &ports[1];
        rtl.record(&mut steps, "rtl-tab", 0.0).await?;
        rtl.drag(138.0, 84.0).await?;
        rtl.record(&mut steps, "rtl-thumb-drag", -158.0).await?;
        rtl.click(172.0).await?;
        rtl.record(&mut steps, "rtl-right-button", -118.0).await?;
        modes.insert(mode.to_owned(), json!({ "boxes": boxes, "trace": steps }));
    }
    std::fs::write(
        format!("artifacts/native-table-scrollbar-{style}.json"),
        serde_json::to_string_pretty(&modes)?,
    )?;
    Ok(())
}
