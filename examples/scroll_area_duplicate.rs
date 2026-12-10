//! Real DX12 pointer input on two independently placed Scroll Bars sharing an axis.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynSlot, DynSlotHandle, Rect},
        input::{ModifiersState, MouseButton},
        interaction::PointerEvents,
        layout::StyleExt,
        lib::taffy::Display,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue},
        ui::SurfaceSizes,
        var::{State, StateCell, WatchHandle},
    },
    scroll_area::{
        ScrollArea, ScrollAreaContext, ScrollAreaProps, ScrollBar, ScrollBarProps,
        ScrollOrientation,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

#[path = "support/scroll_area_scale_transitions.rs"]
mod scale_transition;
#[path = "support/scroll_area_thumb_target.rs"]
mod thumb_target;

const REFERENCE: &str = "tests/fixtures/scroll-area-duplicate-browser.json";
const WHEEL_REFERENCE: &str = "tests/fixtures/scroll-area-wheel-bindings-browser.json";
const WHEEL_CASES: &str = include_str!("../tests/fixtures/scroll-area-wheel-binding-cases.json");
const SCALES_REFERENCE: &str = "tests/fixtures/scroll-area-scales-browser.json";
const WIDTH: u32 = 540;
const HEIGHT: u32 = 320;
const SCALE_COMMAND: &str = "scroll-area-duplicate.backing-scale";
const SCALES: [u32; 4] = [100, 125, 150, 200];

struct ApplyBackingScale(u32);

fn dpi_percent() -> anyhow::Result<Option<u32>> {
    let Some(value) = std::env::var_os("SHADCN_DUPLICATE_DPI") else {
        return Ok(None);
    };
    if value == "transitions" {
        return Ok(Some(SCALES[0]));
    }
    let percent = value.to_string_lossy().parse()?;
    anyhow::ensure!(SCALES.contains(&percent), "Unexpected test DPI {percent}");
    Ok(Some(percent))
}

fn scale_transitions() -> bool {
    std::env::var_os("SHADCN_DUPLICATE_DPI").is_some_and(|value| value == "transitions")
}

fn scale_command(percent: u32) -> String {
    format!("{SCALE_COMMAND}.{percent}")
}

fn backing_extent(percent: u32) -> (u32, u32) {
    (WIDTH * percent / 100, HEIGHT * percent / 100)
}

fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_DUPLICATE_AXIS").unwrap_or_else(|_| "vertical".into()),
    )
}

fn mount_case() -> String {
    std::env::var("SHADCN_DUPLICATE_MOUNT").unwrap_or_else(|_| "both".into())
}

#[component(hierarchy:area {extra slot})]
struct Panel {
    #[child]
    area: ScrollArea<Rect>,
    #[child]
    extra: ScrollBar,
    #[child]
    slot: DynSlot,
}

#[component(hierarchy:root {panel reset near_end at_end toggle status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    panel: Panel,
    #[child]
    reset: Button,
    #[child]
    near_end: Button,
    #[child]
    at_end: Button,
    #[child]
    toggle: Button,
    #[child]
    status: Rect,
    #[default(None)]
    watch: Option<WatchHandle>,
    #[default(State::new(String::new()))]
    backing_scale: State<String>,
}

fn configure_extra(
    extra: &mut ScrollBar,
    ctx: &mut BuildContext,
    theme: &Theme,
    area: &ScrollAreaContext,
    horizontal: bool,
) -> gfx_ui::errors::Result<()> {
    extra.configure(
        ctx,
        theme,
        area,
        ScrollBarProps {
            orientation: if horizontal {
                ScrollOrientation::Horizontal
            } else {
                ScrollOrientation::Vertical
            },
            ..Default::default()
        },
    )?;
    let auto = gfx_ui::lib::taffy::LengthPercentageAuto::auto();
    if horizontal {
        extra
            .inset_left(px(28.))
            .inset_right(auto)
            .inset_top(px(83.))
            .inset_bottom(auto)
            .width(px(136.))
            .height(px(20.));
    } else {
        extra
            .inset_left(auto)
            .inset_right(px(68.))
            .inset_top(px(16.))
            .inset_bottom(auto)
            .width(px(20.))
            .height(px(112.));
    }
    extra.automation_id("extra");
    extra.thumb_mut().automation_id("extra-thumb");
    if thumb_target::passive() {
        extra.thumb_mut().set_pointer_events(PointerEvents::None);
    }
    extra.set_pointer_events(PointerEvents::Auto);
    Ok(())
}

