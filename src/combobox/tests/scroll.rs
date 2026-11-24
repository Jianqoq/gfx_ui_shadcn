use super::{CollectionBody, Host};
use crate::{
    combobox::{ComboboxCollection, ComboboxItem, ComboboxState, model::Model},
    style::Style,
    test_frames::idle,
    text_field::TextKeyInput,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    build::Widget,
    input::{Key, NamedKey},
    layout::StyleExt,
    prelude::*,
    testing::with_build_context,
    var::State,
};
use std::{cell::RefCell, rc::Rc};

const VIEW: (f32, f32) = (340., 240.);

fn key(ctx: &gfx_ui::build::BuildContext, model: &Model<String>, key: NamedKey) {
    assert!(
        model
            .key(
                ctx,
                TextKeyInput {
                    key: &Key::Named(key),
                    modifiers: Default::default(),
                    composing: false,
                    repeat: false,
                    value: &model.config().unwrap().state.input_value.get_ref(),
                    selection: Default::default(),
                }
            )
            .unwrap()
    );
}

#[test]
fn combobox_virtual_highlight_reveals_the_same_rows_as_the_browser() {
    let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-scroll-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        with_build_context(|ctx| {
            let style = if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            };
            let selected = profile["kind"] == "selected";
            let theme = Theme::default();
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
            theme.style.set(style);
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let mut host = Host::build(ctx).unwrap();
            host.root.width(px(VIEW.0)).height(px(VIEW.1));
            let state = ComboboxState::new(selected.then(|| "Fruit 18".to_owned()));
            let items = State::new(
                std::iter::once("Blueberry".to_owned())
                    .chain((1..=18).map(|i| format!("Fruit {i}")))
                    .collect(),
            );
            host.owner
                .configure(ctx, &state, Default::default(), Some(&items), Some("en-US"))
                .unwrap();
            let context = host.owner.context();
            let model = context.model().unwrap();
            host.input
                .configure(ctx, &theme, &context, Default::default())
                .unwrap();
            host.input
                .position(absolute())
                .inset_left(px(36.))
                .inset_top(px(132.))
                .width(px(160.));
            host.input.editor_mut().automation_id("scroll-editor");
            let scroll_ready = Rc::new(RefCell::new(None));
            let published = scroll_ready.clone();
            let content_theme = theme.clone();
            host.owner
                .set_content::<CollectionBody, _>(
                    ctx,
                    &theme,
                    Default::default(),
                    move |content, ctx, context| {
                        let body = content.body_mut();
                        body.list.configure(ctx, &content_theme, context)?;
                        published.replace(Some((
                            body.list.root.context(),
                            body.list.root.inner.viewport.id(),
                            body.list.root.inner.viewport.interaction_handle(),
                        )));
                        let (theme, context) = (content_theme.clone(), context.clone());
                        body.collection = Some(ComboboxCollection::mount::<ComboboxItem>(
                            ctx,
                            body.list.body_mut(),
                            &context.clone(),
                            move |row, ctx, item| {
                                let id = format!("scroll-{}", item.value.get_ref());
                                row.configure_collection_item(ctx, &theme, &context, item, None)?;
                                row.automation_id(id);
                                Ok(())
                            },
                        )?);
                        Ok(())
                    },
                )
                .unwrap();
            idle(host.as_mut(), ctx, VIEW).unwrap();
            let mut stable_item = None;
            for step in profile["steps"].as_array().unwrap() {
                let action = step["action"].as_str().unwrap();
                let active = step["active"].as_str().unwrap();
                match action {
                    "trigger" => assert!(context.open().unwrap()),
                    "open-up" | "up" => key(ctx, &model, NamedKey::ArrowUp),
                    "down" => key(ctx, &model, NamedKey::ArrowDown),
                    "hover" => model
                        .members()
                        .into_iter()
                        .find(|node| node.value().as_deref() == Some(active))
                        .unwrap()
                        .hover(true)
                        .unwrap(),
                    "search-down" => {
                        assert!(model.editor_input("Blueberry").unwrap());
                        state.input_value.set("Blueberry".to_owned());
                        idle(host.as_mut(), ctx, VIEW).unwrap();
                        key(ctx, &model, NamedKey::ArrowDown);
                    }
                    _ => panic!("unexpected browser step: {action}"),
                }
                let snapshot = idle(host.as_mut(), ctx, VIEW).unwrap();
                let row = model.active_node().unwrap();
                assert_eq!(row.value().as_deref(), Some(active), "{style:?} {action}");
                assert!(row.highlighted().get_val());
                let automation_id = format!("scroll-{active}");
                let item = snapshot
                    .unique_node_by_automation_id(&automation_id)
                    .unwrap();
                let editor = snapshot
                    .unique_node_by_automation_id("scroll-editor")
                    .unwrap();
                assert_eq!(editor.active_descendant, Some(item.id));
                let (scroll, viewport, viewport_input) =
                    scroll_ready.borrow().as_ref().unwrap().clone();
                assert!(
                    !viewport_input.is_tab_stop(),
                    "the editor owns Combobox keyboard focus"
                );
                let area = scroll.snapshot().unwrap();
                let item_top = ctx
                    .tree
                    .node(row.id())
                    .unwrap()
                    .ancestors()
                    .take_while(|node| node.id() != viewport)
                    .map(|node| node.layout().location.y)
                    .sum::<f32>();
                for (field, actual) in [
                    ("offset", area.offset.1),
                    ("maximum", area.maximum().1),
                    ("height", area.viewport.1),
                    ("top", item_top),
                    ("row", ctx.tree.layout(row.id()).unwrap().size.height),
                ] {
                    let expected = step[field].as_f64().unwrap();
                    assert!(
                        (f64::from(actual) - expected).abs() < 0.05,
                        "{style:?} {action} {active}: {field}={actual}, browser={expected}"
                    );
                }
                // The option under the cursor must survive keyboard and pointer state changes.
                if active == "Fruit 14" {
                    assert_eq!(*stable_item.get_or_insert(item.id), item.id);
                }
            }
        });
    }
}
