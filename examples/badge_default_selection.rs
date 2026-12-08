//! Match Chromium's default selected ink across four Badge surface colors.
use anyhow::{Result, ensure};
use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    gfx_ui::{
        Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, TextSelection},
        layout::StyleExt,
        lib::cosmic_text::Cursor,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

const CASES: [(&str, Color); 4] = [
    ("black", Color::BLACK),
    ("white", Color::WHITE),
    ("red", Color::RED),
    ("blue", Color::BLUE),
];
const TITLE: &str = "Badge selection palette";

#[cfg(windows)]
#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class: *const u16, title: *const u16) -> isize;
    fn GetWindowThreadProcessId(window: isize, process: *mut u32) -> u32;
    fn SetFocus(window: isize) -> isize;
    fn GetFocus() -> isize;
}

#[cfg(windows)]
fn set_focus(focused: bool) -> Result<()> {
    let title: Vec<u16> = TITLE.encode_utf16().chain([0]).collect();
    // The title buffer is NUL-terminated. Only the current process's window may be changed.
    let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
    let mut process = 0;
    if hwnd != 0 {
        unsafe { GetWindowThreadProcessId(hwnd, &mut process) };
    }
    ensure!(
        process == std::process::id(),
        "The native probe window is unavailable"
    );
    let target = if focused { hwnd } else { 0 };
    // These commands run on the UI thread that owns the probe window.
    unsafe { SetFocus(target) };
    ensure!(
        unsafe { GetFocus() } == target,
        "Native focus state was not applied"
    );
    Ok(())
}

#[cfg(not(windows))]
fn set_focus(_: bool) -> Result<()> {
    anyhow::bail!("The reference window focus fixture runs on Windows")
}

const ORACLE: &str = include_str!("../tests/fixtures/badge-default-selection-browser.json");

fn theme_profile() -> (Style, Mode) {
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    };
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    (style, mode)
}

#[component(hierarchy:root {black white red blue})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    black: Badge,
    #[child]
    white: Badge,
    #[child]
    red: Badge,
    #[child]
    blue: Badge,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> Result<()> {
        let (style, mode) = theme_profile();
        let theme = Theme::new(mode, style);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .align_items(align_start())
            .flex_direction(flex_column())
            .gap(px(16.))
            .color(theme.tokens.get_val().background);
        let owner = self.id();
        for (id, focused) in [("focus", true), ("blur", false)] {
            ctx.register_command(
                owner,
                &Command::new(
                    format!("badge.window.{id}"),
                    "Set probe keyboard focus",
                    move |_| set_focus(focused),
                ),
            )?;
        }
        for ((id, background), badge) in CASES.into_iter().zip([
            &mut self.black,
            &mut self.white,
            &mut self.red,
            &mut self.blue,
        ]) {
            badge.configure(
                &theme,
                BadgeProps {
                    label: "MMM MMM MMM",
                    variant: BadgeVariant::Outline,
                    ..Default::default()
                },
            )?;
            badge.root.color(background);
            badge.label.color(Color::GREEN).automation_id(id);
            let selection = badge.label.selection_handle();
            let check = selection.clone();
            ctx.register_command(
                owner,
                &Command::new(
                    format!("badge.range.{id}"),
                    "Verify the same selection",
                    move |_| {
                        ensure!(check.selected_text().as_deref() == Some("MMM"));
                        Ok(())
                    },
                ),
            )?;
            ctx.register_command(
                owner,
                &Command::new(format!("badge.select.{id}"), "Select Badge", move |_| {
                    selection.set(TextSelection::new(
                        Some(Cursor::new(0, 4)),
                        Some(Cursor::new(0, 7)),
                    ));
                    selection.set_visible(true);
                    ensure!(selection.selected_text().as_deref() == Some("MMM"));
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn run(ui: UiAutomation) -> Result<()> {
    let (style, mode) = theme_profile();
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let reference: serde_json::Value = serde_json::from_str(ORACLE)?;
    let reports = reference["reports"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing browser reports"))?;
    let report = reports
        .iter()
        .find(|entry| entry["style"] == style && entry["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing {style}/{mode} browser report"))?;
    for (id, _) in CASES {
        ui.wait_for_id(id).visible().await?;
        ui.invoke_command(format!("badge.select.{id}")).await?;
    }
    for (action, focused) in [("focus", true), ("blur", false), ("focus", true)] {
        ui.invoke_command(format!("badge.window.{action}")).await?;
        ui.wait_until_idle(std::time::Duration::from_secs(3))
            .await?;
        let key = if focused {
            "backgrounds"
        } else {
            "inactiveBackgrounds"
        };
        for (id, _) in CASES {
            let expected: [u8; 3] = serde_json::from_value(report[key][id].clone())?;
            let expected_foreground = if focused { [255; 3] } else { [50; 3] };
            ui.invoke_command(format!("badge.range.{id}")).await?;
            let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
            let image = ui
                .screenshot_logical((
                    b.x.floor() as u32,
                    b.y.floor() as u32,
                    b.width.ceil() as u32,
                    b.height.ceil() as u32,
                ))
                .await?;
            let (w, h) = (image.width() as usize, image.height() as usize);
            let (pixels, _) = image.rgba8().as_chunks::<4>();
            let mut counts = std::collections::BTreeMap::<[u8; 3], usize>::new();
            for row in pixels.chunks_exact(w).skip(3).take(h - 6) {
                for &[r, g, b, _] in &row[w * 39 / 100..w * 61 / 100] {
                    *counts.entry([r, g, b]).or_default() += 1;
                }
            }
            let (actual, _) = counts
                .iter()
                .max_by_key(|(_, count)| *count)
                .ok_or_else(|| anyhow::anyhow!("{id} missing sample pixels"))?;
            ensure!(
                *actual == expected,
                "{id} {action} expected {expected:?}, got {actual:?}"
            );
            ensure!(
                counts
                    .get(&expected_foreground)
                    .copied()
                    .unwrap_or_default()
                    >= 5,
                "{id} {action} foreground must be {expected_foreground:?}"
            );
            println!("badge-inactive-selection: {id} {action} matched Chromium");
        }
    }

    Ok(())
}

fn main() -> Result<()> {
    let window = Window::new(WindowConfig {
        title: TITLE.into(),
        width: 300,
        height: 190,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("badge-inactive-colors").step("Compare selection colors", run),
    );
    AppRunner::new(Demo { window }).run(())
}