fn mount_extra(
    slot: &DynSlotHandle,
    theme: Theme,
    area: ScrollAreaContext,
    horizontal: bool,
) -> anyhow::Result<()> {
    slot.set_with::<ScrollBar, _>(move |bar, ctx| {
        configure_extra(bar, ctx, &theme, &area, horizontal)
    })?;
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, axis) = choice();
        let horizontal = axis == "horizontal";
        let mount = mount_case();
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
        if let Some(percent) = dpi_percent()? {
            anyhow::ensure!(
                mount == "both",
                "Choose the dual-track fixture for backing scale capture"
            );
            self.root
                .automation_id("scaled-surface")
                .semantic_value(&self.backing_scale);
            let fixed_scale = [percent];
            let scales: &[u32] = if scale_transitions() {
                &SCALES
            } else {
                &fixed_scale
            };
            for &scale in scales {
                ctx.register_command(
                    self.root.id(),
                    &gfx_ui::Command::new(
                        scale_command(scale),
                        "Apply test backing scale",
                        move |event| {
                            event.sender().send(ApplyBackingScale(scale))?;
                            Ok(())
                        },
                    ),
                )?;
            }
        }
        let area = &mut self.panel.area;
        area.position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(px(240.))
            .height(px(160.))
            .automation_id("area");
        area.inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().border);
        area.border_radius(gfx_ui::props::BorderRadius::all(8.));
        area.configure(
            ctx,
            &theme,
            ScrollAreaProps {
                horizontal_scrollbar: horizontal,
                ..Default::default()
            },
        )?;
        area.content_mut()
            .width(px(if horizontal { 640. } else { 220. }))
            .height(px(if horizontal { 146. } else { 520. }));
        area.inner.viewport.automation_id("viewport");
        let base = if horizontal {
            &mut area.inner.horizontal
        } else {
            &mut area.inner.vertical
        };
        base.automation_id("base");
        base.thumb_mut().automation_id("base-thumb");
        let context = area.context();
        if mount == "both" {
            configure_extra(&mut self.panel.extra, ctx, &theme, &context, horizontal)?;
            self.panel.slot.visible(false);
            self.near_end.visible(false);
            self.at_end.visible(false);
            self.toggle.visible(false);
        } else {
            self.panel.extra.visible(false);
            self.panel
                .slot
                .position(absolute())
                .inset_top(px(0.))
                .inset_left(px(0.))
                .width(pct(100.))
                .height(pct(100.));
            self.panel
                .slot
                .surface_mut()
                .color(gfx_ui::Color::TRANSPARENT);
            self.panel.slot.set_pointer_events(PointerEvents::None);
            let slot = self.panel.slot.handle();
            let shown = StateCell::new(mount == "remount");
            if shown.get_val() {
                mount_extra(&slot, theme.clone(), context.clone(), horizontal)?;
            }
            let t = theme.clone();
            let c = context.clone();
            self.toggle.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Toggle extra",
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    let next = !shown.get_val();
                    if next {
                        mount_extra(&slot, t.clone(), c.clone(), horizontal)?;
                    } else {
                        slot.clear()?;
                    }
                    shown.set(next);
                    Ok(())
                }),
            )?;
            self.toggle
                .position(absolute())
                .inset_left(px(272.))
                .inset_top(px(224.))
                .automation_id("toggle");
            for (button, id, label, x, inset) in [
                (&mut self.near_end, "near-end", "Near end", 106., 20.),
                (&mut self.at_end, "at-end", "End", 212., 0.),
            ] {
                let c = context.clone();
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label,
                        ..Default::default()
                    },
                    ButtonEvents::new(move |_| {
                        let (x, y) = c.snapshot()?.maximum();
                        if horizontal {
                            c.scroll_to(x - inset, 0.)?;
                        } else {
                            c.scroll_to(0., y - inset)?;
                        }
                        Ok(())
                    }),
                )?;
                button
                    .position(absolute())
                    .inset_left(px(x))
                    .inset_top(px(224.))
                    .automation_id(id);
            }
        }
        let value = State::new("[0.0,0.0]".to_owned());
        self.status
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .automation_id("status")
            .semantic_value(&value);
        self.watch = Some(
            context.watch_scroll(move |s| value.set(format!("[{},{}]", s.offset.0, s.offset.1))),
        );
        self.reset.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Reset",
                ..Default::default()
            },
            ButtonEvents::new(move |_| context.scroll_to(0., 0.).map(|_| ())),
        )?;
        self.reset
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(224.))
            .automation_id("reset");
        Ok(())
    }
}

