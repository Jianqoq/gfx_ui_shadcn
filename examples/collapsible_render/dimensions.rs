use gfx_ui_shadcn::{
    collapsible::{CollapsibleContentContext, CollapsiblePanelKeyframes},
    gfx_ui::{
        Color, Command,
        automation::UiAutomation,
        build::{BuildContext, Widget},
        elements::DynSlot,
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::Dimension,
        motion::{
            Ease, MotionPolicy,
            binding::{BindingId, property::Keyframe},
        },
        props::BorderWidths,
        semantics::{AutomationValue, SemanticValue},
        var::{DerivedCell, StateCell, VariableCell},
    },
};
use serde_json::{Value, json};
use std::time::Duration;

const DURATION: Duration = Duration::from_secs(4);

fn bind(
    ctx: &mut BuildContext,
    owner: ElementId,
    from: VariableCell<f32>,
    to: VariableCell<f32>,
    height: &StateCell<Dimension>,
) -> BindingId {
    let height = height.clone();
    ctx.motion_manager
        .binding(owner, DURATION)
        .easing(Ease::Linear)
        .property(
            [
                Keyframe {
                    time: 0.0,
                    value: from,
                },
                Keyframe {
                    time: 1.0,
                    value: to,
                },
            ],
            move |value| height.set_if_changed(Dimension::length(value)),
        )
        .build()
}

pub(super) fn configure(
    ctx: &mut BuildContext,
    command_scope: ElementId,
    surface: &mut DynSlot,
    panel: &CollapsibleContentContext,
    body_height: StateCell<Dimension>,
) -> anyhow::Result<()> {
    let owner = surface.id();
    let height = StateCell::new(Dimension::auto());
    let width = StateCell::new(Dimension::length(176.0));
    let measured = panel.keyframe_dimensions_source()?;
    surface
        .width(&width)
        .height(&height)
        .flex_shrink(0.0)
        .clip_children(true);
    surface
        .surface_mut()
        .border_widths(BorderWidths::all(2.0))
        .border_color(Color::rgb(82, 98, 122));
    let extent = DerivedCell::computed_eq([measured.dependency()], {
        let measured = measured.clone();
        move || measured.get_val().map_or(0.0, |size| size.height + 4.0)
    });
    let enter = bind(ctx, owner, 0.0.into(), (&extent).into(), &height);
    let exit = bind(ctx, owner, (&extent).into(), 0.0.into(), &height);
    ctx.on_unmount(owner, move |_| {
        drop(extent);
        Ok(())
    })?;
    surface.semantic_value(SemanticValue::computed(move || match measured.get_val() {
        Some(size) => AutomationValue::Text(
            json!({
                "width": format!("{}px", size.width),
                "height": format!("{}px", size.height),
            })
            .to_string(),
        ),
        None => AutomationValue::Text(String::from(r#"{"width":"auto","height":"auto"}"#)),
    }));
    panel.configure_keyframes(
        ctx,
        &StateCell::new(MotionPolicy::Animated(DURATION)),
        CollapsiblePanelKeyframes {
            enter: &[enter],
            exit: &[exit],
        },
        move |_| height.set_if_changed(Dimension::auto()),
    )?;

    let body = body_height.clone();
    ctx.register_command(
        command_scope,
        &Command::new("dimensions.grow", "Grow measured content", move |_| {
            width.set_if_changed(Dimension::length(196.0));
            body.set_if_changed(Dimension::length(65.0));
            Ok(())
        }),
    )?;
    ctx.register_command(
        command_scope,
        &Command::new("dimensions.tall", "Grow content during exit", move |_| {
            body_height.set_if_changed(Dimension::length(78.0));
            Ok(())
        }),
    )?;
    for (name, track, finish) in [
        ("entering", enter, false),
        ("open", enter, true),
        ("exiting", exit, false),
        ("closed", exit, true),
    ] {
        ctx.register_command(
            command_scope,
            &Command::new(format!("dimensions.{name}"), name, move |event| {
                let ctx = event.build_context()?;
                if !finish {
                    ctx.motion_manager.pause_animation(track);
                }
                ctx.motion_manager.get_mut(track).unwrap().seek(if finish {
                    DURATION
                } else {
                    DURATION / 2
                });
                if finish {
                    ctx.motion_manager.resume_animation(track);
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
    let browser: Value = serde_json::from_slice(&std::fs::read(
        "artifacts/browser-collapsible-keyframe-dimensions.json",
    )?)?;
    let toggle = ui.wait_for_id("toggle").visible().await?;
    for (action, command) in [
        ("entering", "entering"),
        ("editedDuringEntry", "grow"),
        ("open", "open"),
        ("exiting", "exiting"),
        ("editedDuringExit", "tall"),
        ("closed", "closed"),
    ] {
        let expected = &browser[action];
        if matches!(action, "entering" | "exiting") {
            ui.click(
                toggle.snapshot().await?.bounds.center().unwrap(),
                MouseButton::Left,
            )
            .await?;
            ui.wait_for_id("panel")
                .value_contains(format!(r#""height":{}"#, expected["height"]))
                .await?;
        }
        ui.invoke_command(format!("dimensions.{command}")).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let node = snapshot
            .unique_node_by_automation_id("panel")
            .filter(|node| node.visible);
        let actual = if let Some(node) = node {
            let Some(AutomationValue::Text(serialized)) = node.value.as_ref() else {
                anyhow::bail!("Missing dimension variables on the Panel at {action}");
            };
            let mut value: Value = serde_json::from_str(serialized)?;
            value["displayed"] = json!(node.bounds.height);
            value
        } else {
            json!({ "width": "auto", "height": "auto", "displayed": 0 })
        };
        for (key, observed) in actual.as_object().unwrap() {
            let reference = &expected[key];
            let matches = match (observed.as_f64(), reference.as_f64()) {
                (Some(native), Some(browser)) => (native - browser).abs() < 0.002,
                _ => observed == reference,
            };
            anyhow::ensure!(
                matches,
                "{action} {key}: DX12 {observed}, Chromium {reference}"
            );
        }
        if action == "exiting" {
            ui.screenshot_full()
                .await?
                .save("artifacts/native-collapsible-keyframe-dimensions.png")?;
        }
    }
    println!("6 authored keyframe dimension states match Chromium");
    Ok(())
}
