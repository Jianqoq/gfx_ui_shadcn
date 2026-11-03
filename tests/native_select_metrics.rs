//! Native row formatting follows real fonts and the UA 1.2em minimum, not the control line height.
#![cfg(target_os = "windows")]
#[path = "support/frames.rs"]
mod frames;
use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Rect,
        macros::component,
        testing::with_build_context,
        text::{Family, TextWeight},
    },
    native_select::*,
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};
use serde_json::Value;
#[component(hierarchy:root {select})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    select: NativeSelect<NativeSelectOptGroup<NativeSelectOption>>,
}
#[test]
fn native_option_and_group_rows_match_browser_across_fonts_sizes_and_weights() {
    use sha2::{Digest, Sha256};
    let oracle: Value =
        serde_json::from_str(include_str!("fixtures/native-select-metrics-browser.json")).unwrap();
    for (key, source) in [
        (
            "source_sha256",
            include_str!("../upstream/base/native-select.tsx"),
        ),
        (
            "host_sha256",
            include_str!("../reference/native-selects.tsx"),
        ),
        (
            "capture_sha256",
            include_str!("../reference/capture-native-select-metrics.mjs"),
        ),
    ] {
        assert_eq!(
            oracle[key],
            format!("{:x}", Sha256::digest(source.as_bytes())),
            "stale font metrics evidence {key}"
        );
    }
    let mut differences = Vec::new();
    for spec in oracle["reports"].as_array().unwrap() {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            // Windows browser reference uses these installed platform faces; load them explicitly
            // just as a native window must, rather than silently accepting a fallback font.
            let fonts = std::path::PathBuf::from(
                std::env::var_os("WINDIR").expect("Windows font directory"),
            )
            .join("Fonts");
            for file in ["arial.ttf", "arialbd.ttf", "segoeui.ttf", "segoeuib.ttf"] {
                ctx.font_system
                    .db_mut()
                    .load_font_data(std::fs::read(fonts.join(file)).unwrap());
            }
            let mut scene = Scene::build(ctx).unwrap();
            let theme = Theme::new(Mode::Light, Style::Nova);
            theme.provide_text_style(ctx, scene.id()).unwrap();
            let state = NativeSelectState::default();
            state.multiple.set(true);
            scene
                .select
                .configure(
                    ctx,
                    &theme,
                    &state,
                    NativeSelectProps::default(),
                    NativeSelectEvents::default(),
                )
                .unwrap();
            let context = scene.select.context();
            let group = scene.select.body_mut();
            group
                .configure(
                    ctx,
                    &context,
                    NativeSelectOptGroupProps {
                        label: spec["label"].as_str().unwrap(),
                        ..Default::default()
                    },
                )
                .unwrap();
            let family = match spec["family"].as_str().unwrap() {
                "Inter" => Family::Name("Inter"),
                "Arial" => Family::Name("Arial"),
                "Segoe UI" => Family::Name("Segoe UI"),
                _ => unreachable!(),
            };
            let size = spec["size"].as_f64().unwrap() as f32;
            group.heading.family(family).font_size(size);
            let option = group.body_mut();
            option
                .configure(
                    ctx,
                    &context,
                    NativeSelectOptionProps::new("a", spec["text"].as_str().unwrap()),
                )
                .unwrap();
            option
                .text
                .family(family)
                .font_size(size)
                .weight(TextWeight(spec["weight"].as_u64().unwrap() as u16));
            frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
            let group = scene.select.body_mut();
            let option = group.body_mut().get_base().get_size().1;
            let label = group.label.get_base().get_size().1;
            if (f64::from(option) - spec["option"]["height"].as_f64().unwrap()).abs() >= 0.03 {
                differences.push(format!("option {spec}: native {option}"));
            }
            if (f64::from(label) - spec["group"]["labelHeight"].as_f64().unwrap()).abs() >= 0.03 {
                differences.push(format!("group label {spec}: native {label}"));
            }
            if spec["check_width"] == true {
                let width = scene.select.get_base().get_size().0;
                if (f64::from(width) - spec["controlWidth"].as_f64().unwrap()).abs() >= 0.03 {
                    differences.push(format!("normalized group intrinsic {spec}: native {width}"));
                }
            }
        });
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn invalid_native_option_font_sizes_fail_preparation_and_recover_without_panicking() {
    for size in [f32::NAN, f32::INFINITY, 0., -1., f32::MAX] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let mut scene = Scene::build(ctx).unwrap();
            let theme = Theme::new(Mode::Light, Style::Nova);
            theme.provide_text_style(ctx, scene.id()).unwrap();
            let state = NativeSelectState::default();
            state.multiple.set(true);
            scene
                .select
                .configure(
                    ctx,
                    &theme,
                    &state,
                    NativeSelectProps::default(),
                    NativeSelectEvents::default(),
                )
                .unwrap();
            let context = scene.select.context();
            let group = scene.select.body_mut();
            group
                .configure(
                    ctx,
                    &context,
                    NativeSelectOptGroupProps {
                        label: "Berries",
                        ..Default::default()
                    },
                )
                .unwrap();
            let option = group.body_mut();
            option
                .configure(ctx, &context, NativeSelectOptionProps::new("a", "Apple"))
                .unwrap();
            option.text.font_size(size);
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                frames::idle(scene.as_mut(), ctx, (760., 540.))
            }));
            assert!(
                result.is_ok(),
                "invalid native font size must be a frame error, not a panic: {size}"
            );
            assert!(result.unwrap().is_err(), "invalid size accepted: {size}");
            scene.select.body_mut().body_mut().text.font_size(14.);
            frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
            assert_eq!(
                scene.select.body_mut().body_mut().get_base().get_size().1,
                17.
            );
        });
    }
}
