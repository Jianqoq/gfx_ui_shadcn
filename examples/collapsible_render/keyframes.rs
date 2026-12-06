use gfx_ui_shadcn::{
    collapsible::{CollapsibleContentContext, CollapsiblePanelKeyframes},
    gfx_ui::{
        Command,
        automation::UiAutomation,
        build::{BuildContext, Widget},
        elements::DynSlot,
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::LengthPercentageAuto,
        motion::{
            Ease, MotionPolicy,
            binding::{BindingId, BindingState, property::Keyframe},
        },
        semantics::{AutomationValue, SemanticValue},
        var::StateCell,
    },
};
use serde_json::{Value, json};
use std::time::Duration;

const FADE: Duration = Duration::from_secs(2);
const SLIDE: Duration = Duration::from_secs(4);

fn bind(
    ctx: &mut BuildContext,
    owner: ElementId,
    duration: Duration,
    values: [f32; 3],
    publish: impl Fn(f32) + 'static,
) -> BindingId {
    ctx.motion_manager
        .binding(owner, duration)
        .easing(Ease::Linear)
        .property(
            [0.0, 0.5, 1.0]
                .into_iter()
                .zip(values)
                .map(|(time, value)| Keyframe {
                    time,
                    value: value.into(),
                }),
            publish,
        )
        .build()
}

pub(super) fn configure(
    ctx: &mut BuildContext,
    command_scope: ElementId,
    surface: &mut DynSlot,
    panel: &CollapsibleContentContext,
) -> anyhow::Result<()> {
    let owner = surface.id();
    let opacity = StateCell::new(1.0);
    let margin = StateCell::new(LengthPercentageAuto::length(0.0));
    surface.margin_left(&margin).group_opacity(true);
    surface.surface_mut().opacity(&opacity);
    let report = opacity.clone();
    surface.semantic_value(SemanticValue::computed(move || {
        AutomationValue::Number(f64::from(report.get_val()))
    }));
    let publish_opacity = {
        let opacity = opacity.clone();
        move |value| opacity.set_if_changed(value)
    };
    let enter = bind(ctx, owner, FADE, [0.2, 0.6, 1.0], publish_opacity.clone());
    let fade = bind(ctx, owner, FADE, [1.0, 0.4, 0.0], publish_opacity);
    let position = margin.clone();
    let slide = bind(ctx, owner, SLIDE, [0.0, 8.0, 24.0], move |value| {
        position.set_if_changed(LengthPercentageAuto::length(value));
    });
    panel.configure_keyframes(
        ctx,
        &StateCell::new(MotionPolicy::Animated(FADE)),
        CollapsiblePanelKeyframes {
            enter: &[enter],
            exit: &[fade, slide],
        },
        move |_| {
            opacity.set_if_changed(1.0);
            margin.set_if_changed(LengthPercentageAuto::length(0.0));
        },
    )?;
    // Read fixed playheads through Motion for reproducible snapshots of the real window.
    for (label, samples) in [
        (
            "half-exit",
            vec![(fade, FADE / 2, false), (slide, SLIDE / 2, false)],
        ),
        ("short-end", vec![(fade, FADE, true)]),
        ("reverse", vec![(enter, Duration::ZERO, false)]),
        ("half-entry", vec![(enter, FADE / 2, false)]),
        ("open", vec![(enter, FADE, true)]),
        ("closed", vec![(fade, FADE, true), (slide, SLIDE, true)]),
        ("remounted", vec![(enter, FADE, true)]),
    ] {
        ctx.register_command(
            command_scope,
            &Command::new(format!("keyframes.{label}"), label, move |event| {
                let ctx = event.build_context()?;
                for (id, time, finish) in &samples {
                    anyhow::ensure!(
                        ctx.motion_manager.get(*id).is_some_and(|track| matches!(
                            track.state(),
                            BindingState::Running | BindingState::Paused
                        )),
                        "Expected a running or paused track for {label}"
                    );
                    if !*finish {
                        ctx.motion_manager.pause_animation(*id);
                    }
                    ctx.motion_manager.get_mut(*id).unwrap().seek(*time);
                    if *finish {
                        ctx.motion_manager.resume_animation(*id);
                    }
                }
                ctx.motion_manager.update_animations()?;
                event.request_redraw();
                Ok(())
            }),
        )?;
    }
    Ok(())
}

pub(super) async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let browser = std::fs::read("artifacts/browser-collapsible-keyframes.json")?;
    let states: Vec<Value> = serde_json::from_slice(&browser)?;
    ui.wait_for_id("panel").visible().await?;
    let trigger = ui.find_by_id("toggle").await?;
    for expected in &states {
        let action = expected["action"].as_str().unwrap();
        if matches!(action, "half-exit" | "reverse" | "closed" | "remounted") {
            let button = trigger.snapshot().await?.bounds.center().unwrap();
            ui.click(button, MouseButton::Left).await?;
            // A real Motion sample distinguishes the start of playback from the root phase
            // change, which happens earlier in the close/reopen transaction.
            let lower = if matches!(action, "reverse" | "remounted") {
                0.1
            } else {
                0.0
            };
            ui.wait_for_id("panel").value_in_range(lower, 0.95).await?;
        }
        if action != "initial" {
            ui.invoke_command(format!("keyframes.{action}")).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let root = snapshot.unique_node_by_automation_id("root").unwrap();
        let toggle = snapshot.unique_node_by_automation_id("toggle").unwrap();
        let panel = snapshot
            .unique_node_by_automation_id("panel")
            .filter(|node| node.visible);
        let opacity = panel.and_then(|node| match node.value {
            Some(AutomationValue::Number(value)) => Some(value),
            _ => None,
        });
        let Some(AutomationValue::Text(mounts)) = &root.value else {
            anyhow::bail!("Missing authored body mount count");
        };
        let actual = json!({
            "action": action, "expanded": toggle.expanded, "present": panel.is_some(),
            "opacity": opacity, "x": panel.map(|node| node.bounds.x),
            "mounts": mounts.parse::<u32>()?,
        });
        for (key, value) in actual.as_object().unwrap() {
            let target = &expected[key];
            let matches = match (value.as_f64(), target.as_f64()) {
                (Some(value), Some(target)) => (value - target).abs() < 0.002,
                _ => value == target,
            };
            anyhow::ensure!(matches, "{action} {key}: DX12 {value}, Chromium {target}");
        }
        if action == "half-exit" {
            ui.screenshot_full()
                .await?
                .save("artifacts/native-collapsible-keyframes.png")?;
        }
    }
    println!("{} authored keyframe states match Chromium", states.len());
    Ok(())
}
