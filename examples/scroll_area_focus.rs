//! Observes real focus delivery, scroll offsets and focused bounds for the pinned Scroll Area.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        lib::{
            peniko::kurbo::Affine,
            taffy::{Dimension, Display},
        },
        macros::{app, component},
        prelude::*,
        semantics::{AutomationBounds, AutomationNode, AutomationSnapshot, AutomationValue},
        var::{StateCell, WatchHandle},
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::time::Duration;

#[path = "support/scroll_area_keyboard.rs"]
mod keyboard;
#[path = "support/scroll_area_keyboard_wheel.rs"]
mod keyboard_wheel;

const FIXTURES: &str = include_str!("../tests/fixtures/scroll-area-focus-cases.json");
const REFERENCE: &str = "tests/fixtures/scroll-area-focus-browser.json";
const TOUCH_CASES: &str = include_str!("../tests/fixtures/scroll-area-touch-cases.json");
const FLING_CASES: &str = include_str!("../tests/fixtures/scroll-area-fling-cases.json");
const WHEEL_CASES: &str = include_str!("../tests/fixtures/scroll-area-wheel-cases.json");
const SEQUENCE_FLING_CASES: &str =
    include_str!("../tests/fixtures/scroll-area-sequence-fling-cases.json");
const SEQUENCE_CASES: &str = include_str!("../tests/fixtures/scroll-area-sequence-cases.json");

fn choice() -> (String, String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
        std::env::var("SHADCN_FOCUS_CASE").unwrap_or_else(|_| "far".into()),
    )
}

fn fixture(case: &str) -> anyhow::Result<Value> {
    serde_json::from_str::<Vec<Value>>(FIXTURES)?
        .into_iter()
        .find(|fixture| fixture["name"] == case)
        .ok_or_else(|| anyhow::anyhow!("Unknown Scroll Area focus case: {case}"))
}

fn dimensions<const N: usize>(values: &Value) -> [f32; N] {
    std::array::from_fn(|index| values[index].as_f64().unwrap() as f32)
}

#[component(hierarchy:root {target})]
struct InnerBody {
    #[child]
    root: Rect,
    #[child]
    target: Button,
}

#[component(hierarchy:root {target inner})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    target: Button,
    #[child]
    inner: ScrollArea<InnerBody>,
}

