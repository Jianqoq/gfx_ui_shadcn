//! Real native scrolling and pointer/keyboard capture, paired with the pinned official fixture.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Empty, Rect, Text},
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        lib::taffy::{Dimension, Display, Overflow},
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        text::TextStyle,
        var::{State, StateCell, WatchHandle},
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;
#[path = "scroll_areas/activity_capture.rs"]
mod activity_capture;
#[path = "scroll_areas/focus_ring_capture.rs"]
mod focus_ring_capture;
fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_SCROLL_CASE").unwrap_or_else(|_| "vertical".into()),
    )
}
#[component(hierarchy:root {label})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}
#[component(hierarchy:root {move_button shrink grow resize})]
struct Actions {
    #[child]
    root: Empty,
    #[child]
    move_button: Button,
    #[child]
    shrink: Button,
    #[child]
    grow: Button,
    #[child]
    resize: Button,
}
#[component(hierarchy:root {area actions status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    area: DirectionProvider<ScrollArea<Content>>,
    #[child]
    actions: Actions,
    #[child]
    status: Rect,
    #[default(Vec::new())]
    watches: Vec<WatchHandle>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, scene) = choice();
        let variant = scene
            .strip_prefix("styled-")
            .or_else(|| scene.strip_prefix("activity-"))
            .unwrap_or(&scene);
        let rtl = variant == "rtl";
        let horizontal = variant == "both" || rtl;
        let initial = if variant == "fit" {
            (120., 80.)
        } else {
            (if horizontal { 360. } else { 200. }, 520.)
        };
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
        if scene != focus_ring_capture::CASE {
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        }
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
        self.area.configure(
            ctx,
            Some(&StateCell::new(if rtl {
                Direction::Rtl
            } else {
                Direction::Ltr
            })),
        )?;
        let width = StateCell::new(Dimension::length(240.));
        let height = StateCell::new(Dimension::length(160.));
        let content_width = StateCell::new(Dimension::length(initial.0));
        let content_height = StateCell::new(Dimension::length(initial.1));
        self.area
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(24.))
            .width(&width)
            .height(&height);
        self.area
            .root
            .inner
            .root
            .border_widths(gfx_ui::props::BorderWidths::all(1.))
            .border_color(theme.tokens.get_val().border);
        self.area
            .root
            .border_radius(gfx_ui::props::BorderRadius::all(8.));
        self.area.root.configure(
            ctx,
            &theme,
            ScrollAreaProps {
                horizontal_scrollbar: horizontal,
                direction: if rtl { Direction::Rtl } else { Direction::Ltr },
                ..Default::default()
            },
        )?;
        if scene.starts_with("styled-") {
            self.area.root.inner.vertical.width(px(18.)).pad(px(3.));
            self.area.root.inner.horizontal.height(px(18.)).pad(px(3.));
            if variant == "thumb" {
                self.area.root.inner.vertical.thumb_mut().height(px(60.));
            }
        }
        self.area.root.automation_id("area");
        self.area.root.inner.viewport.automation_id("viewport");
        self.area.root.inner.vertical.automation_id("vertical");
        self.area
            .root
            .inner
            .vertical
            .thumb_mut()
            .automation_id("vertical-thumb");
        self.area.root.inner.horizontal.automation_id("horizontal");
        self.area
            .root
            .inner
            .horizontal
            .thumb_mut()
            .automation_id("horizontal-thumb");
        let body = self.area.root.content_mut();
        body.root
            .display(Display::Block)
            .width(&content_width)
            .height(&content_height)
            .pad(px(16.))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .clip_children(true)
            .color(gfx_ui::Color::TRANSPARENT)
            .automation_id("content");
        body.label
            .text(
                (1..=20)
                    .map(|i| format!("Observation {i:02} \u{b7} AAPL"))
                    .collect::<Vec<_>>()
                    .join("\n"),
            )
            .line_height(24.)
            .font_size(14.)
            .direction(gfx_ui::text::TextDirection::Ltr)
            .wrap(gfx_ui::text::TextWrap::None);
        let c = self.area.root.context();
        if scene == focus_ring_capture::CASE {
            focus_ring_capture::register(ctx, self.id(), self.area.root.inner.viewport.id())?;
        }
        let viewport_handle = self.area.root.inner.viewport.interaction_handle();
        let status = State::new(serde_json::to_string(&json!({"offset":[0.,0.]}))?);
        let output = status.clone();
        let latest = StateCell::new(c.snapshot()?);
        let activity = StateCell::new(c.activity()?);
        let a = activity.clone();
        let latest_out = latest.clone();
        let viewport = viewport_handle.clone();
        self.watches.push(c.watch_scroll(move |s| {
            latest_out.set(s);
            output.set(status_value(s, a.get_val(), viewport.is_tab_stop()));
        }));
        let output = status.clone();
        self.watches.push(c.watch_activity(move |a| {
            activity.set(a);
            output.set(status_value(
                latest.get_val(),
                a,
                viewport_handle.is_tab_stop(),
            ));
        }));
        self.status
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .automation_id("status")
            .semantic_value(&status);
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
        let (w, h) = (content_width.clone(), content_height.clone());
        self.actions.shrink.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Shrink",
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
                content_width.set(Dimension::length(initial.0));
                content_height.set(Dimension::length(initial.1));
                Ok(())
            }),
        )?;
        self.actions.resize.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Resize",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                width.set(Dimension::length(300.));
                height.set(Dimension::length(190.));
                Ok(())
            }),
        )?;
        self.actions
            .root
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(216.))
            .flex_direction(flex_row())
            .gap(px(8.));
        for (button, id) in [
            (&mut self.actions.move_button, "move"),
            (&mut self.actions.shrink, "shrink"),
            (&mut self.actions.grow, "grow"),
            (&mut self.actions.resize, "resize"),
        ] {
            button.automation_id(id);
        }
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct ScrollApp {
    window: Window<Scene>,
}
fn status_value(
    s: gfx_ui_shadcn::scroll_area::ScrollAreaSnapshot,
    a: gfx_ui_shadcn::scroll_area::ScrollActivity,
    tab: bool,
) -> String {
    serde_json::to_string(&json!({"offset":[s.offset.0,s.offset.1],"viewport":[s.viewport.0,s.viewport.1],"content":[s.content.0,s.content.1],"tabIndex":if tab {0}else{-1},"activity":{"hovering":a.hovering,"x":a.scrolling_x,"y":a.scrolling_y,"scrolling":a.scrolling_x||a.scrolling_y}})).unwrap()
}
async fn read(ui: &UiAutomation) -> anyhow::Result<Value> {
    let bounds = |b: gfx_ui::semantics::AutomationBounds| json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height});
    let snapshot = ui.semantics_snapshot().await?;
    let node = |id: &str| {
        snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(id))
    };
    let v = node("viewport").ok_or_else(|| anyhow::anyhow!("Missing viewport"))?;
    let content = node("content").ok_or_else(|| anyhow::anyhow!("Missing content"))?;
    let status = node("status").ok_or_else(|| anyhow::anyhow!("Missing scroll state"))?;
    let Some(AutomationValue::Text(status)) = status.value.as_ref() else {
        anyhow::bail!("missing scroll state")
    };
    let status: Value = serde_json::from_str(status)?;
    let mut bars = Vec::new();
    for axis in ["vertical", "horizontal"] {
        bars.push(if let Some(bar) = node(axis).filter(|n| n.visible) {
            let thumb = node(&format!("{axis}-thumb"))
                .ok_or_else(|| anyhow::anyhow!("Missing visible thumb"))?;
            json!({"box":bounds(bar.bounds),"thumb":bounds(thumb.bounds)})
        } else {
            Value::Null
        });
    }
    Ok(
        json!({"viewport":bounds(v.bounds),"content":bounds(content.bounds),"offset":status["offset"],"tabIndex":status["tabIndex"],"focused":v.focused,"vertical":bars[0],"horizontal":bars[1],"activity":status["activity"]}),
    )
}
async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, scene) = choice();
    if scene.starts_with("activity-") {
        return activity_capture::capture(ui, style, mode, scene).await;
    }
    if scene == focus_ring_capture::CASE {
        return focus_ring_capture::capture(ui, style, mode).await;
    }
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    ui.wait_for_id("area").visible().await?;
    let mut phases = Vec::new();
    for op in [
        "initial", "move", "focus", "end", "track", "drag", "shrink", "grow", "resize",
    ] {
        match op {
            "move" | "shrink" | "grow" | "resize" => ui.find_by_id(op).await?.click().await?,
            "focus" => {
                ui.find_by_id("viewport")
                    .await?
                    .focus_with_visibility(false)
                    .await?
            }
            "end" => ui.press_key(Key::Named(NamedKey::End)).await?,
            "track" => {
                let snapshot = ui.semantics_snapshot().await?;
                if let Some(b) = snapshot
                    .nodes
                    .iter()
                    .find(|n| n.automation_id.as_deref() == Some("vertical") && n.visible)
                {
                    ui.click(
                        (
                            b.bounds.x + b.bounds.width / 2.,
                            b.bounds.y + 35_f32.min(b.bounds.height / 3.),
                        ),
                        MouseButton::Left,
                    )
                    .await?;
                }
            }
            "drag" => {
                let snapshot = ui.semantics_snapshot().await?;
                if snapshot
                    .nodes
                    .iter()
                    .any(|n| n.automation_id.as_deref() == Some("vertical") && n.visible)
                {
                    let t = ui
                        .find_by_id("vertical-thumb")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    ui.drag(
                        (t.x + t.width / 2., t.y + t.height / 2.),
                        (t.x + t.width / 2., t.y + t.height / 2. + 18.),
                        8,
                    )
                    .await?;
                }
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let frame = format!("{prefix}-{op}.png");
        ui.screenshot_full().await?.save(&frame)?;
        phases.push(json!({"op":op,"frame":frame,"state":read(&ui).await?}));
    }
    let reference = if scene.starts_with("styled-") {
        "tests/fixtures/scroll-area-style-browser.json"
    } else {
        "tests/fixtures/scroll-area-browser.json"
    };
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"scene":scene,"phases":phases,"capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(reference)?)),"full_component_parity":false}),
        )?,
    )?;
    Ok(())
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area".into(),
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
            AutomationScenario::new("scroll-area")
                .step("Actual viewport, rail and thumb interactions", capture),
        );
    }
    AppRunner::new(ScrollApp { window }).run(())
}
