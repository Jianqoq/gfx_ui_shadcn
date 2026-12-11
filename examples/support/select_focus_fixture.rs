//! Ordinary focus neighbors surround the same native Select fixture as the source browser.
use crate::fixture::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        build::Widget, elements::DynChildren, interaction::PointerDevice, layout::StyleExt,
        macros::component, prelude::*, var::State,
    },
    select::{SelectFinalFocus, SelectFocusInteraction, SelectFocusTarget},
    style::Style,
    theme::{Mode, Theme},
};
use std::{cell::RefCell, rc::Rc};
#[component(hierarchy:root {before case after})]
struct Harness {
    #[child]
    root: DynChildren,
    #[child]
    before: Button,
    #[child]
    case: Case,
    #[child]
    after: Button,
}
pub fn populate(root: &mut DynChildren, style: Style) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    root.width(px(1040.)).height(px(1100.));
    let theme = Theme::new(Mode::Light, style);
    theme
        .motion
        .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
    root.surface_mut().color(theme.tokens.get_val().background);
    root.handle()
        .push_with::<Harness, _>(move |h, ctx| {
            h.root
                .flex_direction(flex_column())
                .align_items(align_start())
                .gap(px(20.))
                .pad_left(px(24.))
                .pad_top(px(24.));
            theme.provide_text_style(ctx, h.root.id())?;
            h.before.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "Before",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            h.before.automation_id("focus-before");
            h.after.configure(
                ctx,
                &theme,
                ButtonProps {
                    label: "After",
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            h.after.automation_id("focus-after");
            let before = h.before.id();
            let after = h.after.id();
            let policy = std::env::var("SHADCN_SELECT_FINAL_FOCUS").unwrap_or_default();
            let output = State::new("[]".to_owned());
            h.root
                .automation_id("focus-harness")
                .semantic_value(&output);
            let final_focus = match policy.as_str() {
                "" => SelectFinalFocus::Auto,
                "preserve" => SelectFinalFocus::Preserve,
                "before" => SelectFinalFocus::Target(before),
                "resolve" | "resolve-auto" => {
                    let calls = RefCell::new(Vec::new());
                    let use_default = policy == "resolve-auto";
                    SelectFinalFocus::Resolve(Rc::new(move |interaction| {
                        let interaction_name = match interaction {
                            Some(SelectFocusInteraction::Keyboard) => "keyboard",
                            Some(SelectFocusInteraction::Pointer(PointerDevice::Mouse)) => "mouse",
                            Some(SelectFocusInteraction::Pointer(PointerDevice::Touch)) => "touch",
                            Some(SelectFocusInteraction::Pointer(PointerDevice::Pen)) => "pen",
                            None => "",
                        };
                        let mut calls = calls.borrow_mut();
                        calls.push(interaction_name);
                        output.set(serde_json::to_string(&*calls).unwrap());
                        if use_default {
                            SelectFocusTarget::Auto
                        } else if interaction == Some(SelectFocusInteraction::Keyboard) {
                            SelectFocusTarget::Target(before)
                        } else {
                            SelectFocusTarget::Target(after)
                        }
                    }))
                }
                _ => {
                    return Err(
                        anyhow::anyhow!("unknown Select final focus fixture {policy}").into(),
                    );
                }
            };
            let specs: serde_json::Value =
                serde_json::from_str(include_str!("../../tests/fixtures/select-cases.json"))
                    .map_err(anyhow::Error::from)?;
            let spec = specs
                .as_array()
                .unwrap()
                .iter()
                .find(|s| s["id"] == "selected")
                .unwrap();
            let mut spec = spec.clone();
            if std::env::var_os("SHADCN_SELECT_HIDDEN_ITEMS").is_some() {
                spec["hiddenItems"] = true.into();
                spec["alignItemWithTrigger"] = false.into();
                spec["modal"] = false.into();
            }
            if let Some(placement) = crate::hidden_items::placement_case(style)? {
                let value = placement["selection"].as_str().unwrap();
                spec["value"] = if value.is_empty() {
                    serde_json::Value::Null
                } else {
                    value.into()
                };
                spec["hideBeforeOpen"] = placement["hide"].clone();
                if std::env::var_os("SHADCN_SELECT_NATIVE_VISIBILITY").is_some() {
                    spec["hideBeforeOpen"][1] = "visibility".into();
                }
                spec["alignItemWithTrigger"] = true.into();
                spec["modal"] = true.into();
                let x = placement["trigger"]["x"].as_f64().unwrap() as f32;
                let y = placement["trigger"]["y"].as_f64().unwrap() as f32 - 24.;
                h.case
                    .position(absolute())
                    .inset_left(px(x))
                    .inset_top(px(y));
            }
            h.case
                .configure_with_final_focus(ctx, &theme, &spec, "light", final_focus)
        })
        .map_err(anyhow::Error::from)?;
    Ok(())
}