#[component(hierarchy:root {scope setup interrupt peer})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    scope: DirectionProvider<ScrollArea<Body>>,
    #[child]
    setup: Button,
    #[child]
    interrupt: Button,
    #[child]
    peer: ScrollArea<Rect>,
    #[default(Vec::new())]
    activity_watches: Vec<WatchHandle>,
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
    direction: Direction,
    name: &str,
    bounds: [f32; 4],
) -> anyhow::Result<()> {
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
            direction,
            horizontal_scrollbar: true,
            ..Default::default()
        },
    )?;
    area.inner.viewport.automation_id(name);
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, case) = choice();
        let mixed = keyboard_wheel::selected_case()?;
        let keyboard_operation = std::env::var("SHADCN_SCROLL_KEYBOARD").ok();
        let nested_space = keyboard_operation
            .as_deref()
            .and_then(keyboard::nested_space);
        let fixture = fixture(mixed.as_ref().map_or(
            if nested_space.is_some() {
                "nested"
            } else {
                &case
            },
            keyboard_wheel::fixture,
        ))?;
        let touch = std::env::var("SHADCN_SCROLL_TOUCH")
            .ok()
            .map(|id| {
                for cases in [
                    TOUCH_CASES,
                    FLING_CASES,
                    WHEEL_CASES,
                    SEQUENCE_CASES,
                    SEQUENCE_FLING_CASES,
                ] {
                    if let Some(case) = serde_json::from_str::<Vec<Value>>(cases)?
                        .into_iter()
                        .find(|case| case["id"] == id)
                    {
                        return Ok(case);
                    }
                }
                anyhow::bail!("Unknown touch case {id}")
            })
            .transpose()?;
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
        let dir = if fixture["rtl"] == true {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        self.root
            .display(Display::Block)
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.scope.configure(ctx, Some(&StateCell::new(dir)))?;
        let area = &mut self.scope.root;
        configure_area(area, ctx, &theme, dir, "outer", [24., 24., 240., 160.])?;
        let scroll = area.context();
        let body = area.content_mut();
        body.root
            .display(Display::Block)
            .width(px(fixture["contentWidth"].as_f64().unwrap_or(360.) as f32))
            .height(px(520.))
            .automation_id("outer-body");
        let nested = fixture["nested"] == true;
        let inner_height = StateCell::new(Dimension::length(104.));
        let inner_scroll = body.inner.context();
        body.target.visible(!nested);
        body.inner.visible(nested);
        let target = if nested {
            configure_area(
                &mut body.inner,
                ctx,
                &theme,
                dir,
                "inner",
                [164., 200., 140., 104.],
            )?;
            body.inner.height(&inner_height);
            let inner = body.inner.content_mut();
            inner
                .root
                .display(Display::Block)
                .width(px(300.))
                .height(px(360.))
                .automation_id("inner-body");
            &mut inner.target
        } else {
            &mut body.target
        };
        let activation = gfx_ui::var::State::new("0".to_owned());
        let presses = activation.clone();
        let keyboard = keyboard_operation.is_some();
        let events = if touch.is_some() || keyboard {
            let count = std::cell::Cell::new(0);
            ButtonEvents::new(move |_| {
                count.set(count.get() + 1);
                presses.set(count.get().to_string());
                Ok(())
            })
        } else {
            ButtonEvents::default()
        };
        target.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Run",
                ..Default::default()
            },
            ButtonEvents {
                on_activate: events.on_activate.clone(),
            },
        )?;
        place(target.as_mut(), dimensions(&fixture["target"]));
        target
            .min_width(px(0.))
            .min_height(px(0.))
            .pad(px(0.))
            .automation_id("target");
        if !fixture["translate"].is_null() {
            let [x, y] = dimensions::<2>(&fixture["translate"]);
            target
                .root
                .translate(Affine::translate((f64::from(x), f64::from(y))));
        }
        let target_id = target.id();
        let resize = fixture["action"] == "resize";
        let [x, y] = if let Some(touch) = &touch {
            dimensions(&touch["outer"])
        } else if let Some(case) = &mixed {
            if case["outer"].is_null() {
                [50., 100.]
            } else {
                dimensions(&case["outer"])
            }
        } else if let Some(case) = &nested_space {
            [0., case.before[0]]
        } else if keyboard {
            [50., 100.]
        } else if fixture["start"].is_null() {
            [0., 0.]
        } else {
            dimensions(&fixture["start"])
        };
        let start_inner = touch
            .as_ref()
            .or(mixed.as_ref())
            .and_then(|case| (!case["inner"].is_null()).then(|| dimensions::<2>(&case["inner"])))
            .or(nested_space.map(|case| [0., case.before[1]]));
        let start_peer = touch
            .as_ref()
            .and_then(|touch| (!touch["peer"].is_null()).then(|| dimensions::<2>(&touch["peer"])));
        let peer_scroll = self.peer.context();
        self.peer.visible(start_peer.is_some());
        if start_peer.is_some() {
            configure_area(
                &mut self.peer,
                ctx,
                &theme,
                dir,
                "peer",
                [310., 30., 150., 140.],
            )?;
            self.peer
                .content_mut()
                .width(px(230.))
                .height(px(500.))
                .automation_id("peer-body");
        }
        let scroll_for_activity = scroll.clone();
        let inner_for_activity = nested.then(|| inner_scroll.clone());
        self.setup.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Start",
                ..Default::default()
            },
            ButtonEvents::new(move |event| {
                if resize {
                    inner_height.set(Dimension::length(154.));
                    anyhow::ensure!(
                        event.request_focus_with_visibility(target_id, false),
                        "Focus target unavailable"
                    );
                } else {
                    scroll.scroll_to(x, y)?;
                    if let Some([x, y]) = start_inner {
                        inner_scroll.scroll_to(x, y)?;
                    }
                    if let Some([x, y]) = start_peer {
                        peer_scroll.scroll_to(x, y)?;
                    }
                }
                Ok(())
            }),
        )?;
        self.setup
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(224.))
            .automation_id("setup");
        if touch.is_some() || keyboard {
            self.setup.root.semantic_value(&activation);
        }
        if mixed.is_some() {
            self.activity_watches = keyboard_wheel::observe_activity(
                &mut self.setup.root,
                scroll_for_activity,
                inner_for_activity,
            );
        }
        if touch
            .as_ref()
            .is_some_and(|touch| !touch["wheel"].is_null())
        {
            let value = gfx_ui::var::State::new("0".to_owned());
            let count = std::rc::Rc::new(std::cell::Cell::new(0));
            for listener in [body.root.as_mut(), self.peer.content_mut()] {
                let value = value.clone();
                let count = count.clone();
                listener.on_wheel(ctx, move |_| {
                    count.set(count.get() + 1);
                    value.set(count.get().to_string());
                    Ok(())
                });
            }
            self.setup.root.semantic_value(&value);
        }
        let interrupt_button = touch
            .as_ref()
            .is_some_and(|touch| touch["interruptButton"] == true);
        self.interrupt.visible(interrupt_button);
        if interrupt_button {
            self.interrupt.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Activate",
                    ..Default::default()
                },
                events,
            )?;
            place(self.interrupt.as_mut(), [310., 190., 60., 30.]);
        }
        Ok(())
    }
}

