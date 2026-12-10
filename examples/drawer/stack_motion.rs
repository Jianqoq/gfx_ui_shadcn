//! Compare a mounted DX12 popup's rendered bounds to the pinned browser's stack transition.
use super::{Case, capture};
use gfx_ui_shadcn::{
    drawer::DrawerContext,
    gfx_ui::{
        Color,
        automation::{Screenshot, UiAutomation},
        build::{BuildContext, Widget},
        command::Command,
        elements::{GeometryHandle, Rect},
        ids::ElementId,
        input::NamedKey,
        layout::LayoutTree,
        motion::binding::BindingId,
    },
};
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

const TIMES: [u64; 5] = [0, 45_000, 112_500, 225_000, 450_000];
const REAR: [u8; 3] = [220, 140, 64];
const HANDLE: [u8; 3] = [60, 220, 120];
const FRONT: [u8; 3] = [70, 120, 245];

pub(super) fn capture_paint() -> bool {
    std::env::var_os("SHADCN_DRAWER_STACK_PAINT").is_some()
}

fn rgb([r, g, b]: [u8; 3]) -> Color {
    Color::rgba(r, g, b, 1.0)
}

pub(super) fn set_panel_color(panel: &mut Rect, nested: bool) {
    panel.color(rgb(if nested { FRONT } else { REAR }));
}

pub(super) fn enabled(case: &Case) -> bool {
    case.scene == "nested"
        && case.motion
        && std::env::var_os("SHADCN_DRAWER_STACK_MOTION").is_some()
}

#[derive(Clone, Default)]
pub(super) struct Sampler {
    tracks: Rc<RefCell<Vec<BindingId>>>,
    front: Rc<Cell<Option<ElementId>>>,
    rear: Rc<RefCell<Option<GeometryHandle>>>,
    handle: Rc<RefCell<Option<GeometryHandle>>>,
}

impl Sampler {
    pub(super) fn observe_front(&self, front: ElementId) {
        self.front.set(Some(front));
    }

    pub(super) fn observe(&self, rear: &mut Rect, ctx: &mut BuildContext) -> anyhow::Result<()> {
        self.rear.replace(Some(rear.geometry_handle(ctx)?));
        Ok(())
    }

    pub(super) fn observe_handle(
        &self,
        handle: &mut Rect,
        ctx: &mut BuildContext,
    ) -> anyhow::Result<()> {
        handle.color(rgb(HANDLE)).opacity(1.0);
        self.handle.replace(Some(handle.geometry_handle(ctx)?));
        Ok(())
    }

    pub(super) fn painted_rear(&self, tree: &LayoutTree) -> anyhow::Result<Value> {
        let rear = self.rear.borrow();
        let handle = rear
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Missing rear Drawer geometry handle"))?;
        let geometry = handle
            .snapshot(tree)?
            .ok_or_else(|| anyhow::anyhow!("Rear Drawer geometry did not settle"))?;
        let bounds = geometry.transform.transform_rect_bbox(geometry.border_box);
        let mut result =
            json!({"y": bounds.y0, "width": bounds.width(), "height": bounds.height()});
        if let Some(handle) = self.handle.borrow().as_ref() {
            let geometry = handle
                .snapshot(tree)?
                .ok_or_else(|| anyhow::anyhow!("Rear Drawer handle geometry did not settle"))?;
            let center = geometry
                .transform
                .transform_rect_bbox(geometry.border_box)
                .center();
            result["handle"] = json!([center.x, center.y]);
        }
        Ok(result)
    }

