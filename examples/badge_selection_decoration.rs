//! Compare native Badge underline ink inside and outside a selected range.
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
        text::{TextUnderline, TextUnderlinePaint},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

const CASES: [&str; 3] = ["current", "authored", "transparent"];
const CURRENT: [u8; 3] = [24, 113, 73];
const AUTHORED: [u8; 3] = [90, 30, 240];
const SELECTED: [u8; 3] = [220, 40, 80];

#[component(hierarchy:root {current authored transparent})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    current: Badge,
    #[child]
    authored: Badge,
    #[child]
    transparent: Badge,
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
        let stroke = TextUnderline::new(2., 2.)?;
        for (id, badge) in
            CASES
                .into_iter()
                .zip([&mut self.current, &mut self.authored, &mut self.transparent])
        {
            if id == "authored" {
                ctx.provide_text_underline(
                    badge.label.id(),
                    Some(TextUnderlinePaint {
                        underline: stroke,
                        color: Color::rgb(AUTHORED[0], AUTHORED[1], AUTHORED[2]),
                    }),
                )?;
            }
            badge.configure(
                &theme,
                BadgeProps {
                    label: "MMM MMM MMM",
                    variant: BadgeVariant::Outline,
                    ..Default::default()
                },
            )?;
            badge
                .label
                .font_size(12.)
                .line_height(16.)
                .color(Color::rgb(CURRENT[0], CURRENT[1], CURRENT[2]))
                .underline((id != "authored").then_some(stroke))
                .selection_color(Color::rgb(0, 105, 202))
                .selection_foreground(if id == "transparent" {
                    Color::TRANSPARENT
                } else {
                    Color::rgb(SELECTED[0], SELECTED[1], SELECTED[2])
                })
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

fn compare_stroke(id: &str, before: &Screenshot, after: &Screenshot) -> Result<()> {
    ensure!(before.region() == after.region());
    let width = before.width() as usize;
    let normal = if id == "authored" { AUTHORED } else { CURRENT };
    let mut strokes = 0;
    let (before, _) = before.rgba8().as_chunks::<4>();
    let (after, _) = after.rgba8().as_chunks::<4>();
    for (before, after) in before.chunks_exact(width).zip(after.chunks_exact(width)) {
        let covered = before.iter().filter(|pixel| pixel[..3] == normal).count();
        if covered * 10 < width * 9 {
            continue;
        }
        strokes += 1;
        for section in [16..28, 72..84] {
            let start = width * section.start / 100;
            let end = width * section.end / 100;
            ensure!(
                after[start..end].iter().all(|pixel| pixel[..3] == normal),
                "{id} outside stroke changed",
            );
        }
        let center = &after[width * 42 / 100..width * 58 / 100];
        ensure!(
            center.iter().all(|pixel| if id == "transparent" {
                pixel[..3] != normal && pixel[..3] != SELECTED
            } else {
                pixel[..3] == SELECTED
            }),
            "{id} selected stroke ink changed",
        );
    }
    ensure!(strokes > 0, "{id} underline could not be found");
    Ok(())
}

async fn run(ui: UiAutomation) -> Result<()> {
    for id in CASES {
        ui.wait_for_id(id).visible().await?;
        let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
        let region = (
            b.x.floor() as u32,
            b.y.floor() as u32,
            b.width.ceil() as u32,
            b.height.ceil() as u32 + 3,
        );
        let before = ui.screenshot_logical(region).await?;
        ui.invoke_command(format!("badge.select.{id}")).await?;
        ui.render_frame().await?;
        let after = ui.screenshot_logical(region).await?;
        compare_stroke(id, &before, &after)?;
        println!("badge-selection-decoration: {id} stroke matched");
    }
    Ok(())
}

fn main() -> Result<()> {
    let window = Window::new(WindowConfig {
        title: "Badge underline selection".into(),
        width: 300,
        height: 180,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("badge-selection-decoration").step("Compare underline ink", run),
    );
    AppRunner::new(Demo { window }).run(())
}
