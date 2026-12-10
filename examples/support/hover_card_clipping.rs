//! Exercise the portaled popup while only the trigger's ancestor clip changes.
use super::fixture::Body;
use gfx_ui::{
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
};
use gfx_ui_shadcn::{
    hover_card::*,
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use serde_json::Value;
use std::time::Duration;

fn kind() -> String {
    super::env("SHADCN_CLIP_CASE", "inline-bottom")
}

#[component(hierarchy:root {clip {trigger} card status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    clip: Rect,
    #[child]
    trigger: HoverCardTrigger,
    #[child]
    card: HoverCard,
    #[child]
    status: Text,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(super::mode(), super::style());
        theme.motion.set(MotionPolicy::Instant);
        theme.provide_text_style(ctx, self.root.id())?;
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        let kind = kind();
        let clip_left = StateCell::new(LengthPercentageAuto::length(260.0));
        let anchor_left = StateCell::new(LengthPercentageAuto::length(20.0));
        self.clip
            .position(absolute())
            .inset_left(&clip_left)
            .inset_top(px(if kind == "inline-top" { 620.0 } else { 140.0 }))
            .width(px(340.0))
            .height(px(210.0));
        self.clip.clip_children(true);

        let status = State::new(String::new());
        self.status
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("anchor-status")
            .semantic_value(&status);
        self.card.configure::<Body, _>(
            ctx,
            &theme,
            &HoverCardState::new(true),
            HoverCardProps::default(),
            HoverCardEvents::default(),
            move |content, ctx, context| {
                content.inner.popup.automation_id("content");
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
                content.body_mut().configure(ctx, &context.theme()?)
            },
        )?;
        let rectangular = kind == "rect";
        self.trigger.configure(
            ctx,
            &theme,
            &self.card.context(),
            HoverCardTriggerProps::new(HoverCardLinkProps {
                label: if rectangular {
                    "Preview A"
                } else {
                    super::inline::LABEL
                },
                href: Some("#preview"),
                ..Default::default()
            }),
            HoverCardActionEvents::default(),
        )?;
        self.trigger
            .position(absolute())
            .inset_left(&anchor_left)
            .inset_top(px(20.0))
            .automation_id("anchor");
        if rectangular {
            self.trigger
                .width(px(120.0))
                .height(px(32.0))
                .align_items(align_center())
                .justify_content(justify_center());
        } else {
            self.trigger.width(px(188.0));
            self.trigger
                .inner
                .label
                .width(px(188.0))
                .font_size(14.0)
                .line_height(20.0);
        }
        for cut in [260, 350, 400, 440] {
            let (clip_left, anchor_left) = (clip_left.clone(), anchor_left.clone());
            self.root.register_command(
                ctx,
                &Command::new(
                    format!("clip-at-{cut}"),
                    "Move the ancestor clip",
                    move |_| {
                        batch(|| {
                            clip_left.set(LengthPercentageAuto::length(cut as f32));
                            anchor_left.set(LengthPercentageAuto::length(280.0 - cut as f32));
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
    AutomationScenario::new("native-hover-card-clipping").step("clip only", |ui| async move {
        let (style, mode, kind) = (
            super::env("SHADCN_STYLE", "nova"),
            super::env("SHADCN_MODE", "light"),
            kind(),
        );
        let source: Vec<Value> = serde_json::from_str(include_str!(
            "../../tests/fixtures/hover-card-clipping-browser.json"
        ))?;
        let expected = source
            .iter()
            .find(|case| case["kind"] == kind && case["style"] == style && case["mode"] == mode)
            .ok_or_else(|| anyhow::anyhow!("missing Chromium case {style}/{mode}/{kind}"))?;
        let mut retained = None;
        let mut largest: f64 = 0.0;
        let steps = expected["states"].as_array().unwrap();
        for (index, stage) in steps.iter().enumerate() {
            let cut = stage["cut"].as_u64().unwrap();
            let side = stage["side"].as_str().unwrap();
            let hidden = stage["hidden"].as_bool().unwrap();
            ui.invoke_command(format!("clip-at-{cut}")).await?;
            ui.wait_for_id("anchor-status")
                .value(format!("{side}:{hidden}"))
                .await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let popup = snapshot
                .unique_node_by_automation_id("content")
                .ok_or_else(|| anyhow::anyhow!("clipping removed the popup"))?;
            anyhow::ensure!(
                *retained.get_or_insert(popup.id) == popup.id,
                "clipping replaced the open popup"
            );
            let b = popup.bounds;
            for (native, browser) in [b.x, b.y, b.width, b.height]
                .into_iter()
                .zip(stage["bounds"].as_array().unwrap())
            {
                largest = largest.max((f64::from(native) - browser.as_f64().unwrap()).abs());
            }
            assert!(stage["painted"] == true && stage["hit"] == true);
            let action = snapshot
                .unique_node_by_automation_id("action")
                .and_then(|node| node.bounds.center())
                .ok_or_else(|| anyhow::anyhow!("missing visible popup action"))?;
            ui.click(action, MouseButton::Left).await?;
            ui.wait_for_id("counter")
                .value(format!("Count {}", index + 1))
                .await?;
        }
        anyhow::ensure!(
            largest < 1.0,
            "{style}/{mode}/{kind} maximum delta {largest}"
        );
        println!(
            "hover-card-clipping {style}/{mode}/{kind}: {} stages, max {largest}",
            steps.len()
        );
        Ok(())
    })
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

pub fn run() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native shadcn Hover Card ancestor clipping".into(),
        width: 960,
        height: 720,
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