fn node<'a>(frame: &'a AutomationSnapshot, id: &str) -> anyhow::Result<&'a AutomationNode> {
    frame
        .nodes
        .iter()
        .find(|node| node.automation_id.as_deref() == Some(id))
        .ok_or_else(|| anyhow::anyhow!("Focus fixture did not publish {id}"))
}

fn offset(view: AutomationBounds, body: AutomationBounds, rtl: bool) -> [f32; 2] {
    let x = if rtl {
        (view.x + view.width) - (body.x + body.width)
    } else {
        view.x - body.x
    };
    [x, view.y - body.y]
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, case) = choice();
    if let Some(mixed) = keyboard_wheel::selected_case()? {
        let fixture = fixture(keyboard_wheel::fixture(&mixed))?;
        return keyboard_wheel::capture(ui, &style, &mode, &mixed, fixture["rtl"] == true).await;
    }
    if let Ok(operation) = std::env::var("SHADCN_SCROLL_KEYBOARD") {
        if let Some(case) = keyboard::nested_space(&operation) {
            return keyboard::capture_nested_space(ui, &operation, case).await;
        }
        let fixture = fixture(&case)?;
        return keyboard::capture(ui, &style, &mode, &operation, fixture["rtl"] == true).await;
    }
    let fixture = fixture(&case)?;
    let scene = format!("focus-{case}");
    let prefix = format!("artifacts/native-scroll-area-{style}-{mode}-{scene}");
    let record = |op: &'static str| {
        let ui = ui.clone();
        let fixture = &fixture;
        let prefix = &prefix;
        async move {
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let report = ui.semantics_snapshot().await?;
            let target = node(&report, "target")?;
            let b = target.bounds;
            let rtl = fixture["rtl"] == true;
            let outer = offset(
                node(&report, "outer")?.bounds,
                node(&report, "outer-body")?.bounds,
                rtl,
            );
            let inner = if fixture["nested"] == true {
                Some(offset(
                    node(&report, "inner")?.bounds,
                    node(&report, "inner-body")?.bounds,
                    rtl,
                ))
            } else {
                None
            };
            let frame = format!("{prefix}-{op}.png");
            ui.screenshot_full().await?.save(&frame)?;
            Ok::<_, anyhow::Error>(json!({
                "op":op,"frame":frame,"state":{"focused":target.focused,"target":[b.x,b.y,b.width,b.height],"outer":outer,"inner":inner}
            }))
        }
    };
    ui.wait_for_id("setup").visible().await?;
    let setup = ui.find_by_id("setup").await?;
    if fixture["action"] != "resize" {
        setup.click().await?;
    }
    let initial = record("initial").await?;
    let target = ui.find_by_id("target").await?;
    match fixture["action"].as_str() {
        Some("resize") => setup.click().await?,
        Some("tab") => {
            ui.find_by_id("outer")
                .await?
                .focus_with_visibility(false)
                .await?;
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
        }
        Some("pointer") => {
            let [x, y, _, _] = dimensions::<4>(&initial["state"]["target"]);
            ui.click((x + 8., y + 3.), MouseButton::Left).await?;
        }
        _ => target.focus_with_visibility(false).await?,
    }
    let focused = record("focused").await?;
    anyhow::ensure!(
        focused["state"]["focused"] == true,
        "Focus did not reach {case}"
    );
    target
        .focus_with_visibility(fixture["action"] == "tab")
        .await?;
    let repeated = record("repeat").await?;
    std::fs::write(
        format!("{prefix}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"scene":scene,"phases":[initial,focused,repeated],
            "capture_completed":true,"reference_sha256":format!("{:x}",Sha256::digest(std::fs::read(REFERENCE)?))
        }))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct FocusApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native Scroll Area focus".into(),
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
            AutomationScenario::new("scroll-area-focus")
                .step("Committed descendant focus", capture),
        );
    }
    AppRunner::new(FocusApp { window }).run(())
}
