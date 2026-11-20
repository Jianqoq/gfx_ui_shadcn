//! Native/browser pixel comparison for the actual AttachmentGroup scrolling mask.
use gfx_ui_shadcn::{
    attachment::AttachmentGroup,
    gfx_ui::{
        Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        prelude::{align_start, flex, px},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    theme::{FONT_FAMILY, FONT_INTER},
};
use serde_json::Value;
use std::time::Duration;

const WIDTH: u32 = 440;

const DIRECTIONS: [(LayoutDirection, &str); 2] = [
    (LayoutDirection::Ltr, "fade-ltr"),
    (LayoutDirection::Rtl, "fade-rtl"),
];

#[component(hierarchy:root)]
struct Case {
    #[child]
    root: DynChildren,
}
impl WidgetInit for Case {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .display(flex())
            .gap(px(16.))
            .pad(px(8.))
            .align_items(align_start());
        self.root.surface_mut().color(Color::rgb(21, 61, 101));
        let width = StateCell::new(Dimension::length(150.));
        for (direction, name) in DIRECTIONS {
            let child_width = width.clone();
            self.root
                .handle()
                .push_with::<LayoutDirectionProvider<AttachmentGroup>, _>(
                    move |provider, ctx| {
                        provider.configure(ctx, direction)?;
                        let group = provider.root.as_mut();
                        group.configure(ctx)?;
                        group.width(px(200.)).flex_shrink(0.);
                        group.automation_id(name);
                        group
                            .inner
                            .content
                            .handle()
                            .push_with::<Rect, _>(move |rect, _| {
                                rect.width(&child_width).height(px(40.)).flex_shrink(0.);
                                rect.color(Color::rgb(201, 41, 81));
                                Ok(())
                            })
                            .map_err(anyhow::Error::from)?;
                        Ok(())
                    },
                )?;
        }
        let commands: Vec<_> = [150, 248, 500]
            .into_iter()
            .map(|size| {
                let width = width.clone();
                Command::new(
                    format!("fade.width-{size}"),
                    "Set fade fixture content width",
                    move |_| {
                        width.set(Dimension::length(size as f32));
                        Ok(())
                    },
                )
            })
            .collect();
        let id = self.id();
        self.root.on_mounted(ctx, move |e| {
            let mut ctx = e.build_context()?;
            for command in &commands {
                ctx.register_command(id, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}

async fn compare(ui: UiAutomation) -> anyhow::Result<()> {
    let path = "tests/fixtures/attachment-fade-browser.json";
    let reference: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let samples: Vec<usize> = serde_json::from_value(reference["samples"].clone())?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let report = reference["reports"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|r| r["style"] == style && r["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing official Attachment fade capture"))?;
    ui.wait_for_id("fade-ltr").visible().await?;
    let mut worst: (u8, String) = (0, String::new());
    let mut observed_offset = 0;
    let phases = report["phases"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing official fade phases"))?;
    for phase in phases {
        let name = phase["name"].as_str().unwrap();
        let offset = phase["offset"].as_u64().unwrap() as u32;
        let width = match name {
            "start" => Some(248),
            "short-shrunk" | "long-shrunk" => Some(150),
            "long-start" => Some(500),
            _ => None,
        };
        if let Some(width) = width {
            ui.invoke_command(format!("fade.width-{width}")).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
        }
        if name.ends_with("-shrunk") {
            observed_offset = 0;
        }
        let bounds = ui.semantics_snapshot().await?;
        let groups =
            DIRECTIONS.map(|(_, id)| bounds.unique_node_by_automation_id(id).unwrap().bounds);
        if offset != observed_offset {
            let delta = (offset as f32 - observed_offset as f32) / 40.;
            for (i, group) in groups.iter().enumerate() {
                ui.move_mouse((group.x + 82., group.y + 23.)).await?;
                ui.scroll(if i == 0 { -delta } else { delta }, 0.).await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
            }
            observed_offset = offset;
        }
        ui.move_mouse((430., 110.)).await?;
        let image = ui.screenshot_full().await?;
        let scale = image.width() as f32 / WIDTH as f32;
        for (i, group) in groups.iter().enumerate() {
            let expected_pixels: Vec<[u8; 3]> = serde_json::from_value(phase["pixels"][i].clone())?;
            anyhow::ensure!(
                group.width == 200. && group.height == 48.,
                "Unexpected fade group geometry {group:?}"
            );
            let row = ((group.y + 24.) * scale) as usize * image.width() as usize;
            anyhow::ensure!(
                samples.len() == expected_pixels.len(),
                "Incomplete reference samples"
            );
            for (&x, expected) in samples.iter().zip(&expected_pixels) {
                let column = ((group.x + x as f32 + 0.5) * scale) as usize;
                let at = (row + column) * 4;
                let actual = &image.rgba8()[at..at + 3];
                let error = actual
                    .iter()
                    .zip(expected)
                    .map(|(a, b)| a.abs_diff(*b))
                    .max()
                    .unwrap();
                if error > worst.0 {
                    worst = (
                        error,
                        format!(
                            "{} {} x={x}: {actual:?} vs {expected:?}",
                            name, DIRECTIONS[i].1
                        ),
                    );
                }
            }
        }
    }
    anyhow::ensure!(
        worst.0 <= 3,
        "{style}/{mode} maximum channel error {} at {}",
        worst.0,
        worst.1
    );
    println!(
        "{style}/{mode}: {} sampled pixels, max channel delta {}",
        phases.len() * 2 * samples.len(),
        worst.0
    );
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Case>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - Attachment fade".into(),
        width: WIDTH,
        height: 120,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("native-attachment-fade")
            .step("Compare the scrolled mask over painted content", compare),
    );
    AppRunner::new(Demo { window }).run(())
}
