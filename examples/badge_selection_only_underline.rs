//! Verify selection-only decoration on actual native Badge text.
use anyhow::{Result, ensure};
use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    gfx_ui::{
        Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, Screenshot, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, TextSelection},
        layout::StyleExt,
        lib::cosmic_text::Cursor,
        macros::{app, component},
        prelude::*,
        text::{TextStyle, TextUnderline, TextUnderlinePaint},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

const CASES: [(&str, f32); 5] = [
    ("automatic", 1.),
    ("offset-2", 2.),
    ("offset-4", 4.),
    ("existing", 4.),
    ("overlap", 1.),
];
const ORANGE: [u8; 3] = [240, 140, 0];
const PURPLE: [u8; 3] = [90, 30, 240];
const RED: [u8; 3] = [220, 40, 80];

#[component(hierarchy:root {automatic second fourth existing overlap})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    automatic: Badge,
    #[child]
    second: Badge,
    #[child]
    fourth: Badge,
    #[child]
    existing: Badge,
    #[child]
    overlap: Badge,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> Result<()> {
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .align_items(align_start())
            .flex_direction(flex_column())
            .gap(px(16.))
            .color(theme.tokens.get_val().background);
        let owner = self.id();
        for ((id, offset), badge) in CASES.into_iter().zip([
            &mut self.automatic,
            &mut self.second,
            &mut self.fourth,
            &mut self.existing,
            &mut self.overlap,
        ]) {
            badge.configure(
                &theme,
                BadgeProps {
                    label: "MMM MMM MMM",
                    variant: BadgeVariant::Outline,
                    ..Default::default()
                },
            )?;
            badge.root.height(px(28.));
            ctx.provide_text_style(
                badge.label.id(),
                TextStyle {
                    selection_underline: Some(TextUnderlinePaint {
                        underline: TextUnderline::new(offset, 2.)?,
                        color: Color::rgb(ORANGE[0], ORANGE[1], ORANGE[2]),
                    }),
                    ..Default::default()
                },
            )?;
            if id == "existing" || id == "overlap" {
                ctx.provide_text_underline(
                    badge.label.id(),
                    Some(TextUnderlinePaint {
                        underline: TextUnderline::new(1., 1.)?,
                        color: Color::rgb(PURPLE[0], PURPLE[1], PURPLE[2]),
                    }),
                )?;
            }
            badge
                .label
                .color(Color::rgb(24, 113, 73))
                .selection_color(Color::rgb(0, 105, 202))
                .selection_foreground(Color::rgb(RED[0], RED[1], RED[2]))
                .automation_id(id);
            let selection = badge.label.selection_handle();
            ctx.register_command(
                owner,
                &Command::new(
                    format!("badge.select.{id}"),
                    "Select the middle",
                    move |_| {
                        selection.set(TextSelection::new(
                            Some(Cursor::new(0, 4)),
                            Some(Cursor::new(0, 7)),
                        ));
                        selection.set_visible(true);
                        ensure!(selection.selected_text().as_deref() == Some("MMM"));
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn contains_orange(image: &Screenshot) -> bool {
    image
        .rgba8()
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[..3] == ORANGE)
}

async fn run(ui: UiAutomation) -> Result<()> {
    let mut origin = None;
    for (id, offset) in CASES {
        ui.wait_for_id(id).visible().await?;
        let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
        let region = (
            b.x.floor() as u32,
            b.y.floor() as u32,
            b.width.ceil() as u32,
            b.height.ceil() as u32 + 5,
        );
        ensure!(
            !contains_orange(&ui.screenshot_logical(region).await?),
            "{id} draws while unselected"
        );
        ui.invoke_command(format!("badge.select.{id}")).await?;
        ui.render_frame().await?;
        let image = ui.screenshot_logical(region).await?;
        let width = image.width() as usize;
        let scale = image.width() as f32 / b.width.ceil();
        let (pixels, _) = image.rgba8().as_chunks::<4>();
        let mut rows = Vec::new();
        for (index, row) in pixels.chunks_exact(width).enumerate() {
            let active = row
                .iter()
                .enumerate()
                .filter(|(_, pixel)| pixel[..3] == ORANGE);
            let mut count = 0;
            for (x, _) in active {
                ensure!(
                    x > width * 3 / 10 && x < width * 7 / 10,
                    "{id} draws outside the selected letters"
                );
                count += 1;
            }
            if count > 0 {
                ensure!((28. ..38.).contains(&(count as f32 / scale)));
                rows.push(index);
            }
        }
        ensure!(!rows.is_empty());
        ensure!(rows.last().unwrap() - rows[0] + 1 == rows.len());
        ensure!(((rows.len() as f32 / scale) - 2.).abs() < 1.);
        let start = rows[0] as f32 / scale;
        let baseline = *origin.get_or_insert(start - offset);
        ensure!(
            (start - baseline - offset).abs() < 1.,
            "{id} underline placement {start}, baseline {baseline}"
        );
        if id == "existing" || id == "overlap" {
            let old_y = ((baseline + 1.) * scale).round() as usize;
            let old_row = &pixels[old_y * width..(old_y + 1) * width];
            ensure!(old_row.iter().filter(|pixel| pixel[..3] == PURPLE).count() >= 60);
            if id == "existing" {
                ensure!(old_row.iter().filter(|pixel| pixel[..3] == RED).count() >= 25);
            } else {
                ensure!(old_row.iter().filter(|pixel| pixel[..3] == ORANGE).count() >= 28);
                ensure!(old_row.iter().filter(|pixel| pixel[..3] == RED).count() < 4);
            }
        }
        println!("badge-selection-only-underline: {id} matched");
    }
    Ok(())
}

fn main() -> Result<()> {
    let window = Window::new(WindowConfig {
        title: "Badge selection-only decoration".into(),
        width: 300,
        height: 285,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("badge-selection-only-underline")
            .step("Compare selected stroke", run),
    );
    AppRunner::new(Demo { window }).run(())
}
