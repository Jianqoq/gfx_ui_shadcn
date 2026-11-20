//! Actual-window acceptance for the image source lifecycle.
use gfx_ui_shadcn::gfx_ui::automation::{Screenshot, UiAutomation};
use std::{path::Path, time::Duration};

fn pixel(image: &Screenshot, x: u32, y: u32) -> [u8; 4] {
    let offset = (y * image.width() + x) as usize * 4;
    image.rgba8()[offset..offset + 4].try_into().unwrap()
}

fn sample(image: &Screenshot, phase: &str, expected: [u8; 4]) -> anyhow::Result<()> {
    for x in [1, 2, 3].map(|i| image.width() * i / 4) {
        for y in [1, 2, 3].map(|i| image.height() * i / 4) {
            let actual = pixel(image, x, y);
            anyhow::ensure!(
                actual == expected,
                "{phase} pixel at ({x}, {y}): expected {expected:?}, got {actual:?}"
            );
        }
    }
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = super::choice();
    let folder = Path::new("artifacts/attachment-image-lifecycle");
    std::fs::create_dir_all(folder)?;
    let id = "attachment-decoded-image";
    ui.wait_for_id(id).visible().await?;
    let initial = ui.semantics_snapshot().await?;
    let node = initial
        .unique_node_by_automation_id(id)
        .ok_or_else(|| anyhow::anyhow!("Missing image"))?;
    let expected_frame = (node.id, node.bounds);
    let b = node.bounds;
    let region = (
        b.x.round() as u32,
        b.y.round() as u32,
        b.width.round() as u32,
        b.height.round() as u32,
    );
    anyhow::ensure!(
        region.2 == 102 && region.3 == 102,
        "Image viewport: {region:?}"
    );
    let mut empty: Option<Screenshot> = None;
    let mut first: Option<Screenshot> = None;
    for (phase, command) in [
        ("first", None),
        ("blue", Some("landscape")),
        ("replacing", Some("loading")),
        ("green", Some("portrait")),
        ("failed", Some("failed")),
        ("retrying", Some("loading")),
    ] {
        if let Some(command) = command {
            ui.invoke_command(format!("attachment.image-{command}"))
                .await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let node = snapshot
            .unique_node_by_automation_id(id)
            .ok_or_else(|| anyhow::anyhow!("Missing accessible image"))?;
        anyhow::ensure!(
            (node.id, node.bounds) == expected_frame,
            "Image box changed during {phase}"
        );
        anyhow::ensure!(
            node.name.as_deref() == Some("Blue attachment"),
            "Image alt changed"
        );
        let image = ui.screenshot_logical(region).await?;
        image.save(folder.join(format!("{style}-{mode}-{phase}.png")))?;
        match phase {
            "first" => empty = Some(image),
            "blue" => {
                sample(&image, phase, [37, 99, 235, 255])?;
                first = Some(image);
            }
            "replacing" => anyhow::ensure!(
                image.rgba8() == first.as_ref().unwrap().rgba8(),
                "A pending replacement hid the old image"
            ),
            "green" => sample(&image, phase, [23, 134, 71, 255])?,
            "failed" => {
                let empty = empty.as_ref().unwrap();
                // The label can occupy the first rows. The area below it must
                // return to its initial background after the old image is cleared.
                let lower_half = (image.width() * (image.height() / 2) * 4) as usize;
                anyhow::ensure!(
                    image.rgba8()[lower_half..] == empty.rgba8()[lower_half..],
                    "Failure left old image paint below the fallback"
                );
                // The browser's fallback marker contains colored artwork. A theme-colored
                // outline can pass visibility checks while completely missing those pixels.
                let marker_size = image.width() * 16 / region.2;
                let marker_colors = (0..marker_size)
                    .flat_map(|y| (0..marker_size).map(move |x| (x, y)))
                    .filter(|&(x, y)| {
                        let [r, g, b, _] = pixel(&image, x, y);
                        r.abs_diff(g).max(g.abs_diff(b)).max(b.abs_diff(r)) > 48
                    })
                    .count();
                anyhow::ensure!(
                    marker_colors >= 12,
                    "Failed image marker lost its colored artwork ({marker_colors} pixels)"
                );
                for (name, x, y) in [
                    ("marker", 0..16, 0..16),
                    ("alt first line", 16..76, 0..19),
                    ("alt second line under marker", 0..16, 20..40),
                ] {
                    let changes = y
                        .flat_map(|y| x.clone().map(move |x| (x, y)))
                        .filter(|&(x, y)| pixel(&image, x, y) != pixel(empty, x, y))
                        .count();
                    anyhow::ensure!(changes >= 20, "Failure {name} was absent");
                }
            }
            "retrying" => anyhow::ensure!(
                image.rgba8() == empty.as_ref().unwrap().rgba8(),
                "A retry kept the failed placeholder"
            ),
            _ => unreachable!(),
        }
    }
    Ok(())
}
