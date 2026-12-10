//! Actual-window comparison of element, cursor-line and cursor-point clipping.
use gfx_ui_shadcn::{
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::LengthPercentageAuto,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        var::{State, StateCell, batch},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    tooltip::*,
};
use serde_json::Value;
use std::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

static POPUP_HITS: AtomicUsize = AtomicUsize::new(0);
const CUTS: [(i32, i32); 6] = [
    (100, 160),
    (205, 160),
    (100, 205),
    (225, 160),
    (100, 222),
    (380, 270),
];

fn input(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_owned())
}

#[component(hierarchy:root {clip {trigger} tooltip status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    clip: Rect,
    #[child]
    trigger: TooltipTrigger,
    #[child]
    tooltip: Tooltip,
    #[child]
    status: Text,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(
            if input("SHADCN_MODE", "light") == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if input("SHADCN_STYLE", "nova") == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);

        let clip_x = StateCell::new(LengthPercentageAuto::length(100.0));
        let clip_y = StateCell::new(LengthPercentageAuto::length(160.0));
        let anchor_x = StateCell::new(LengthPercentageAuto::length(40.0));
        let anchor_y = StateCell::new(LengthPercentageAuto::length(20.0));
        self.clip
            .position(absolute())
            .inset_left(&clip_x)
            .inset_top(&clip_y)
            .width(px(350.0))
            .height(px(190.0));
        self.clip.clip_children(true);
        let axis = match input("SHADCN_CLIP_CASE", "none").as_str() {
            "x" => TooltipCursorAxis::X,
            "y" => TooltipCursorAxis::Y,
            "both" | "keyboard" => TooltipCursorAxis::Both,
            _ => TooltipCursorAxis::None,
        };
        let open = StateCell::new(false);
        let status = State::new(String::new());
        self.status
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("anchor-status")
            .semantic_value(&status);
        self.tooltip.configure::<Text, _>(
            ctx,
            &theme,
            &TooltipState::controlled(open.clone()),
            TooltipProps {
                track_cursor_axis: axis,
                ..Default::default()
            },
            TooltipEvents::new(move |value, _| {
                if value {
                    open.set_if_changed(true);
                }
                Ok(())
            }),
            move |content, ctx, _| {
                content.inner.popup.automation_id("popup");
                content
                    .inner
                    .popup
                    .on_mouse_down(ctx, MouseButton::Left, |_| {
                        POPUP_HITS.fetch_add(1, Ordering::Relaxed);
                        Ok(())
                    });
                content
                    .body_mut()
                    .text("Retained cursor content".to_owned());
                let status = status.clone();
                let watch = content.placement().watch(move |placement| {
                    status.set(placement.map_or_else(String::new, |p| {
                        format!(
                            "{}:{}",
                            if p.side == Side::Top { "top" } else { "bottom" },
                            p.anchor_hidden
                        )
                    }));
                });
                ctx.on_unmount(content.popup_id(), move |_| {
                    drop(watch);
                    Ok(())
                })?;
                Ok(())
            },
        )?;
        self.trigger.configure(
            ctx,
            &theme,
            &self.tooltip.context(),
            TooltipTriggerProps {
                options: TooltipTriggerOptions {
                    delay: Some(Duration::ZERO),
                    close_delay: Some(Duration::from_millis(250)),
                    ..Default::default()
                },
                ..TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Cursor target",
                    ..Default::default()
                })
            },
            TooltipActionEvents::default(),
        )?;
        self.trigger
            .position(absolute())
            .inset_left(&anchor_x)
            .inset_top(&anchor_y)
            .width(px(220.0))
            .height(px(70.0))
            .automation_id("trigger");
        for (x, y) in CUTS {
            let (clip_x, clip_y, anchor_x, anchor_y) = (
                clip_x.clone(),
                clip_y.clone(),
                anchor_x.clone(),
                anchor_y.clone(),
            );
            self.root.register_command(
                ctx,
                &Command::new(
                    format!("clip-at-{x}-{y}"),
                    "Move the ancestor clip",
                    move |_| {
                        batch(|| {
                            clip_x.set(LengthPercentageAuto::length(x as f32));
                            clip_y.set(LengthPercentageAuto::length(y as f32));
                            anchor_x.set(LengthPercentageAuto::length(140.0 - x as f32));
                            anchor_y.set(LengthPercentageAuto::length(180.0 - y as f32));
                        });
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

fn scenario() -> AutomationScenario {
    AutomationScenario::new("native-tooltip-clipping").step("source clipping", |ui| async move {
        let (style, mode, kind) = (
            input("SHADCN_STYLE", "nova"),
            input("SHADCN_MODE", "light"),
            input("SHADCN_CLIP_CASE", "none"),
        );
        let fixtures: Vec<Value> = serde_json::from_str(include_str!(
            "../tests/fixtures/tooltip-clipping-browser.json"
        ))?;
        let expected = fixtures
            .iter()
            .find(|case| case["style"] == style && case["mode"] == mode && case["kind"] == kind)
            .ok_or_else(|| anyhow::anyhow!("missing Chromium clip case {style}/{mode}/{kind}"))?;
        ui.wait_for_id("trigger").visible().await?;
        if kind == "keyboard" {
            ui.move_mouse((740.0, 560.0)).await?;
            ui.find_by_id("trigger").await?.focus().await?;
        } else {
            ui.move_mouse((205.0, 205.0)).await?;
        }
        ui.wait_for_id("popup").visible().await?;
        let popup = ui.find_by_id("popup").await?;
        let id = popup.snapshot().await?.id;
        let mut largest: f64 = 0.0;
        let states = expected["states"].as_array().unwrap();
        for reading in states {
            let [x, y] = std::array::from_fn(|i| reading["cut"][i].as_i64().unwrap());
            let side = reading["side"].as_str().unwrap();
            let hidden = reading["hidden"].as_bool().unwrap();
            ui.invoke_command(format!("clip-at-{x}-{y}")).await?;
            if let Some(point) = reading["pointer"].as_array() {
                ui.move_mouse((
                    point[0].as_f64().unwrap() as f32,
                    point[1].as_f64().unwrap() as f32,
                ))
                .await?;
            }
            ui.wait_for_id("anchor-status")
                .value(format!("{side}:{hidden}"))
                .await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let snapshot = popup.snapshot().await?;
            assert_eq!(snapshot.id, id, "clipping replaced the tooltip");
            assert_eq!(
                snapshot.role,
                gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::Generic
            );
            let b = snapshot.bounds;
            for (native, browser) in [b.x, b.y, b.width, b.height]
                .into_iter()
                .zip(reading["bounds"].as_array().unwrap())
            {
                largest = largest.max((f64::from(native) - browser.as_f64().unwrap()).abs());
            }
            assert!(reading["painted"] == true);
        }
        anyhow::ensure!(
            largest < 0.04,
            "{style}/{mode}/{kind} maximum delta {largest}"
        );

        // A physical click moves the cursor. Check it after the stationary measurements.
        let clipped = states.last().unwrap();
        let target = popup
            .snapshot()
            .await?
            .bounds
            .center()
            .ok_or_else(|| anyhow::anyhow!("missing hit target after clipping"))?;
        ui.click(target, MouseButton::Left).await?;
        let received = POPUP_HITS.load(Ordering::Relaxed) == 1;
        assert_eq!(
            received,
            clipped["hit"].as_bool().unwrap(),
            "{kind}: clipped popup pointer eligibility"
        );
        println!(
            "tooltip-clipping {style}/{mode}/{kind}: {} stages, max {largest}",
            states.len()
        );
        Ok(())
    })
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native shadcn Tooltip ancestor clipping".into(),
        width: 760,
        height: 580,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(1, scenario());
    }
    AppRunner::new(Demo { window }).run(())
}
