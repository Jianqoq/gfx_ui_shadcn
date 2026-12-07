use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, MouseButton, NamedKey},
    lib::tokio::time::sleep,
    semantics::AutomationBounds,
};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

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
    async fn offset(&self) -> anyhow::Result<f32> {
        let table = self.ui.find_by_id(&format!("{}-table", self.name)).await?;
        Ok(self.origin - table.snapshot().await?.bounds.x)
    }

    async fn wait_past(&self, threshold: f32) -> anyhow::Result<f32> {
        let start = Instant::now();
        loop {
            let offset = self.offset().await?;
            if offset > threshold {
                return Ok(offset);
            }
            anyhow::ensure!(
                start.elapsed() < Duration::from_secs(3),
                "{}: held position {offset} never crossed {threshold}",
                self.name
            );
            sleep(Duration::from_millis(8)).await;
        }
    }

    async fn record(&self, steps: &mut Vec<Value>, name: &str, target: f32) -> anyhow::Result<()> {
        self.ui
            .wait_for_id(format!("{}-viewport", self.name))
            .focused(true)
            .await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let offset = self.offset().await?;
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

    async fn reset_with_wheel(&self) -> anyhow::Result<()> {
        self.ui.move_mouse((self.x + 40.0, self.y - 20.0)).await?;
        self.ui.scroll(100.0, 0.0).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        anyhow::ensure!(self.offset().await?.abs() < 0.01);
        Ok(())
    }

    async fn held_motion(&self) -> anyhow::Result<Value> {
        let end = (self.x + 172.0, self.y);
        let track = (self.x + 132.0, self.y);
        self.ui.mouse_down_at(end, MouseButton::Left).await?;
        let initial = self.wait_past(0.0).await?;
        anyhow::ensure!(initial <= 40.0, "initial step was skipped: {initial}");
        self.wait_past(90.0).await?;

        self.ui.move_mouse((end.0, end.1 + 26.0)).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let paused = self.offset().await?;
        anyhow::ensure!(
            paused < 360.0,
            "endpoint kept moving outside its bounds: {paused}"
        );
        sleep(Duration::from_millis(90)).await;
        anyhow::ensure!(self.offset().await? == paused);

        self.ui.move_mouse(end).await?;
        self.wait_past(paused + 50.0).await?;
        self.ui.mouse_up(MouseButton::Left).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let released = self.offset().await?;
        sleep(Duration::from_millis(90)).await;
        anyhow::ensure!(self.offset().await? == released);

        self.reset_with_wheel().await?;
        self.ui.mouse_down_at(track, MouseButton::Left).await?;
        self.wait_past(200.0).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let track_stop = self.offset().await?;
        anyhow::ensure!(
            (380.0..445.0).contains(&track_stop),
            "held track stopped at {track_stop}"
        );
        self.ui.mouse_up(MouseButton::Left).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        anyhow::ensure!(self.offset().await? == track_stop);

        self.reset_with_wheel().await?;
        self.click(172.0).await?;
        self.click(172.0).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let double_step = self.offset().await?;
        anyhow::ensure!(
            (double_step - 80.0).abs() < 0.01,
            "two clicks moved {double_step}"
        );
        Ok(json!({
            "initial": initial, "paused": paused, "released": released,
            "track_stop": track_stop, "double_step": double_step,
        }))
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
        ui.mouse_down_at((rtl.x + 8.0, rtl.y), MouseButton::Left)
            .await?;
        rtl.record(&mut steps, "rtl-hold-left-edge", -240.0).await?;
        ui.mouse_up(MouseButton::Left).await?;
        let hold = ports[2].held_motion().await?;
        ui.wait_for_id(format!("{}-viewport", rtl.name))
            .focused(true)
            .await?;
        modes.insert(
            mode.to_owned(),
            json!({ "boxes": boxes, "trace": steps, "hold": hold }),
        );
    }
    std::fs::write(
        format!("artifacts/native-table-scrollbar-{style}.json"),
        serde_json::to_string_pretty(&modes)?,
    )?;
    Ok(())
}
