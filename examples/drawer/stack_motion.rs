//! Compare a mounted DX12 popup's rendered bounds to the pinned browser's stack transition.
use super::{Case, capture};
use gfx_ui_shadcn::{
    drawer::DrawerContext,
    gfx_ui::{
        automation::UiAutomation,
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

pub(super) fn enabled(case: &Case) -> bool {
    case.scene == "nested"
        && case.motion
        && std::env::var_os("SHADCN_DRAWER_STACK_MOTION").is_some()
}

#[derive(Clone, Default)]
pub(super) struct Sampler {
    track: Rc<Cell<Option<BindingId>>>,
    rear: Rc<RefCell<Option<GeometryHandle>>>,
}

impl Sampler {
    pub(super) fn observe(&self, rear: &mut Rect, ctx: &mut BuildContext) -> anyhow::Result<()> {
        self.rear.replace(Some(rear.geometry_handle(ctx)?));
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
        Ok(json!({"y": bounds.y0, "width": bounds.width(), "height": bounds.height()}))
    }

    pub(super) fn install(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        rear: &DrawerContext,
    ) -> anyhow::Result<()> {
        for micros in TIMES {
            let (rear, track) = (rear.clone(), self.track.clone());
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
                            let running: Vec<_> = owned
                                .iter()
                                .copied()
                                .filter(|id| {
                                    let binding = manager.get(*id).unwrap();
                                    binding.is_running()
                                        && binding.duration == Duration::from_micros(TIMES[4])
                                })
                                .collect();
                            let [id] = running.as_slice() else {
                                let tracks: Vec<_> = owned
                                    .iter()
                                    .map(|&id| {
                                        let track = manager.get(id).unwrap();
                                        (id, track.state(), track.duration)
                                    })
                                    .collect();
                                anyhow::bail!("Expected one running stack transition: {tracks:?}");
                            };
                            manager.pause_animation(*id);
                            track.set(Some(*id));
                        }
                        let id = track
                            .get()
                            .ok_or_else(|| anyhow::anyhow!("Start a Drawer stack capture first"))?;
                        manager
                            .get_mut(id)
                            .unwrap()
                            .seek(Duration::from_micros(micros));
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
    let reference: Value = serde_json::from_str(include_str!(
        "../../docs/screenshots/drawer-stack-motion-browser.json"
    ))?;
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
            samples.push(json!({"ms": frame["ms"], "height": height, "y": y,
                "paintHeight": paint_height, "paintWidth": width, "frontPresent": front_present}));
        }
        report.insert(phase.into(), json!(samples));
        ui.wait_until_idle(Duration::from_secs(4)).await?;
    }
    std::fs::write(
        format!("artifacts/native-drawer-stack-motion-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!("Matched 10 rendered Drawer stack states for {style}/{mode}");
    Ok(())
}
