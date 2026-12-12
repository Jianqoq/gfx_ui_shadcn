//! Actual-window geometry for independently composed Progress parts and source state changes.
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{StateCell, batch},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    progress::{
        Progress, ProgressAriaFormatter, ProgressIndicator, ProgressLabel, ProgressProps,
        ProgressTrack, ProgressValue, ProgressValueProps,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{rc::Rc, time::Duration};
const PHASES: [&str; 4] = ["initial", "updated", "indeterminate", "negative-zero"];

#[component(hierarchy:progress {label {label_text} value})]
struct Case {
    #[child]
    progress: Progress,
    #[child]
    label: ProgressLabel,
    #[child]
    label_text: Text,
    #[child]
    value: ProgressValue,
}
impl Case {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        input: &StateCell<Option<f64>>,
        label: &str,
        props: ProgressProps<'_>,
    ) -> anyhow::Result<()> {
        self.progress.configure(ctx, theme, input, props)?;
        self.label.configure(ctx, theme)?;
        self.label_text.text(label.to_owned());
        self.value
            .configure(ctx, theme, ProgressValueProps::default())?;
        Ok(())
    }
    fn measure(&mut self, id: &str, output: &mut Vec<(String, ElementId)>) {
        self.progress.automation_id(id.to_owned());
        output.extend([
            (id.to_owned(), self.id()),
            (format!("{id}-label"), self.label.id()),
            (format!("{id}-value"), self.value.id()),
            (format!("{id}-track"), self.progress.track.id()),
            (format!("{id}-indicator"), self.progress.indicator.id()),
        ]);
    }
}
#[component(hierarchy:base {extra})]
struct Extra {
    #[child]
    base: Case,
    #[child]
    extra: ProgressTrack,
}
#[component(hierarchy:base {inner})]
struct Nested {
    #[child]
    base: Case,
    #[child]
    inner: Case,
}
#[component(hierarchy:base {parent {indicator}})]
struct Padded {
    #[child]
    base: Case,
    #[child]
    parent: Rect,
    #[child]
    indicator: ProgressIndicator,
}
#[component(hierarchy:root {heading advance {advance_text} measure {measure_text} basic extra custom nested rtl padded})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    advance: Rect,
    #[child]
    advance_text: Text,
    #[child]
    measure: Rect,
    #[child]
    measure_text: Text,
    #[child]
    basic: Case,
    #[child]
    extra: Extra,
    #[child]
    custom: Case,
    #[child]
    nested: Nested,
    #[child]
    rtl: LayoutDirectionProvider<Case>,
    #[child]
    padded: Padded,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style_name = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
        let mode_name = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
        let style = if style_name == "vega" {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if mode_name == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Progress · native parts".to_owned())
            .font_size(16.)
            .line_height(24.)
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.));
        let input = StateCell::new(Some(40.));
        let phase = StateCell::new(0usize);
        let describe: ProgressAriaFormatter = Rc::new(|text, value| match value {
            Some(_) => format!("Loaded {text}"),
            None => "Waiting".into(),
        });
        self.basic
            .configure(ctx, &theme, &input, "Transfer", Default::default())?;
        self.extra.base.configure(
            ctx,
            &theme,
            &input,
            "Empty authored track",
            ProgressProps {
                aria_formatter: Some(describe.clone()),
                value_text: Some("Queued"),
                ..Default::default()
            },
        )?;
        self.extra.extra.configure(ctx, &theme)?;
        self.custom
            .configure(ctx, &theme, &input, "Objects", Default::default())?;
        self.custom.value.configure(
            ctx,
            &theme,
            ProgressValueProps {
                formatter: Some(Rc::new(|display| {
                    format!("{} loaded", display.value_argument())
                })),
                ..Default::default()
            },
        )?;
        self.nested
            .base
            .configure(ctx, &theme, &input, "Outer", Default::default())?;
        self.nested.inner.configure(
            ctx,
            &theme,
            &StateCell::new(Some(25.)),
            "Inner",
            Default::default(),
        )?;
        self.nested.inner.width(pct(100.));
        self.rtl
            .root
            .configure(ctx, &theme, &input, "RTL transfer", Default::default())?;
        self.rtl.configure(ctx, LayoutDirection::Rtl)?;
        self.padded.base.configure(
            ctx,
            &theme,
            &input,
            "Inherited height",
            ProgressProps {
                aria_formatter: Some(describe),
                ..Default::default()
            },
        )?;
        self.padded
            .parent
            .display(gfx_ui::lib::taffy::Display::Block)
            .width(pct(100.))
            .height(px(20.))
            .pad(px(3.));
        self.padded.indicator.configure(ctx, &theme)?;
        for (widget, x, y) in [
            (&mut self.basic.progress, 24., 72.),
            (&mut self.extra.base.progress, 444., 72.),
            (&mut self.custom.progress, 24., 232.),
            (&mut self.nested.base.progress, 444., 232.),
            (&mut self.rtl.root.progress, 24., 392.),
            (&mut self.padded.base.progress, 444., 392.),
        ] {
            widget
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(y))
                .width(px(372.));
        }
        let mut nodes = Vec::new();
        self.basic.measure("basic", &mut nodes);
        self.extra.base.measure("extra", &mut nodes);
        nodes.push(("extra-empty".into(), self.extra.extra.id()));
        self.custom.measure("custom", &mut nodes);
        self.nested.base.measure("nested", &mut nodes);
        self.nested.inner.measure("inner", &mut nodes);
        self.rtl.root.measure("rtl", &mut nodes);
        self.padded.base.measure("padded", &mut nodes);
        nodes.push(("padded-parent".into(), self.padded.parent.id()));
        nodes.push(("padded-custom-indicator".into(), self.padded.indicator.id()));
        for (button, x, id) in [
            (&mut self.advance, 644., "advance"),
            (&mut self.measure, 736., "measure"),
        ] {
            button
                .position(absolute())
                .inset_left(px(x))
                .inset_top(px(24.))
                .width(px(80.))
                .height(px(28.))
                .justify_content(justify_center())
                .align_items(align_center())
                .color(theme.tokens.get_val().muted)
                .border_radius(gfx_ui::props::BorderRadius::all(6.))
                .automation_id(id);
        }
        self.advance_text.text("Advance".to_owned());
        self.measure_text.text("Measure".to_owned());
        let index = phase.clone();
        self.advance.on_clicked(ctx, MouseButton::Left, move |_| {
            let next = (index.get_val() + 1) % 4;
            batch(|| {
                index.set(next);
                input.set([Some(40.), Some(80.), None, Some(-0.)][next]);
            });
            Ok(())
        });
        self.measure.on_clicked(ctx,MouseButton::Left,move |event| {
            let mut boxes=Vec::new();
            for (id,node) in &nodes {
                let (x,y)=event.global_pos(*node).ok_or_else(||anyhow::anyhow!("missing native position: {id}"))?;
                let (width,height)=event.size(*node)?;
                boxes.push(serde_json::json!({"id":id,"owner":format!("{node:?}"),"box":{"x":x,"y":y,"width":width,"height":height}}));
            }
            let phase=PHASES[phase.get_val()];
            std::fs::write(format!("artifacts/native-progress-parts-{style_name}-{mode_name}-{phase}.json"),
                serde_json::to_string_pretty(&serde_json::json!({"style":style_name,"mode":mode_name,"phase":phase,"nodes":boxes}))?)?;
            Ok(())
        });
        Ok(())
    }
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("advance").visible().await?;
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    for (index, phase) in PHASES.into_iter().enumerate() {
        if index != 0 {
            ui.find_by_id("advance").await?.click().await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.find_by_id("measure").await?.click().await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-progress-parts-{style}-{mode}-{phase}.png"
        ))?;
    }
    Ok(())
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Progress parts".into(),
        width: 840,
        height: 600,
        default_font: Some(FONT_FAMILY),
        pixel_align: false,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("progress-parts")
                .step("Compose and update native parts", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