    pub(super) fn install(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        rear: &DrawerContext,
    ) -> anyhow::Result<()> {
        for micros in TIMES {
            let (rear, sampler) = (rear.clone(), self.clone());
            ctx.register_command(
                owner,
                &Command::new(
                    format!("drawer.stack.seek.{micros}"),
                    "Sample Drawer stack",
                    move |event| {
                        let popup = rear
                            .popup_id()
                            .ok_or_else(|| anyhow::anyhow!("Missing rear Drawer"))?;
                        let ctx = event.build_context()?;
                        let manager = ctx.motion_manager;
                        if micros == 0 {
                            manager.update_animations()?;
                            let owned = manager.get_component_animations(&popup);
                            let mut running: Vec<_> = owned
                                .iter()
                                .copied()
                                .filter(|id| {
                                    let binding = manager.get(*id).unwrap();
                                    binding.is_running()
                                        && binding.duration == Duration::from_micros(TIMES[4])
                                })
                                .collect();
                            if running.len() != 2 {
                                let tracks: Vec<_> = owned
                                    .iter()
                                    .map(|&id| {
                                        let track = manager.get(id).unwrap();
                                        (id, track.state(), track.duration)
                                    })
                                    .collect();
                                anyhow::bail!(
                                    "Expected geometry and brightness stack transitions: {tracks:?}"
                                );
                            }
                            if capture_paint() {
                                let front = sampler
                                    .front
                                    .get()
                                    .ok_or_else(|| anyhow::anyhow!("Missing front Drawer owner"))?;
                                // The front portal also advances in the pixel capture. Otherwise its
                                // wall-clock position can cover the rear probe during the exit.
                                let front_track = manager
                                    .get_component_animations(&front)
                                    .into_iter()
                                    .find(|id| manager.get(*id).unwrap().is_running())
                                    .ok_or_else(|| {
                                        anyhow::anyhow!("Missing front Drawer transition")
                                    })?;
                                running.push(front_track);
                            }
                            for &id in &running {
                                manager.pause_animation(id);
                            }
                            sampler.tracks.replace(running);
                        }
                        let active = sampler.tracks.borrow();
                        anyhow::ensure!(!active.is_empty(), "Start a Drawer stack capture first");
                        for &id in active.iter() {
                            let mut binding = manager.get_mut(id).unwrap();
                            let time = Duration::from_micros(micros).min(binding.duration);
                            binding.seek(time);
                        }
                        if micros == TIMES[4] {
                            for &id in active.iter() {
                                manager.resume_animation(id);
                            }
                        }
                        manager.update_animations()?;
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

pub(super) async fn capture(ui: UiAutomation, case: &Case) -> anyhow::Result<()> {
    let paint = capture_paint();
    let reference: Value = serde_json::from_str(if paint {
        include_str!("../../docs/screenshots/drawer-stack-paint-browser.json")
    } else {
        include_str!("../../docs/screenshots/drawer-stack-motion-browser.json")
    })?;
    let style = format!("{:?}", case.style).to_ascii_lowercase();
    let mode = format!("{:?}", case.mode).to_ascii_lowercase();
    let expected = reference["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|value| value["style"] == style && value["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing browser reference for {style}/{mode}"))?;

    ui.wait_for_id("trigger").visible().await?;
    capture::click(&ui, "trigger").await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let mut report = serde_json::Map::new();
    for phase in ["open", "close"] {
        if phase == "open" {
            capture::click(&ui, "nested-trigger").await?;
        } else {
            capture::key(&ui, NamedKey::Escape).await?;
        }
        ui.render_frame().await?;
        ui.render_frame().await?;
        let mut samples = Vec::new();
        for (micros, frame) in TIMES
            .into_iter()
            .zip(expected[phase]["frames"].as_array().unwrap())
        {
            ui.invoke_command(format!("drawer.stack.seek.{micros}"))
                .await?;
            ui.render_frame().await?;
            let native = capture::read(&ui).await?;
            let bounds = &native["paintedRear"];
            let (y, width, paint_height) = (
                bounds["y"].as_f64().unwrap(),
                bounds["width"].as_f64().unwrap(),
                bounds["height"].as_f64().unwrap(),
            );
            let height = native["boxes"]["popup"]["height"].as_f64().unwrap();
            let front_present = native["boxes"]["nested-popup"].is_object();
            if phase == "close" && micros == 0 {
                anyhow::ensure!(
                    front_present,
                    "The child's exit must overlap the rear transition"
                );
            }
            for (field, actual, expected) in [
                ("height", height, frame["height"].as_f64().unwrap()),
                ("y", y, frame["y"].as_f64().unwrap()),
                (
                    "paintHeight",
                    paint_height,
                    frame["paintHeight"].as_f64().unwrap(),
                ),
                (
                    "paintWidth",
                    width,
                    880.0 * frame["scale"].as_f64().unwrap(),
                ),
            ] {
                anyhow::ensure!(
                    (actual - expected).abs() <= 0.035,
                    "{style}/{mode} {phase} {micros} µs {field}: {actual} != {expected}"
                );
            }
            let mut result = json!({"ms": frame["ms"], "height": height, "y": y,
                "paintHeight": paint_height, "paintWidth": width, "frontPresent": front_present});
            if paint {
                let [handle_x, handle_y]: [f64; 2] =
                    serde_json::from_value(bounds["handle"].clone())?;
                let screenshot = ui.screenshot_full().await?;
                result["paint"] = json!({
                    "rear": compare_pixel(&screenshot, (120.0, y + 6.0), &frame["paint"]["rear"], &format!("{style}/{mode} {phase} {micros} µs rear"))?,
                    "handle": compare_pixel(&screenshot, (handle_x, handle_y), &frame["paint"]["handle"], &format!("{style}/{mode} {phase} {micros} µs handle"))?,
                });
            }
            samples.push(result);
        }
        report.insert(phase.into(), json!(samples));
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        if phase == "open" && paint {
            let screenshot = ui.screenshot_full().await?;
            let front = compare_pixel(
                &screenshot,
                (660.0, 500.0),
                &expected["frontPaint"],
                "front Drawer portal",
            )?;
            report.insert("frontPaint".into(), json!(front));
        }
    }
    let kind = if paint { "paint" } else { "motion" };
    std::fs::write(
        format!("artifacts/native-drawer-stack-{kind}-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!("Matched 10 rendered Drawer stack states for {style}/{mode}");
    Ok(())
}

fn compare_pixel(
    image: &Screenshot,
    (x, y): (f64, f64),
    expected: &Value,
    label: &str,
) -> anyhow::Result<[u8; 3]> {
    let scale = f64::from(image.width()) / 880.0;
    let (column, row) = ((x * scale) as usize, (y * scale) as usize);
    let index = (row * image.width() as usize + column) * 4;
    let actual: [u8; 3] = image.rgba8()[index..index + 3].try_into().unwrap();
    let expected: [u8; 3] = serde_json::from_value(expected.clone())?;
    anyhow::ensure!(
        actual
            .into_iter()
            .zip(expected)
            .all(|(actual, expected)| actual.abs_diff(expected) <= 1),
        "{label} at ({column}, {row}): {actual:?} != {expected:?}"
    );
    Ok(actual)
}
