//! Exercises hover changes after layout commits with a stationary native pointer.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        interaction::{PointerEvents, PointerObserver},
        layout::StyleExt,
        lib::taffy::{Dimension, Display, LengthPercentageAuto},
        macros::{app, component},
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue},
        var::{State, StateCell, WatchHandle},
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{cell::Cell, rc::Rc, time::Duration};

const FIXTURES: &str = include_str!("../tests/fixtures/scroll-area-hover-cases.json");
const REFERENCE: &str = "tests/fixtures/scroll-area-hover-browser.json";

fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_HOVER_CASE").unwrap_or_else(|_| "move".into()),
    )
}

fn fixture(case: &str) -> anyhow::Result<Value> {
    serde_json::from_str::<Vec<Value>>(FIXTURES)?
        .into_iter()
        .find(|fixture| fixture["name"] == case)
        .ok_or_else(|| anyhow::anyhow!("Unknown Scroll Area hover case: {case}"))
}

fn number(value: &Value, default: f32) -> f32 {
    value.as_f64().map_or(default, |value| value as f32)
}

#[component(hierarchy:root {inner})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    inner: ScrollArea<Rect>,
}

#[component(hierarchy:root {surface {outer} cover driver outer_status inner_status moves_status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    #[opacity]
    surface: Rect,
    #[child]
    outer: ScrollArea<Body>,
    #[child]
    #[opacity]
    cover: Rect,
    #[child]
    driver: Button,
    #[child]
    outer_status: Rect,
    #[child]
    inner_status: Rect,
    #[child]
    moves_status: Rect,
    #[default(Vec::new())]
    watches: Vec<WatchHandle>,
    #[default(None)]
    move_observer: Option<PointerObserver>,
}

fn place(widget: &mut impl StyleExt, [x, y, width, height]: [f32; 4]) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y))
        .width(px(width))
        .height(px(height));
}

fn configure_area<C: Widget + StyleExt + 'static>(
    area: &mut ScrollArea<C>,
    ctx: &mut BuildContext,
    theme: &Theme,
    bounds: [f32; 4],
    status: &mut Rect,
    status_id: &str,
) -> anyhow::Result<WatchHandle> {
    place(area, bounds);
    area.inner
        .root
        .border_widths(gfx_ui::props::BorderWidths::all(1.))
        .border_color(theme.tokens.get_val().border);
    area.border_radius(gfx_ui::props::BorderRadius::all(8.));
    area.configure(
        ctx,
        theme,
        ScrollAreaProps {
            horizontal_scrollbar: true,
            ..Default::default()
        },
    )?;
    let value = State::new("false".to_owned());
    place(status, [0.; 4]);
    status.automation_id(status_id).semantic_value(&value);
    Ok(area
        .context()
        .watch_activity(move |activity| value.set(activity.hovering.to_string())))
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, case) = choice();
        let fixture = fixture(&case)?;
        let steps = fixture["steps"].as_array().unwrap().clone();
        let theme = Theme::new(
            if mode == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if style == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.root
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.watches.push(configure_area(
            &mut self.outer,
            ctx,
            &theme,
            [24., 24., 240., 160.],
            &mut self.outer_status,
            "outer-status",
        )?);
        let left = StateCell::new(LengthPercentageAuto::length(24.));
        let width = StateCell::new(Dimension::length(240.));
        let visible_in_layout = StateCell::new(true);
        let opacity = StateCell::new(1.);
        place(self.surface.as_mut(), [0., 0., 540., 320.]);
        self.surface.opacity(&opacity).visible(&visible_in_layout);
        let surface = self.surface.interaction_handle();
        let inner_left = StateCell::new(LengthPercentageAuto::length(12.));
        self.outer.inset_left(&left).width(&width);
        let body = self.outer.content_mut();
        body.root
            .display(Display::Block)
            .width(px(360.))
            .height(px(520.));
        let nested = case == "nested";
        body.inner.visible(nested);
        if nested {
            self.watches.push(configure_area(
                &mut body.inner,
                ctx,
                &theme,
                [12., 26., 80., 100.],
                &mut self.inner_status,
                "inner-status",
            )?);
            body.inner.inset_left(&inner_left);
            body.inner.content_mut().width(px(145.)).height(px(180.));
        }
        place(self.cover.as_mut(), [168., 44., 168., 108.]);
        let cover_opacity = StateCell::new(0.);
        let cover_left = StateCell::new(LengthPercentageAuto::length(168.));
        self.cover
            .color(theme.tokens.get_val().muted)
            .inset_left(&cover_left)
            .opacity(&cover_opacity);
        let cover = self.cover.interaction_handle();
        let driver_top = StateCell::new(LengthPercentageAuto::length(224.));
        let top = driver_top.clone();
        let apply = move |step: &Value| {
            left.set(LengthPercentageAuto::length(number(&step["left"], 24.)));
            width.set(Dimension::length(number(&step["width"], 240.)));
            visible_in_layout.set_if_changed(step["collapsed"] != true);
            // CSS visibility keeps its layout box. Use native paint and hit policy for it.
            let hidden = step["hidden"] == true;
            opacity.set_if_changed(if hidden { 0. } else { 1. });
            surface.set_pointer_events(if hidden {
                PointerEvents::None
            } else {
                PointerEvents::Inherit
            });
            inner_left.set(LengthPercentageAuto::length(number(&step["inner"], 12.)));
            cover_opacity.set_if_changed(if step["cover"].is_null() { 0. } else { 1. });
            cover_left.set(LengthPercentageAuto::length(number(
                &step["cover_left"],
                168.,
            )));
            top.set(LengthPercentageAuto::length(number(
                &step["driver_top"],
                224.,
            )));
            cover.set_pointer_events(if step["cover"] == "auto" {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            });
        };
        apply(&steps[0]);
        let index = Cell::new(0);
        self.driver.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Advance",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = (index.get() + 1) % steps.len();
                index.set(next);
                apply(&steps[next]);
                Ok(())
            }),
        )?;
        self.driver
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(&driver_top)
            .automation_id("driver");

        let count = Rc::new(Cell::new(0));
        let moves = State::new("0".to_owned());
        place(self.moves_status.as_mut(), [0.; 4]);
        self.moves_status
            .automation_id("moves")
            .semantic_value(&moves);
        let observer = ctx.pointer_observer(self.root.id(), move |_| {
            count.set(count.get() + 1);
            moves.set(count.get().to_string());
            Ok(())
        })?;
        observer.set_enabled(true);
        self.move_observer = Some(observer);
        Ok(())
    }
}

