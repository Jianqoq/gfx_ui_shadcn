use super::*;
use crate::{
    data::{Reading, SourceElement},
    select::{Select, SelectEvents, SelectState},
    theme::Theme,
};
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};
use std::rc::Rc;

#[test]
fn simple_option_publishes_slot_and_source_element() {
    with_build_context(|ctx| {
        let select = Select::<String>::build(ctx).unwrap();
        let mut option = SelectItem::<String>::build(ctx).unwrap();
        let state = SelectState::new(Some("apple".to_owned()));
        select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        option
            .configure(
                ctx,
                &Theme::default(),
                &select.context(),
                SelectItemProps::new("apple".to_owned(), "Apple"),
            )
            .unwrap();
        let redraw = option.get_base().get_redraw_signal();
        let read = Reading::new(ctx, Rc::downgrade(&redraw));
        assert!(read.matches(ctx, option.id(), "slot", "select-item"));
        assert!(read.element(ctx, option.id()) == Some(SourceElement::Other));
    });
}

#[test]
fn authored_option_rebinds_its_source_and_live_collection_flags_on_the_same_root() {
    with_build_context(|ctx| {
        let select = Select::<String>::build(ctx).unwrap();
        let mut option = SelectItemContent::<String>::build(ctx).unwrap();
        ctx.tree.add_child(select.id(), option.id()).unwrap();
        let state = SelectState::new(Some("g".to_owned()));
        select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let context = select.context();
        let model = context.model().unwrap();
        let disabled = StateCell::new(false);
        let theme = Theme::default();
        let host = option.content().id();
        let (child, _) = option
            .content()
            .handle()
            .push_with::<Rect, _>(|rect, _| {
                rect.automation_id("content");
                Ok(())
            })
            .unwrap();
        let id = option.id();
        let redraw = option.get_base().get_redraw_signal();
        let read = Reading::new(ctx, Rc::downgrade(&redraw));
        for render in [SelectItemRender::Default, SelectItemRender::Button] {
            option
                .configure(
                    ctx,
                    &theme,
                    &context,
                    SelectItemProps {
                        value: "g".to_owned(),
                        label: "Green Apple",
                        disabled: Some(&disabled),
                    },
                    render,
                )
                .unwrap();
            model.prepare(ctx).unwrap();
            let tag = if render == SelectItemRender::Button {
                SourceElement::Button
            } else {
                SourceElement::Other
            };
            assert!(read.element(ctx, id) == Some(tag));
            assert!(read.matches(ctx, id, "slot", "select-item"));
            assert!(read.contains(ctx, id, "selected"));
            assert!(!read.contains(ctx, id, "highlighted"));
            assert!(!read.contains(ctx, id, "disabled"));
            state.open.set(true);
            model.prepare(ctx).unwrap();
            model.finish_initial_layout(ctx.tree);
            model.prepare(ctx).unwrap();
            assert!(read.contains(ctx, id, "highlighted"));
            disabled.set(true);
            model.prepare(ctx).unwrap();
            assert!(read.contains(ctx, id, "disabled"));
            assert!(read.contains(ctx, id, "highlighted"));
            disabled.set(false);
            state.open.set(false);
            model.prepare(ctx).unwrap();
            assert!(!read.contains(ctx, id, "highlighted"));
            assert!(!read.contains(ctx, id, "disabled"));
            let snapshot = settled_semantic_snapshot(option.as_mut(), ctx, (160., 50.)).unwrap();
            assert_eq!(option.content().id(), host);
            assert_eq!(option.content().child_ids().collect::<Vec<_>>(), [child]);
            assert!(snapshot.unique_node_by_automation_id("content").is_some());
        }
    });
}
