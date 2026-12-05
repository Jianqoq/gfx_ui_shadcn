use super::*;
use crate::style::Style;
use gfx_ui::{
    Brush,
    motion::MotionPolicy,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::time::Duration;

fn millis(value: f64) -> Duration {
    Duration::from_secs_f64(value / 1000.0)
}

fn seek_paint(toggle: &Toggle, ctx: &mut BuildContext, time: f64) {
    for id in ctx.motion_manager.get_component_animations(&toggle.id()) {
        if ctx.motion_manager.get(id).unwrap().duration.is_zero() {
            continue;
        }
        ctx.motion_manager.pause_animation(id);
        ctx.motion_manager.get_mut(id).unwrap().seek(millis(time));
    }
    ctx.motion_manager.update_animations().unwrap();
}

fn browser_shadows(shadow: &str) -> Vec<([f64; 4], u8)> {
    if shadow == "none" {
        return Vec::new();
    }
    shadow
        .split("px, ")
        .filter_map(|layer| {
            let (color, lengths) = layer.split_once(") ").unwrap();
            let alpha = if let Some((_, alpha)) = color.rsplit_once(" / ") {
                alpha.parse::<f64>().unwrap()
            } else if color.starts_with("rgba(") {
                color.rsplit_once(", ").unwrap().1.parse::<f64>().unwrap()
            } else {
                1.0
            };
            let alpha = (alpha * 255.0).round() as u8;
            (alpha != 0).then(|| {
                let lengths: Vec<f64> = lengths
                    .split_whitespace()
                    .map(|length| length.trim_end_matches("px").parse().unwrap())
                    .collect();
                (lengths.try_into().unwrap(), alpha)
            })
        })
        .collect()
}

fn assert_shadow_frame(toggle: &Toggle, sample: &serde_json::Value) {
    let expected = browser_shadows(sample["shadow"].as_str().unwrap());
    let actual = toggle.surface.get_shadows();
    assert_eq!(
        actual.len(),
        expected.len(),
        "shadow layers at {} ms: {actual:?}, expected {expected:?}",
        sample["time"]
    );
    for (layer, (expected_lengths, expected_alpha)) in actual.iter().zip(expected) {
        let native = [
            layer.shadow.offset_x,
            layer.shadow.offset_y,
            2.0 * layer.shadow.std_dev,
            layer.shadow.spread,
        ];
        for (actual, expected) in native.into_iter().zip(expected_lengths) {
            assert!(
                (f64::from(actual) - expected).abs() <= 0.000_02,
                "{} ms: native length {actual}, Chromium length {expected}",
                sample["time"]
            );
        }
        let Brush::Solid(color) = layer.color else {
            panic!("expected a solid CSS shadow")
        };
        assert!(color.a.abs_diff(expected_alpha) <= 1, "{}", sample["time"]);
    }
}

#[test]
fn toggle_native_focus_shadow_matches_browser_timing_and_survives_activation() {
    let reference: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/toggle-motion-browser.json"
    ))
    .unwrap();

    for case in reference["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| {
            // Joined items use the same focus property. Their membership and shadow-xs override
            // are additionally covered in the actual DX12 ToggleGroup fixture.
            case["variant"] != "joined"
        })
    {
        with_build_context(|ctx| {
            let mut toggle = Toggle::build(ctx).unwrap();
            let theme = Theme::default();
            if case["style"] == "vega" {
                theme.style.set(Style::Vega);
            }
            if case["mode"] == "dark" {
                theme.set_mode(crate::theme::Mode::Dark);
            }
            theme.motion.set(MotionPolicy::Animated(millis(150.0)));
            let state = ToggleState::default();
            toggle
                .configure(
                    ctx,
                    &theme,
                    &state,
                    ToggleProps {
                        label: "Toggle",
                        variant: if case["variant"] == "outline" {
                            ToggleVariant::Outline
                        } else {
                            ToggleVariant::Default
                        },
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
                .unwrap();
            settled_semantic_snapshot(toggle.as_mut(), ctx, (160.0, 64.0)).unwrap();
            let size = ctx.tree.node(toggle.id()).unwrap().size();
            let mut interaction = toggle.control.state.get_val();
            interaction.focused = true;
            toggle.control.state.set(interaction);
            ctx.motion_manager.update_animations().unwrap();
            let forward = case["forward"]["samples"].as_array().unwrap();
            for sample in forward {
                seek_paint(&toggle, ctx, sample["time"].as_f64().unwrap());
                assert_shadow_frame(&toggle, sample);
                assert!(!ctx.tree.node(toggle.id()).unwrap().is_dirty());
                assert_eq!(ctx.tree.node(toggle.id()).unwrap().size(), size);
            }

            seek_paint(&toggle, ctx, 37.5);
            state.pressed.set(true);
            ctx.motion_manager.update_animations().unwrap();
            assert_shadow_frame(&toggle, &case["pressed"]);
            // An unchanged target still using the original playhead reaches the same midpoint.
            seek_paint(&toggle, ctx, 75.0);
            assert_shadow_frame(&toggle, &forward[2]);
            seek_paint(&toggle, ctx, 37.5);

            interaction.focused = false;
            toggle.control.state.set(interaction);
            ctx.motion_manager.update_animations().unwrap();
            let length = case["reverse"]["length"].as_f64().unwrap();
            let slots = ctx.motion_manager.get_component_animations(&toggle.id());
            assert!(slots.iter().any(|&id| {
                let native = ctx.motion_manager.get(id).unwrap().duration.as_secs_f64() * 1000.0;
                (native - length).abs() < 0.000_2
            }));
            for sample in case["reverse"]["samples"].as_array().unwrap() {
                seek_paint(&toggle, ctx, sample["time"].as_f64().unwrap());
                assert_shadow_frame(&toggle, sample);
            }
        });
    }
}

#[test]
fn toggle_focus_shadow_settles_when_motion_switches_to_instant() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let mut toggle = Toggle::build(ctx).unwrap();
            let theme = Theme::default();
            theme.style.set(style);
            theme.motion.set(MotionPolicy::Animated(millis(150.0)));
            let state = ToggleState::default();
            toggle
                .configure(
                    ctx,
                    &theme,
                    &state,
                    ToggleProps {
                        label: "Toggle",
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
                .unwrap();
            let mut interaction = toggle.control.state.get_val();
            interaction.focused = true;
            toggle.control.state.set(interaction);
            ctx.motion_manager.update_animations().unwrap();
            seek_paint(&toggle, ctx, 37.5);
            let width = toggle.surface.get_shadows()[0].shadow.spread;
            assert!(width > 0.0 && width < 1.0);

            theme.motion.set(MotionPolicy::Instant);
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(toggle.surface.get_shadows()[0].shadow.spread, 3.0);
            assert!(!ctx.motion_manager.has_running_animations());
            state.disabled.set(true);
            ctx.motion_manager.update_animations().unwrap();
            assert!(toggle.surface.get_shadows().is_empty());
            assert!(!ctx.motion_manager.has_running_animations());
        });
    }
}

