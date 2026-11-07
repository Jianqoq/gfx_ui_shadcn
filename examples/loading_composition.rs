//! Differential acceptance for the loading roots, including authored and overflowing children.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    gfx_ui::{
        self, Brush, Color,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        text::TextStyle,
        var::State,
    },
    skeleton::Skeleton,
    spinner::{Spinner, SpinnerProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{cell::Cell, time::Duration};

const FRAMES: [(u64, u64); 4] = [(0, 0), (500, 125), (1000, 250), (1500, 375)];
const MEASURED: [&str; 7] = [
    "skeleton", "retry", "swatch", "overlap", "spill", "spinner", "fixed",
];
const INK: [Color; 2] = [Color::rgb(37, 94, 195), Color::rgb(234, 87, 56)];

#[component(hierarchy:root {
    controls { sample recolor }
    skeleton { retry swatch overlap spill }
    track { spinner fixed }
})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    controls: Rect,
    #[child]
    sample: Button,
    #[child]
    recolor: Button,
    #[child]
    skeleton: Skeleton,
    #[child]
    retry: Button,
    #[child]
    swatch: Rect,
    #[child]
    overlap: Rect,
    #[child]
    spill: Rect,
    #[child]
    track: Rect,
    #[child]
    spinner: Spinner,
    #[child]
    fixed: Rect,
}

fn mode_style() -> (Mode, Style) {
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    };
    (mode, style)
}

fn small(label: &str) -> ButtonProps<'_> {
    ButtonProps {
        label,
        size: ButtonSize::Sm,
        ..Default::default()
    }
}

impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (mode, style) = mode_style();
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(18.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.controls
            .height(px(32.0))
            .flex_direction(flex_row())
            .gap(px(8.0));
        self.skeleton.configure(ctx, &theme)?;
        self.skeleton
            .root
            .width(px(152.0))
            .height(px(48.0))
            .pad(px(8.0))
            .gap(px(8.0))
            .flex_direction(flex_row())
            .align_items(align_center())
            .display(flex())
            .automation_id("skeleton");
        let retry_count = Cell::new(0);
        let retry_name = State::new("Retry".to_owned());
        let output = retry_name.clone();
        self.retry.configure(
            ctx,
            &theme,
            small("Retry"),
            ButtonEvents::new(move |_| {
                let count = retry_count.get() + 1;
                retry_count.set(count);
                output.set(format!("Retry ({count})"));
                Ok(())
            }),
        )?;
        self.retry
            .width(px(58.0))
            .height(px(24.0))
            .accessible_name(&retry_name)
            .automation_id("retry");
        self.swatch
            .width(px(24.0))
            .height(px(24.0))
            .flex_shrink(0.0)
            .color(Color::rgb(27, 110, 97))
            .automation_id("swatch");
        for (part, id, x, ink) in [
            (&mut self.overlap, "overlap", 90.0, Color::rgb(224, 88, 40)),
            (&mut self.spill, "spill", 144.0, Color::rgb(38, 94, 195)),
        ] {
            part.position(absolute())
                .inset_left(px(x))
                .inset_top(px(16.0))
                .width(px(20.0))
                .height(px(16.0))
                .color(ink)
                .automation_id(id);
        }

        self.track
            .width(px(42.0))
            .height(px(26.0))
            .flex_direction(flex_row());
        self.spinner
            .configure(ctx, &theme, SpinnerProps::default())?;
        self.spinner
            .root
            .min_width(px(0.0))
            .automation_id("spinner");
        self.fixed
            .width(px(32.0))
            .height(px(12.0))
            .flex_shrink(0.0)
            .color(theme.tokens.get_val().muted)
            .automation_id("fixed");

        let declaration = |color| TextStyle {
            color: Some(Brush::Solid(color)),
            ..Default::default()
        };
        let color = State::new(declaration(INK[0]));
        ctx.provide_text_style(self.track.id(), &color)?;
        let changed = Cell::new(false);
        self.recolor.configure(
            ctx,
            &theme,
            small("Change color"),
            ButtonEvents::new(move |_| {
                let next = !changed.get();
                changed.set(next);
                color.set(declaration(INK[usize::from(next)]));
                Ok(())
            }),
        )?;
        self.recolor
            .width(px(120.0))
            .height(px(32.0))
            .automation_id("recolor");

        let frame = Cell::new(0);
        let owners = [self.skeleton.id(), self.spinner.id()];
        self.sample.configure(
            ctx,
            &theme,
            small("Sample frame"),
            ButtonEvents::new(move |event| {
                let index = frame.get();
                frame.set((index + 1) % FRAMES.len());
                let (pulse, spin) = FRAMES[index];
                let ctx = event.build_context()?;
                for (owner, time) in owners.into_iter().zip([pulse, spin]) {
                    let ids = ctx.motion_manager.get_component_animations(&owner);
                    anyhow::ensure!(ids.len() == 1);
                    let mut cycle = ctx.motion_manager.get_mut(ids[0]).unwrap();
                    cycle.pause();
                    cycle.seek(Duration::from_millis(time));
                }
                Ok(())
            }),
        )?;
        self.sample
            .width(px(120.0))
            .height(px(32.0))
            .automation_id("sample");
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (mode, style) = mode_style();
    let mode = if mode == Mode::Dark { "dark" } else { "light" };
    let style = if style == Style::Vega { "vega" } else { "nova" };
    let file = format!("artifacts/native-loading-composition-{style}-{mode}");
    let timeout = Duration::from_secs(3);
    let mut frames = Vec::new();
    ui.wait_for_id("spinner").visible().await?;
    for (pulse, spin) in FRAMES {
        ui.find_by_id("sample").await?.click().await?;
        ui.move_mouse((350.0, 205.0)).await?;
        ui.wait_until_idle(timeout).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut boxes = serde_json::Map::new();
        for id in MEASURED {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            let b = node.bounds;
            boxes.insert(id.into(), json!([b.x, b.y, b.width, b.height]));
            if id == "spinner" {
                assert_eq!(node.role, SemanticRole::Status);
                assert_eq!(node.name.as_deref(), Some("Loading"));
                assert!(!node.focusable && !node.clickable);
            }
        }
        frames.push(json!({ "pulse": pulse, "spin": spin, "boxes": boxes }));
        ui.screenshot_full()
            .await?
            .save(format!("{file}-{pulse}.png"))?;
    }

    ui.find_by_id("recolor").await?.click().await?;
    ui.move_mouse((350.0, 205.0)).await?;
    ui.wait_until_idle(timeout).await?;
    ui.screenshot_full()
        .await?
        .save(format!("{file}-recolor.png"))?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    ui.wait_for_id("retry").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.find_by_id("retry").await?.click().await?;
    let retry = ui.find_by_id("retry").await?.snapshot().await?;
    assert_eq!(retry.name.as_deref(), Some("Retry (2)"));
    std::fs::write(format!("{file}.json"), serde_json::to_vec_pretty(&frames)?)?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Page>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Loading composition".into(),
        width: 360,
        height: 220,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-loading-composition").step(
                "Loading animation, inherited color and authored input",
                capture,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
