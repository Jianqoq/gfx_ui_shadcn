//! Windows DX12 Popover reference clipping and late-anchor acceptance.
#[path = "popovers/body.rs"]
mod body;

use body::Body;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::LengthPercentageAuto,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        var::{State, StateCell},
    },
    popover::*,
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use serde_json::{Value, json};
use std::{
    rc::Rc,
    sync::{
        Mutex,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

static EVENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static ACTIONS: AtomicU32 = AtomicU32::new(0);

fn late_anchor() -> bool {
    std::env::var_os("SHADCN_POPOVER_LATE_ANCHOR").is_some()
}

#[component(hierarchy:root {clip {anchors} popup status})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    clip: Rect,
    #[child]
    anchors: DynChildren,
    #[child]
    popup: Popover,
    #[child]
    status: Text,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.provide_text_style(ctx, self.root.id())?;
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.clip
            .position(absolute())
            .inset_left(px(100.0))
            .inset_top(px(80.0))
            .width(px(176.0))
            .height(px(60.0))
            .border(px(1.0))
            .automation_id("clip");
        self.clip.clip_children(true);

        let status = State::new(String::new());
        self.status
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("anchor-status")
            .semantic_value(&status);
        self.popup.configure::<Body, _>(
            ctx,
            &theme,
            &PopoverState::new(late_anchor()),
            PopoverProps::default(),
            PopoverEvents {
                on_open_change: Some(Rc::new(|open, event| {
                    let reason = match event.reason {
                        PopoverChangeReason::TriggerPress => "trigger-press",
                        PopoverChangeReason::EscapeKey => "escape-key",
                        PopoverChangeReason::FocusOut => "focus-out",
                        PopoverChangeReason::OutsidePress => "outside-press",
                        _ => "other",
                    };
                    EVENTS.lock().unwrap().push(format!("{open}:{reason}"));
                    Ok(())
                })),
                on_open_change_complete: Some(Rc::new(|open| {
                    EVENTS.lock().unwrap().push(format!("complete:{open}"));
                    Ok(())
                })),
            },
            move |content, ctx, context| {
                content.inner.popup.automation_id("content");
                let status = status.clone();
                let watch = content.placement().watch(move |placement| {
                    status.set(placement.map_or_else(String::new, |p| p.anchor_hidden.to_string()));
                });
                ctx.on_unmount(content.popup_id(), move |_| {
                    drop(watch);
                    Ok(())
                })?;
                content.body_mut().configure(
                    ctx,
                    context,
                    ButtonEvents::new(|_| {
                        ACTIONS.fetch_add(1, Ordering::Relaxed);
                        Ok(())
                    }),
                )
            },
        )?;

        let offset = StateCell::new(LengthPercentageAuto::length(10.0));
        let host = self.anchors.handle();
        let menu = self.popup.context();
        let anchor_offset = offset.clone();
        let mount = move || {
            let (menu, theme, anchor_offset) = (menu.clone(), theme.clone(), anchor_offset.clone());
            host.push_with::<PopoverTrigger<Button>, _>(move |trigger, ctx| {
                trigger.configure(
                    ctx,
                    &theme,
                    &menu,
                    PopoverTriggerProps::new(ButtonProps {
                        label: "Popover",
                        variant: ButtonVariant::Outline,
                        ..Default::default()
                    }),
                    PopoverActionEvents::default(),
                )?;
                trigger
                    .position(absolute())
                    .inset_left(px(10.0))
                    .inset_top(&anchor_offset)
                    .automation_id("anchor");
                Ok(())
            })?;
            Ok(())
        };
        if late_anchor() {
            self.root.register_command(
                ctx,
                &Command::new("popover.show-anchor", "Show trigger", move |_| mount()),
            )?;
        } else {
            mount()?;
        }
        for (name, y) in [
            ("popover.partial", 43.0),
            ("popover.ancestor", 70.0),
            ("popover.viewport", 480.0),
            ("popover.restore", 10.0),
        ] {
            let offset = offset.clone();
            self.root.register_command(
                ctx,
                &Command::new(name, "Move trigger", move |_| {
                    offset.set(LengthPercentageAuto::length(y));
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

async fn record(ui: &UiAutomation, phase: &str) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let snapshot = ui.semantics_snapshot().await?;
    let find = |id| {
        snapshot
            .nodes
            .iter()
            .find(|n| n.automation_id.as_deref() == Some(id))
    };
    let rect = |id| {
        find(id).map(|n| {
            let b = n.bounds;
            json!({"x": b.x, "y": b.y, "width": b.width, "height": b.height})
        })
    };
    let focus = snapshot
        .nodes
        .iter()
        .find(|n| n.focused)
        .and_then(|n| n.automation_id.as_deref());
    let hidden = find("anchor-status").and_then(|n| match &n.value {
        Some(AutomationValue::Text(value)) => value.parse::<bool>().ok(),
        _ => None,
    });
    let action = find("action")
        .and_then(|n| n.bounds.center())
        .ok_or_else(|| anyhow::anyhow!("missing action"))?;
    let previous = ACTIONS.load(Ordering::Relaxed);
    if (0.0..640.0).contains(&action.0) && (0.0..480.0).contains(&action.1) {
        ui.click(action, MouseButton::Left).await?;
    }
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let hit = ACTIONS.load(Ordering::Relaxed) == previous + 1;
    Ok(json!({
        "phase": phase, "anchor": rect("anchor"), "clip": rect("clip"), "popup": rect("content"),
        "expanded": find("anchor").and_then(|n| n.expanded), "anchorHidden": hidden,
        "actionHit": hit, "focus": focus, "events": &*EVENTS.lock().unwrap(),
    }))
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let mut phases = Vec::new();
    let name = if late_anchor() {
        ui.wait_for_id("action").focused(true).await?;
        ui.screenshot_full()
            .await?
            .save("artifacts/native-popover-late-anchor.png")?;
        phases.push(record(&ui, "late-absent").await?);
        ui.invoke_command("popover.show-anchor").await?;
        ui.wait_for_id("anchor").expanded(true).await?;
        ui.wait_for_id("anchor-status").value("false").await?;
        phases.push(record(&ui, "late-mount").await?);
        "late"
    } else {
        ui.wait_for_id("anchor").visible().await?;
        ui.find_by_id("anchor").await?.click().await?;
        ui.wait_for_id("action").focused(true).await?;
        phases.push(record(&ui, "visible").await?);
        for (phase, cmd, hidden) in [
            ("partially-clipped", "popover.partial", "false"),
            ("ancestor-hidden", "popover.ancestor", "true"),
            ("viewport-hidden", "popover.viewport", "true"),
            ("restored", "popover.restore", "false"),
        ] {
            ui.invoke_command(cmd).await?;
            ui.wait_for_id("anchor-status").value(hidden).await?;
            phases.push(record(&ui, phase).await?);
            if phase == "ancestor-hidden" {
                ui.screenshot_full()
                    .await?
                    .save("artifacts/native-popover-clipping.png")?;
            }
        }
        "normal"
    };
    std::fs::write(
        format!("artifacts/native-popover-clipping-{name}.json"),
        serde_json::to_string_pretty(&phases)? + "\n",
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Popover clipping".into(),
        width: 640,
        height: 480,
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
            AutomationScenario::new("native-popover-clipping")
                .step("Clip and place the anchor", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
