//! Actual-window wheel input and presented scroll offsets.
use gfx_ui_shadcn::gfx_ui::{automation::UiAutomation, lib::tokio::time::sleep};
use std::time::{Duration, Instant};

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_CAPTURE_ATTACHMENT_WHEEL").is_some()
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    for name in ["single", "small", "burst", "edge", "reflow"] {
        ui.invoke_command("attachment.reset").await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let bounds = snapshot
            .unique_node_by_automation_id("group")
            .ok_or_else(|| anyhow::anyhow!("Missing Attachment group"))?
            .bounds;
        ui.move_mouse((bounds.x + 40., bounds.y + 14.)).await?;
        ui.scroll(1000. / 40., 0.).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;

        let started = Instant::now();
        let mut offsets = Vec::new();
        match name {
            "burst" => {
                ui.scroll(-70. / 40., 0.).await?;
                sample_until(&ui, &mut offsets, |x, _| (53. ..=64.).contains(&x)).await?;
                ui.scroll(-70. / 40., 0.).await?;
                sample_until(&ui, &mut offsets, |x, _| (100. ..=115.).contains(&x)).await?;
                ui.scroll(-70. / 40., 0.).await?;
            }
            "single" => ui.scroll(-230. / 40., 0.).await?,
            "small" => ui.scroll(-9. / 40., 0.).await?,
            "edge" => ui.scroll(-600. / 40., 0.).await?,
            "reflow" => {
                ui.scroll(-230. / 40., 0.).await?;
                sample_until(&ui, &mut offsets, |x, _| (231. ..=248.).contains(&x)).await?;
                ui.invoke_command("attachment.resize").await?;
            }
            _ => unreachable!(),
        }
        sample_until(&ui, &mut offsets, |_, idle| idle).await?;
        let first = offsets[0];
        let last = *offsets.last().unwrap();
        let passes_between = |start, end| offsets.iter().any(|x| *x > start && *x < end);
        let valid = match name {
            "single" => {
                (229. ..250.).contains(&first)
                    && last == 272.
                    && passes_between(237., 265.)
                    && offsets.windows(2).all(|v| v[1] >= v[0])
            }
            "small" => {
                first > 5.
                    && first <= 9.01
                    && last == 0.
                    && passes_between(1., 6.)
                    && offsets.windows(2).all(|v| v[1] <= v[0])
            }
            "burst" => last == 272. && passes_between(50., 64.) && passes_between(191., 259.),
            "edge" => offsets == [476.],
            "reflow" => last == 188. && offsets.contains(&224.),
            _ => unreachable!(),
        };
        anyhow::ensure!(valid, "{name} wheel offsets: {offsets:?}");
        println!(
            "{name}: {:?} in {} ms",
            offsets,
            started.elapsed().as_millis()
        );
    }
    Ok(())
}

async fn sample_until(
    ui: &UiAutomation,
    offsets: &mut Vec<f32>,
    done: impl Fn(f32, bool) -> bool,
) -> anyhow::Result<()> {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        let snapshot = ui.semantics_snapshot().await?;
        let left = |id| {
            snapshot
                .unique_node_by_automation_id(id)
                .map(|node| node.bounds.x)
                .ok_or_else(|| anyhow::anyhow!("Missing wheel geometry for {id}"))
        };
        let offset = left("group")? - left("group-one")?;
        if offsets
            .last()
            .is_none_or(|last| (last - offset).abs() >= 0.01)
        {
            offsets.push(offset);
        }
        if done(offset, snapshot.idle) {
            return Ok(());
        }
        anyhow::ensure!(
            Instant::now() < deadline,
            "Wheel did not meet timing gate {offsets:?}"
        );
        sleep(Duration::from_millis(4)).await;
    }
}
