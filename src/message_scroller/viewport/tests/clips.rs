use super::*;
use gfx_ui::elements::DynChildrenHandle;

#[component(hierarchy:root {detail})]
struct Wrapper {
    #[child]
    root: Rect,
    #[child]
    detail: MessageScrollerItem,
}

fn add_row(
    handle: &DynChildrenHandle,
    provider: &MessageScrollerProvider,
    id: &'static str,
    height: f32,
    margin: f32,
) {
    let provider = provider.clone();
    handle
        .push_with::<MessageScrollerItem, _>(move |item, ctx| {
            item.apply(
                ctx,
                &provider,
                MessageScrollerItemProps {
                    message_id: Some(id.into()),
                    scroll_anchor: false,
                },
            )?;
            item.root.height(px(height)).margin_top(px(margin));
            Ok(())
        })
        .unwrap();
}

#[test]
fn message_visibility_respects_intermediate_clipping() {
    let oracle: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/message-scroller-clips-browser.json"
    ))
    .unwrap();
    for state in oracle["states"].as_array().unwrap() {
        with_build_context(|ctx| {
            let mut case = Case::build(ctx).unwrap();
            let size = (260., 180.);
            case.root.width(px(size.0)).height(px(size.1));
            let provider = MessageScrollerProvider::new(
                ctx,
                case.root.as_ref(),
                Options {
                    opening: Opening::Start,
                    previous_item_peek: 0.,
                    ..Default::default()
                },
            )
            .unwrap();
            case.viewport
                .apply(ctx, &Theme::default(), &provider)
                .unwrap();
            let content = case.viewport.content_mut();
            content.apply(ctx, &provider).unwrap();
            content.root.height(px(120.)).min_height(px(0.)).gap(px(0.));
            content
                .root
                .clip_children(state["contentClips"].as_bool().unwrap());
            let handle = content.root.handle();
            add_row(&handle, &provider, "shared", 32., 0.);
            let gap = state["gap"].as_i64().unwrap() as f32;
            let clipped = state["wrapperClips"].as_bool().unwrap();
            let registration = provider.clone();
            handle
                .push_with::<Wrapper, _>(move |wrapper, ctx| {
                    wrapper.root.height(px(48.)).flex_shrink(0.);
                    wrapper.root.clip_children(clipped);
                    wrapper.detail.apply(
                        ctx,
                        &registration,
                        MessageScrollerItemProps {
                            message_id: Some("shared".into()),
                            scroll_anchor: false,
                        },
                    )?;
                    wrapper
                        .detail
                        .root
                        .height(px(24.))
                        .margin_top(px(48. + gap));
                    Ok(())
                })
                .unwrap();
            add_row(&handle, &provider, "tail", 32., 40. + gap);
            let visibility = provider.visibility().unwrap();
            settled_semantic_snapshot(case.as_mut(), ctx, size).unwrap();
            assert_eq!(case.viewport.position(), 0.);
            let model = provider.0.model.borrow();
            let layout = model.layout().unwrap();
            for (row, name) in layout.rows.iter().zip(["row", "wrapper", "tail"]) {
                assert_eq!(
                    row.top,
                    state["bounds"][name]["y"].as_f64().unwrap(),
                    "{name}"
                );
                assert_eq!(
                    row.height,
                    state["bounds"][name]["height"].as_f64().unwrap(),
                    "{name}"
                );
            }
            let registered = model.registered_key("shared").unwrap();
            let targets = provider.0.targets.borrow();
            let nested = &targets[registered];
            assert_eq!(nested.top, state["bounds"]["nested"]["y"].as_f64().unwrap());
            let observed = visibility.snapshot().unwrap();
            assert_eq!(
                serde_json::json!(observed.visible_message_ids),
                state["visibleMessageIds"],
                "{}",
                state["name"],
            );
        });
    }
}
