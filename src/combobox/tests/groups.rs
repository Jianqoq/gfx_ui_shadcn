use super::Host;
use crate::{
    combobox::{
        ComboboxGroup, ComboboxItem, ComboboxItemProps, ComboboxLabel, ComboboxList, ComboboxState,
    },
    style::Style,
    test_frames::idle,
    theme::{FONT_INTER, Theme},
};
use gfx_ui::{
    build::Widget,
    elements::{DynSlot, DynSlotHandle, Rect},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    testing::with_build_context,
};
use std::{cell::RefCell, rc::Rc};

#[component(hierarchy:root {list})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    list: ComboboxList<String, Groups>,
}

#[component(hierarchy:root {first {wrapper {first_label} stock} second {second_label nested {asset_label asset}}})]
struct Groups {
    #[child]
    root: Rect,
    #[child]
    first: ComboboxGroup,
    #[child]
    wrapper: Rect,
    #[child]
    first_label: DynSlot,
    #[child]
    stock: ComboboxItem,
    #[child]
    second: ComboboxGroup,
    #[child]
    second_label: DynSlot,
    #[child]
    nested: ComboboxGroup,
    #[child]
    asset_label: ComboboxLabel,
    #[child]
    asset: ComboboxItem,
}

fn set_label(slot: &DynSlotHandle, theme: &Theme, text: &'static str) {
    let theme = theme.clone();
    slot.set_with::<ComboboxLabel, _>(move |label, ctx| label.configure(ctx, &theme, text))
        .unwrap();
}

#[test]
fn combobox_group_labels_follow_the_browser_through_replacement_and_removal() {
    let profiles: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/combobox-groups-browser.json"
    ))
    .unwrap();
    for profile in profiles {
        with_build_context(|ctx| {
            let theme = Theme::default();
            theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
            theme.style.set(if profile["style"] == "nova" {
                Style::Nova
            } else {
                Style::Vega
            });
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            theme.provide_window_text_style(ctx).unwrap();
            let mut host = Host::build(ctx).unwrap();
            host.root.width(px(480.)).height(px(420.)).pad(px(32.));
            let state = ComboboxState::new(None::<String>);
            host.owner
                .configure(ctx, &state, Default::default(), None, Some("en-US"))
                .unwrap();
            let context = host.owner.context();
            host.input
                .configure(ctx, &theme, &context, Default::default())
                .unwrap();
            host.input.width(px(220.));
            let slots = Rc::new(RefCell::new(None));
            let output = slots.clone();
            let content_theme = theme.clone();
            host.owner
                .set_content::<Body, _>(
                    ctx,
                    &theme,
                    Default::default(),
                    move |content, ctx, context| {
                        let body = content.body_mut();
                        body.list.configure(ctx, &content_theme, context)?;
                        let groups = body.list.body_mut();
                        groups.root.flex_direction(flex_column());
                        for (group, key) in [
                            (&mut groups.first, "first"),
                            (&mut groups.second, "second"),
                            (&mut groups.nested, "nested"),
                        ] {
                            group.configure(ctx, &content_theme, "")?;
                            group.root.automation_id(key);
                        }
                        groups
                            .asset_label
                            .configure(ctx, &content_theme, "Digital assets")?;
                        for (option, name) in
                            [(&mut groups.stock, "AAPL"), (&mut groups.asset, "BTCUSDT")]
                        {
                            option.configure(
                                ctx,
                                &content_theme,
                                context,
                                ComboboxItemProps {
                                    value: name.to_owned(),
                                    label: name,
                                    disabled: None,
                                },
                            )?;
                        }
                        output.replace(Some((
                            groups.first_label.handle(),
                            groups.second_label.handle(),
                        )));
                        Ok(())
                    },
                )
                .unwrap();
            context.open().unwrap();
            idle(host.as_mut(), ctx, (480., 420.)).unwrap();
            let (first, second) = slots.borrow().as_ref().unwrap().clone();
            for state in profile["states"].as_array().unwrap() {
                let stage = state["stage"].as_str().unwrap();
                match stage {
                    "initial" => set_label(&first, &theme, "Stocks"),
                    "rename" => set_label(&first, &theme, "Equities"),
                    "remove" => {
                        first.clear().unwrap();
                    }
                    "move" => set_label(&second, &theme, "Stocks"),
                    "restore" => {
                        second.clear().unwrap();
                        set_label(&first, &theme, "Stocks");
                    }
                    _ => panic!("unexpected browser phase: {stage}"),
                }
                let snapshot = idle(host.as_mut(), ctx, (480., 420.)).unwrap();
                for expected in state["groups"].as_array().unwrap() {
                    let key = expected["name"].as_str().unwrap();
                    let group = snapshot.unique_node_by_automation_id(key).unwrap();
                    assert_eq!(group.role, SemanticRole::Group);
                    let mut parent = group.parent.and_then(|id| snapshot.node(id));
                    while let Some(node) = parent {
                        if node.role == SemanticRole::Group {
                            break;
                        }
                        parent = node.parent.and_then(|id| snapshot.node(id));
                    }
                    assert_eq!(
                        parent.and_then(|node| node.automation_id.as_deref()),
                        expected["parent"].as_str()
                    );
                    if let Some(label) = expected["label"].as_str() {
                        assert_eq!(
                            group.labelled_by.len(),
                            1,
                            "{style} {stage} {key}",
                            style = profile["style"]
                        );
                        let target = snapshot.node(group.labelled_by[0]).unwrap();
                        assert_eq!(target.name.as_deref(), Some(label));
                        assert_eq!(target.role, SemanticRole::Label);
                        assert!(
                            (f64::from(target.bounds.height)
                                - expected["height"].as_f64().unwrap())
                            .abs()
                                < 0.05
                        );
                    } else {
                        assert!(group.labelled_by.is_empty(), "{stage} {key}");
                    }
                    let option = group
                        .children
                        .iter()
                        .filter_map(|id| snapshot.node(*id))
                        .find(|node| node.role == SemanticRole::ListBoxOption);
                    assert_eq!(
                        option.and_then(|node| node.name.as_deref()),
                        expected["option"].as_str()
                    );
                }
            }
        });
    }
}
