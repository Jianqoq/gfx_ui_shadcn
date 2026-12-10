//! Actual exported ScrollBar composition, dynamic unmount/remount and shared measured refs.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynSlot, DynSlotHandle, Empty, Rect, Text},
        layout::StyleExt,
        lib::taffy::{Dimension, Display, Overflow},
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationValue},
        text::{TextStyle, TextWrap},
        var::{State, StateCell, WatchHandle},
    },
    scroll_area::{ScrollArea, ScrollAreaContext, ScrollBar, ScrollBarProps, ScrollOrientation},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
#[path = "support/scroll_area_refresh.rs"]
mod scroll_area_refresh;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_COMPOSITION").unwrap_or_else(|_| "horizontal".into()),
    )
}
#[component(hierarchy:root {label})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}
#[component(hierarchy:area {base extra})]
struct Panel {
    #[child]
    area: ScrollArea<Content>,
    #[child]
    base: ScrollBar,
    #[child]
    extra: DynSlot,
}
#[component(hierarchy:root {move_button toggle fit grow})]
struct Actions {
    #[child]
    root: Empty,
    #[child]
    move_button: Button,
    #[child]
    toggle: Button,
    #[child]
    fit: Button,
    #[child]
    grow: Button,
}
#[component(hierarchy:root {panel actions status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    panel: Panel,
    #[child]
    actions: Actions,
    #[child]
    status: Rect,
    #[default(Vec::new())]
    watches: Vec<WatchHandle>,
}
fn add(
    slot: &DynSlotHandle,
    theme: Theme,
    area: ScrollAreaContext,
    vertical: bool,
) -> anyhow::Result<()> {
    slot.set_with::<ScrollBar, _>(move |bar, ctx| {
        bar.configure(
            ctx,
            &theme,
            &area,
            ScrollBarProps {
                orientation: if vertical {
                    ScrollOrientation::Vertical
                } else {
                    ScrollOrientation::Horizontal
                },
                ..Default::default()
            },
        )?;
        if vertical {
            bar.width(px(26.));
        } else {
            bar.height(px(22.));
        }
        bar.automation_id("extra");
        Ok(())
    })?;
    Ok(())
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, variant) = choice();
        let vertical = variant == "vertical";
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
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        self.root
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        ctx.provide_text_style(
            self.id(),
            TextStyle {
                family: Some(FONT_FAMILY),
                font_size: Some(14.),
                line_height: Some(24.0.into()),
                color: Some(gfx_ui::Brush::Solid(theme.tokens.get_val().foreground)),
                ..Default::default()
            },
        )?;
        let area = &mut self.panel.area;
        area.position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(px(240.))
            .height(px(160.));
        area.inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().border);
        area.border_radius(gfx_ui::props::BorderRadius::all(8.));
        area.configure(ctx, &theme, Default::default())?;
        area.automation_id("area");
        area.inner.viewport.automation_id("viewport");
        area.inner.corner.automation_id("corner");
        area.inner.vertical.width(px(18.)).automation_id("vertical");
        let width = StateCell::new(Dimension::length(360.));
        let height = StateCell::new(Dimension::length(520.));
        let body = area.content_mut();
        body.root
            .display(Display::Block)
            .width(&width)
            .height(&height)
            .pad(px(16.))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .clip_children(true)
            .color(gfx_ui::Color::TRANSPARENT);
        body.label
            .text(
                (1..=20)
                    .map(|i| format!("Observation {i:02} \u{b7} AAPL"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
            .font_size(14.)
            .line_height(24.)
            .wrap(TextWrap::None);
        let context = area.context();
        if vertical {
            self.panel.base.configure(
                ctx,
                &theme,
                &context,
                ScrollBarProps {
                    orientation: ScrollOrientation::Horizontal,
                    ..Default::default()
                },
            )?;
            self.panel.base.height(px(22.)).automation_id("base");
        } else {
            self.panel.base.visible(false);
        }
        self.panel
            .extra
            .position(absolute())
            .inset_top(px(0.))
            .inset_left(px(0.))
            .width(pct(100.))
            .height(pct(100.));
        self.panel
            .extra
            .surface_mut()
            .color(gfx_ui::Color::TRANSPARENT);
        let slot = self.panel.extra.handle();
        add(&slot, theme.clone(), context.clone(), vertical)?;
        let status = State::new("{}".to_owned());
        let corner = StateCell::new(context.corner_size()?);
        let latest = StateCell::new(context.snapshot()?);
        let output = status.clone();
        let (c, s) = (corner.clone(), latest.clone());
        self.watches.push(context.watch_scroll(move |value| {
            s.set(value);
            output.set(
                serde_json::to_string(
                    &json!({"offset":[value.offset.0,value.offset.1],"corner":c.get_val()}),
                )
                .unwrap(),
            );
        }));
        let output = status.clone();
        self.watches.push(context.watch_corner(move |value| {
            corner.set(value);
            let s = latest.get_val();
            output.set(
                serde_json::to_string(&json!({"offset":[s.offset.0,s.offset.1],"corner":value}))
                    .unwrap(),
            );
        }));
        self.status
            .width(px(0.))
            .height(px(0.))
            .automation_id("status")
            .semantic_value(&status);
        scroll_area_refresh::install(ctx, self.id(), context.clone())?;
        let c = context.clone();
        self.actions.move_button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Move",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                c.scroll_to(61., 137.)?;
                Ok(())
            }),
        )?;
        let shown = StateCell::new(true);
        let t = theme.clone();
        self.actions.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = !shown.get_val();
                if next {
                    add(&slot, t.clone(), context.clone(), vertical)?;
                } else {
                    slot.clear()?;
                }
                shown.set(next);
                Ok(())
            }),
        )?;
        let (w, h) = (width.clone(), height.clone());
        self.actions.fit.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Fit",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                w.set(Dimension::length(120.));
                h.set(Dimension::length(80.));
                Ok(())
            }),
        )?;
        self.actions.grow.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Grow",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                width.set(Dimension::length(360.));
                height.set(Dimension::length(520.));
                Ok(())
            }),
        )?;
        self.actions
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(216.))
            .gap(px(8.));
        for (b, id) in [
            (&mut self.actions.move_button, "move"),
            (&mut self.actions.toggle, "toggle"),
            (&mut self.actions.fit, "fit"),
            (&mut self.actions.grow, "grow"),
        ] {
            b.automation_id(id);
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct CompositionApp {
    window: Window<Scene>,
}
fn box_value(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let s = ui.semantics_snapshot().await?;
    let node = |id: &str| {
        s.nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(id))
    };
    let visible = |id: &str| {
        node(id)
            .filter(|n| n.visible)
            .map_or(Value::Null, |n| box_value(n.bounds))
    };
    let status = node("status").ok_or_else(|| anyhow::anyhow!("Missing status"))?;
    let Some(AutomationValue::Text(text)) = status.value.as_ref() else {
        anyhow::bail!("Missing offset")
    };
    let status: Value = serde_json::from_str(text)?;
    Ok(
        json!({"corner":status["corner"],"viewport":box_value(node("viewport").ok_or_else(||anyhow::anyhow!("Missing viewport"))?.bounds),"offset":status["offset"],"vertical":visible("vertical"),"base":visible("base"),"extra":visible("extra")}),
    )
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, scene) = choice();
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-composition-{scene}");
    ui.wait_for_id("area").visible().await?;
    let mut phases = Vec::new();
    for op in [
        "initial",
        "move",
        "hide",
        "hide-flush",
        "show",
        "show-flush",
        "fit",
        "fit-flush",
        "grow",
        "grow-flush",
    ] {
        match op {
            "move" | "fit" | "grow" => ui.find_by_id(op).await?.click().await?,
            "hide" | "show" => ui.find_by_id("toggle").await?.click().await?,
            "hide-flush" | "show-flush" | "fit-flush" | "grow-flush" => {
                scroll_area_refresh::refresh(&ui).await?
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"scene":format!("composition-{scene}"),"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read("tests/fixtures/scroll-area-composition-browser.json")?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area composition".into(),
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
            AutomationScenario::new("scroll-area-composition")
                .step("Actual extra-bar mount, unmount and refs", capture),
        );
    }
    AppRunner::new(CompositionApp { window }).run(())
}
