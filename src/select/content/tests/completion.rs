use super::*;
use crate::style::Style;
use crate::theme::Mode;

#[component(hierarchy:root {select trigger content})]
struct CompletionHost {
    #[child]
    root: DynChildren,
    #[child]
    select: Select,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
    #[child]
    content: SelectContent<String, SelectItem>,
}

#[test]
fn select_completion_follows_each_settled_open_change_in_the_browser() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/select-completion-browser.json"
    ))
    .unwrap();
    for case in cases {
        gfx_ui::testing::with_build_context(|ctx| {
            ctx.font_system
                .db_mut()
                .load_font_data(crate::theme::FONT_INTER.to_vec());
            let mut host = CompletionHost::build(ctx).unwrap();
            host.width(px(760.)).height(px(640.));
            let style = if case["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let theme = Theme::new(Mode::Light, style);
            theme.motion.set(MotionPolicy::Instant);
            let state = SelectState::new(Some("apple".into()));
            state.open.set(case["initialOpen"].as_bool().unwrap());
            state.modal.set(false);
            let completions = Rc::new(RefCell::new(Vec::new()));
            let recorded = completions.clone();
            host.select
                .configure(
                    ctx,
                    &state,
                    SelectEvents {
                        on_open_change_complete: Some(Rc::new(move |open| {
                            recorded.borrow_mut().push(open);
                            Ok(())
                        })),
                        ..Default::default()
                    },
                )
                .unwrap();
            let owner = host.select.context();
            host.trigger
                .configure(ctx, &theme, &owner, SelectTriggerProps::default())
                .unwrap();
            host.trigger
                .position(absolute())
                .inset_left(px(48.))
                .inset_top(px(48.));
            host.trigger
                .content_mut()
                .configure(ctx, &owner, "Choose")
                .unwrap();
            let mut props = SelectContentProps {
                align_item_with_trigger: false,
                ..Default::default()
            };
            host.content
                .configure(ctx, &theme, &owner, props.clone())
                .unwrap();
            host.content
                .body_mut()
                .configure(
                    ctx,
                    &theme,
                    &owner,
                    SelectItemProps::new("apple".into(), "Apple"),
                )
                .unwrap();
            for (index, checkpoint) in case["checkpoints"].as_array().unwrap().iter().enumerate() {
                let settle = checkpoint["settle"].as_bool().unwrap();
                if !settle {
                    theme
                        .motion
                        .set(MotionPolicy::Animated(Duration::from_millis(100)));
                }
                if let Some(open) = checkpoint["open"].as_bool() {
                    state.open.set(open);
                }
                if let Some(offset) = checkpoint["offset"].as_f64() {
                    props.position.side_offset = offset;
                    host.content
                        .configure(ctx, &theme, &owner, props.clone())
                        .unwrap();
                }
                if settle {
                    theme.motion.set(MotionPolicy::Instant);
                }
                frames::idle(host.as_mut(), ctx, (760., 640.)).unwrap();
                assert_eq!(
                    serde_json::json!(*completions.borrow()),
                    checkpoint["completions"],
                    "{} {} step {index}",
                    case["style"],
                    case["name"],
                );
            }
        });
    }
}
