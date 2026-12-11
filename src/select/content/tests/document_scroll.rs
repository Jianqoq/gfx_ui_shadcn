use super::*;
use gfx_ui::{input::MouseButton, interaction::component_event::ActivationSource};

#[component(hierarchy:root {select trigger content})]
struct TouchHost {
    #[child]
    root: Rect,
    #[child]
    select: Select<String>,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
    #[child]
    content: SelectContent<String>,
}

#[test]
fn touch_open_uses_the_pre_positioning_width_from_the_retained_popup() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/select-scroll-lock-browser.json"
    ))
    .unwrap();
    for case in cases.iter().filter(|case| case["touch"] == true) {
        gfx_ui::testing::with_build_context(|ctx| {
            let viewport = (760., 540.);
            ctx.font_system
                .db_mut()
                .load_font_data(crate::theme::FONT_INTER.to_vec());
            let mut host = TouchHost::build(ctx).unwrap();
            let style = if case["style"] == "vega" {
                crate::style::Style::Vega
            } else {
                crate::style::Style::Nova
            };
            let theme = Theme::new(crate::theme::Mode::Light, style);
            theme.motion.set(MotionPolicy::Instant);
            let state = SelectState::new(Some("apple".to_owned()));
            state.modal.set(case["modal"].as_bool().unwrap());
            host.select
                .configure(ctx, &state, SelectEvents::default())
                .unwrap();
            let owner = host.select.context();
            host.trigger
                .configure(ctx, &theme, &owner, SelectTriggerProps::default())
                .unwrap();
            let width = case["width"].as_f64().unwrap_or(220.) as f32;
            host.trigger
                .position(absolute())
                .inset_left(px(5.))
                .inset_top(px(140.))
                .width(px(width));
            host.trigger
                .content_mut()
                .configure(ctx, &owner, "Choose")
                .unwrap();
            host.content
                .configure(ctx, &theme, &owner, SelectContentProps::default())
                .unwrap();
            if let Some(minimum) = case["popupMinWidth"].as_f64() {
                host.content.popup_mut().min_width(px(minimum as f32));
            }
            let expected = case["locked"].as_bool().unwrap();
            let model = owner.model().unwrap();
            for _ in 0..2 {
                frames::idle(host.as_mut(), ctx, viewport).unwrap();
                assert!(!host.content.document_scroll.is_registered());
                model
                    .toggle_touch_trigger(ActivationSource::Pointer {
                        x: 10.,
                        y: 145.,
                        button: MouseButton::Left,
                        modifiers: Default::default(),
                    })
                    .unwrap();
                frames::idle(host.as_mut(), ctx, viewport).unwrap();
                assert!(
                    host.content.ready.get_val(),
                    "{} {} reached its anchored layout",
                    case["style"],
                    case["name"]
                );
                assert!(!model.popup_aligned());
                assert_eq!(
                    host.content.document_scroll.is_registered(),
                    expected,
                    "{} {}",
                    case["style"],
                    case["name"]
                );
                if let Some(next_width) = case["resize"].as_f64() {
                    frames::idle(host.as_mut(), ctx, (next_width as f32, viewport.1)).unwrap();
                    assert_eq!(
                        host.content.document_scroll.is_registered(),
                        expected,
                        "resize retains the active touch decision"
                    );
                }
                state.open.set(false);
                frames::idle(host.as_mut(), ctx, viewport).unwrap();
                assert!(!host.content.document_scroll.is_registered());
            }
        });
    }
}