fn position(b: AutomationBounds, horizontal: bool, fraction: f32) -> (f32, f32) {
    let (x, y) = if horizontal {
        (b.x + b.width * fraction, b.y + b.height / 2.)
    } else {
        (b.x + b.width / 2., b.y + b.height * fraction)
    };
    (x.floor(), y.floor())
}

async fn value(ui: &UiAutomation, horizontal: bool) -> anyhow::Result<Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let status = snapshot
        .nodes
        .iter()
        .find(|n| n.automation_id.as_deref() == Some("status"))
        .and_then(|n| n.value.as_ref());
    let Some(AutomationValue::Text(offset)) = status else {
        anyhow::bail!("Missing viewport offset");
    };
    let mut lengths = Vec::new();
    let mut starts = Vec::new();
    for id in ["base-thumb", "extra-thumb"] {
        let bounds = snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(id) && n.visible)
            .ok_or_else(|| anyhow::anyhow!("Missing visible {id}"))?
            .bounds;
        lengths.push(if horizontal {
            bounds.width
        } else {
            bounds.height
        });
        starts.push(if horizontal { bounds.x } else { bounds.y });
    }
    Ok(json!({"offset":serde_json::from_str::<Value>(offset)?,"lengths":lengths,"starts":starts}))
}

async fn record(
    ui: &UiAutomation,
    horizontal: bool,
    prefix: &str,
    op: &str,
    percent: Option<u32>,
    wheel_input: Option<f32>,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let mut state = value(ui, horizontal).await?;
    let frame = format!("{prefix}-{op}.png");
    let image = ui.screenshot_full().await?;
    if let Some(percent) = percent {
        let physical = (image.width(), image.height());
        let logical = ui
            .find_by_id("scaled-surface")
            .await?
            .snapshot()
            .await?
            .bounds;
        anyhow::ensure!(
            physical == backing_extent(percent)
                && (logical.width, logical.height) == (WIDTH as f32, HEIGHT as f32),
            "Expected {percent}% viewport, got {physical:?} backing and {}x{} logical",
            logical.width,
            logical.height
        );
        state["physical"] = json!(physical);
        state["scale"] = json!(physical.0 as f32 / logical.width);
        if let Some(input) = wheel_input {
            state["wheelInput"] = if horizontal {
                json!([input, 0.])
            } else {
                json!([0., input])
            };
        }
    }
    image.save(&frame)?;
    Ok(json!({"op":op,"frame":frame,"state":state}))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, axis) = choice();
    let mount = mount_case();
    if mount != "both" {
        return capture_mount(ui, &style, &mode, &axis, &mount).await;
    }
    if scale_transitions() {
        return scale_transition::capture(&ui, &style, &mode, &axis).await;
    }
    if std::env::var_os("SHADCN_DUPLICATE_THUMB_TARGET").is_some() {
        return thumb_target::capture(&ui, &axis).await;
    }
    let percent = dpi_percent()?;
    let scene = match percent {
        Some(percent) => format!("dpi-{percent}-{axis}"),
        None => format!("duplicate-{axis}"),
    };
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    let horizontal = axis == "horizontal";
    ui.wait_for_id("base-thumb").visible().await?;
    ui.wait_for_id("extra-thumb").visible().await?;
    if let Some(percent) = percent {
        apply_backing_scale(&ui, percent).await?;
    }
    let reset = ui.find_by_id("reset").await?;
    let mut phases = vec![record(&ui, horizontal, &prefix, "initial", percent, None).await?];
    for id in ["base", "extra"] {
        let actions: &[&str] = if percent.is_some() && id == "extra" {
            &["wheel", "wheel-fractional", "track", "track-drag", "thumb"]
        } else {
            &["wheel", "track", "track-drag", "thumb"]
        };
        for &action in actions {
            reset.click().await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let reset_offset = value(&ui, horizontal).await?;
            anyhow::ensure!(
                [0, 1]
                    .into_iter()
                    .all(|axis| reset_offset["offset"][axis].as_f64() == Some(0.)),
                "Scroll reset did not settle"
            );
            let target = if action == "thumb" {
                format!("{id}-thumb")
            } else {
                id.to_owned()
            };
            let rect = ui.find_by_id(&target).await?.snapshot().await?.bounds;
            let point = position(rect, horizontal, if action == "thumb" { 0.5 } else { 0.72 });
            ui.move_mouse(point).await?;
            let wheel_input = if action.starts_with("wheel") {
                let units = if action == "wheel-fractional" {
                    100. / percent.unwrap() as f32
                } else {
                    1.
                };
                let (x, y) = if horizontal {
                    (-units, 0.)
                } else {
                    (0., -units)
                };
                ui.scroll(x, y).await?;
                Some(40. * units)
            } else {
                ui.mouse_down(MouseButton::Left).await?;
                if action == "thumb" || action == "track-drag" {
                    let moved = if horizontal {
                        (point.0 + 18., point.1)
                    } else {
                        (point.0, point.1 + 18.)
                    };
                    ui.move_mouse(moved).await?;
                }
                ui.mouse_up(MouseButton::Left).await?;
                None
            };
            phases.push(
                record(
                    &ui,
                    horizontal,
                    &prefix,
                    &format!("{id}-{action}"),
                    percent,
                    wheel_input,
                )
                .await?,
            );
        }
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"scene":scene,"phases":phases,
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(
                if percent.is_some() { SCALES_REFERENCE } else { REFERENCE }
            )?))
        }))?,
    )?;
    Ok(())
}