#[test]
fn same_frame_availability_changes_keep_the_in_flight_toggle_focus_shadow() {
    for style in [Style::Nova, Style::Vega] {
        with_build_context(|ctx| {
            let mut toggle = Toggle::build(ctx).unwrap();
            let theme = Theme::default();
            theme.style.set(style);
            theme.motion.set(MotionPolicy::Animated(millis(150.0)));
            let state = ToggleState::default();
            toggle
                .configure(
                    ctx,
                    &theme,
                    &state,
                    ToggleProps {
                        label: "Toggle",
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )
                .unwrap();
            let focused = crate::style::Interaction {
                focused: true,
                ..Default::default()
            };
            toggle.control.state.set(focused);
            ctx.motion_manager.update_animations().unwrap();
            seek_paint(&toggle, ctx, 37.5);
            let ring = toggle.surface.get_shadows();
            assert!((ring[0].shadow.spread - 0.709762).abs() < 0.000_02);
            let slot = ctx
                .motion_manager
                .get_component_animations(&toggle.id())
                .into_iter()
                .find(|id| ctx.motion_manager.get(*id).unwrap().duration == millis(150.0))
                .unwrap();

            state.disabled.set(true);
            state.disabled.set(false);
            // Preserve focus ownership when both writes occur before a presentation boundary.
            toggle.control.state.set(focused);
            ctx.motion_manager.update_animations().unwrap();

            assert_eq!(
                ctx.motion_manager.get(slot).unwrap().duration,
                millis(150.0)
            );
            assert_eq!(toggle.surface.get_shadows(), ring);
            seek_paint(&toggle, ctx, 75.0);
            assert!((toggle.surface.get_shadows()[0].shadow.spread - 2.326684).abs() < 0.000_02);
        });
    }
}

#[test]
fn reconfiguring_standalone_toggle_retains_its_focus_playhead_and_animates_nova_size() {
    let browser: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/toggle-motion-browser.json"
    ))
    .unwrap();
    for case in browser["cases"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|case| case["variant"] != "joined")
    {
        with_build_context(|ctx| {
            let style = if case["style"] == "nova" {
                Style::Nova
            } else {
                Style::Vega
            };
            let mode = if case["mode"] == "light" {
                crate::theme::Mode::Light
            } else {
                crate::theme::Mode::Dark
            };
            let theme = Theme::new(mode, style);
            let state = ToggleState::default();
            let props = ToggleProps {
                label: "Toggle",
                variant: if case["variant"] == "outline" {
                    ToggleVariant::Outline
                } else {
                    ToggleVariant::Default
                },
                ..Default::default()
            };
            let mut toggle = Toggle::build(ctx).unwrap();
            toggle
                .configure(ctx, &theme, &state, props, ToggleEvents::default())
                .unwrap();
            let viewport = (160.0, 64.0);
            settled_semantic_snapshot(toggle.as_mut(), ctx, viewport).unwrap();
            toggle.control.focus_changed(true);
            state.pressed.set(true);
            ctx.motion_manager.update_animations().unwrap();
            seek_paint(&toggle, ctx, 37.5);
            let ring = toggle.surface.get_shadows();
            let owner = toggle.id();
            let playing: Vec<_> = ctx
                .motion_manager
                .get_component_animations(&owner)
                .into_iter()
                .filter(|id| ctx.motion_manager.get(*id).unwrap().duration == millis(150.0))
                .collect();
            assert!(!playing.is_empty());
            let enlarged = ToggleProps {
                size: ToggleSize::Lg,
                ..props
            };
            let replacement = Theme::new(mode, style);
            toggle
                .configure(ctx, &replacement, &state, enlarged, ToggleEvents::default())
                .unwrap();
            ctx.motion_manager.update_animations().unwrap();
            assert_eq!(toggle.id(), owner);
            assert_eq!(
                toggle.surface.get_shadows(),
                ring,
                "{style:?} focus ring changed on configure"
            );
            for id in &playing {
                assert_eq!(ctx.motion_manager.get(*id).unwrap().duration, millis(150.0));
            }
            let reference = &case["sizeChange"];
            let samples = reference["samples"].as_array().unwrap();
            assert_eq!(samples.len(), 4);
            for sample in samples {
                for id in ctx.motion_manager.get_component_animations(&owner) {
                    if playing.contains(&id)
                        || ctx.motion_manager.get(id).unwrap().duration.is_zero()
                    {
                        continue;
                    }
                    ctx.motion_manager.pause_animation(id);
                    ctx.motion_manager
                        .get_mut(id)
                        .unwrap()
                        .seek(millis(sample["time"].as_f64().unwrap()));
                }
                ctx.motion_manager.update_animations().unwrap();
                settled_semantic_snapshot(toggle.as_mut(), ctx, viewport).unwrap();
                let height = ctx.tree.node(owner).unwrap().size().1;
                let expected = sample["height"].as_f64().unwrap();
                assert!(
                    (f64::from(height) - expected).abs() < 0.025,
                    "{style:?} height at {} ms native {height} Chromium {expected}",
                    sample["time"]
                );
                assert_shadow_frame(&toggle, sample);
            }
        });
    }
}