fn status<'a>(report: &'a AutomationSnapshot, id: &str) -> anyhow::Result<&'a str> {
    report
        .nodes
        .iter()
        .find(|node| node.automation_id.as_deref() == Some(id))
        .and_then(|node| match &node.value {
            Some(AutomationValue::Text(value)) => Some(value.as_str()),
            _ => None,
        })
        .ok_or_else(|| anyhow::anyhow!("Hover fixture did not publish {id}"))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, case) = choice();
    let fixture = fixture(&case)?;
    let scene = format!("hover-{case}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    ui.wait_for_id("driver").visible().await?;
    ui.find_by_id("driver").await?.focus().await?;
    let before = ui.semantics_snapshot().await?;
    let initial_moves = status(&before, "moves")?.parse::<i64>()? + 1;
    ui.move_mouse((
        number(&fixture["pointer"][0], 0.),
        number(&fixture["pointer"][1], 0.),
    ))
    .await?;
    let mut phases = Vec::new();
    for (index, step) in fixture["steps"].as_array().unwrap().iter().enumerate() {
        if index != 0 {
            ui.press_key(Key::Named(NamedKey::Enter)).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        if step["press"] == true {
            ui.mouse_down(MouseButton::Left).await?;
            ui.mouse_up(MouseButton::Left).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
        }
        let report = ui.semantics_snapshot().await?;
        let outer = status(&report, "outer-status")?.parse::<bool>()?;
        let inner = (case == "nested")
            .then(|| anyhow::Ok(status(&report, "inner-status")?.parse::<bool>()?))
            .transpose()?;
        let moves = status(&report, "moves")?.parse::<i64>()? - initial_moves;
        let op = format!("step-{index}");
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":{"outerHover":outer,"innerHover":inner,"moves":moves}}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"scene":scene,"phases":phases,
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(REFERENCE)?))
        }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct HoverApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area stationary hover".into(),
        width: 540,
        height: 320,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("scroll-area-hover").step("Stationary pointer", capture),
        );
    }
    AppRunner::new(HoverApp { window }).run(())
}