async fn apply_backing_scale(ui: &UiAutomation, scale: u32) -> anyhow::Result<()> {
    ui.invoke_command(scale_command(scale)).await?;
    ui.wait_for_id("scaled-surface")
        .value(scale.to_string())
        .await?;
    ui.render_frame().await?;
    Ok(())
}

async fn capture_mount(
    ui: UiAutomation,
    style: &str,
    mode: &str,
    axis: &str,
    mount: &str,
) -> anyhow::Result<()> {
    let scene = format!("wheel-bindings-{axis}-{mount}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    let horizontal = axis == "horizontal";
    let cases: Value = serde_json::from_str(WHEEL_CASES)?;
    let steps = cases[mount]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Unknown mount case {mount}"))?;
    ui.wait_for_id("base").visible().await?;
    let mut phases = Vec::new();
    for step in steps {
        let op = step["op"].as_str().unwrap();
        if let Some(rail) = step["rail"].as_str() {
            let setup = match step["kind"].as_str() {
                Some("near-end") => "near-end",
                Some("at-end") => "at-end",
                _ => "reset",
            };
            ui.find_by_id(setup).await?.click().await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let rect = ui.find_by_id(rail).await?.snapshot().await?.bounds;
            ui.move_mouse(position(rect, horizontal, 0.72)).await?;
            let control = step["kind"] == "control";
            if control {
                ui.set_modifiers(ModifiersState::CONTROL).await?;
            }
            let wheel_horizontal = if step["kind"] == "cross" {
                !horizontal
            } else {
                horizontal
            };
            let (x, y) = if wheel_horizontal {
                (-1., 0.)
            } else {
                (0., -1.)
            };
            ui.scroll(x, y).await?;
            if control {
                ui.set_modifiers(ModifiersState::empty()).await?;
            }
        } else {
            ui.find_by_id("toggle").await?.click().await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let status = snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some("status"))
            .and_then(|n| n.value.as_ref());
        let Some(AutomationValue::Text(offset)) = status else {
            anyhow::bail!("Missing viewport offset");
        };
        let extra = snapshot
            .nodes
            .iter()
            .any(|n| n.automation_id.as_deref() == Some("extra") && n.visible);
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":{"offset":serde_json::from_str::<Value>(offset)?,"extraMounted":extra}}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"scene":scene,"phases":phases,
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(WHEEL_REFERENCE)?))
        }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct DuplicateApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let (width, height) = backing_extent(dpi_percent()?.unwrap_or(100));
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area with duplicate axis bars".into(),
        width,
        height,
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
            AutomationScenario::new("scroll-area-duplicate")
                .step("Shared axis pointer input", capture),
        );
    }
    AppRunner::new(DuplicateApp { window })
        .on_message::<ApplyBackingScale>(|ApplyBackingScale(percent), app, _| {
            let ui = app
                .window
                .get_ui_mut()
                .ok_or_else(|| anyhow::anyhow!("Test window closed"))?;
            ui.resize_viewport(SurfaceSizes::from_physical(
                backing_extent(percent),
                percent as f32 / 100.,
            )?)?;
            app.window
                .get_widget_mut()
                .unwrap()
                .backing_scale
                .set(percent.to_string());
            app.window.request_redraw();
            Ok(())
        })
        .run(())
}
