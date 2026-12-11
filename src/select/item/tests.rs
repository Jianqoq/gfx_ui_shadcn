use super::*;
use crate::{
    data::{Reading, SourceElement},
    select::{Select, SelectEvents, SelectSelection, SelectState},
    theme::Theme,
};
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};
use std::rc::Rc;

#[component(hierarchy:surface)]
struct AuthoredOption {
    #[child]
    surface: Rect,
}

impl SelectItemSurface for AuthoredOption {
    fn select_item_surface_mut(&mut self) -> &mut Rect {
        &mut self.surface
    }
}

#[component(hierarchy:surface {unrelated})]
struct SplitOption {
    #[child]
    surface: Rect,
    #[child]
    unrelated: Rect,
}

impl SelectItemSurface for SplitOption {
    fn select_item_surface_mut(&mut self) -> &mut Rect {
        &mut self.unrelated
    }
}

#[test]
fn rendered_item_keeps_the_authored_root_and_retires_its_previous_bindings() {
    with_build_context(|ctx| {
        let select = Select::<String>::build(ctx).unwrap();
        let mut option = SelectItemWithRoot::<AuthoredOption>::build(ctx).unwrap();
        ctx.tree.add_child(select.id(), option.id()).unwrap();
        let state = SelectState::new(Some("g".to_owned()));
        select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let context = select.context();
        let model = context.model().unwrap();
        let theme = Theme::default();
        let disabled = StateCell::new(false);
        let attrs = State::new(
            Attributes::default()
                .with("author", "first")
                .without("selected"),
        );
        let mut authored_padding = None;
        let mut authored_caption = None;
        let id = option.id();
        let content = option.content().id();
        option.rendered_root_mut().surface.automation_id("authored");
        option
            .configure_rendered(
                ctx,
                &theme,
                &context,
                SelectItemProps {
                    value: "g".into(),
                    label: "Green Apple",
                    disabled: Some(&disabled),
                },
                SelectItemRootProps {
                    source_element: SourceElement::Link,
                    attributes: Some(&attrs),
                    ..Default::default()
                },
                |root, style| {
                    let padding = style.bind(|state| {
                        gfx_ui::lib::taffy::LengthPercentage::length(if state.selected {
                            18.
                        } else {
                            12.
                        })
                    });
                    root.pad_left(&padding);
                    authored_padding = Some(padding);
                    authored_caption = Some(style.bind_value(|state| {
                        if state.disabled {
                            "Muted".to_owned()
                        } else {
                            "Normal".to_owned()
                        }
                    }));
                },
            )
            .unwrap();
        model.prepare(ctx).unwrap();
        let read = Reading::new(ctx, Rc::downgrade(&option.get_base().get_redraw_signal()));
        assert_eq!(option.rendered_root().id(), id);
        assert_eq!(option.content().id(), content);
        assert!(read.element(ctx, id) == Some(SourceElement::Link));
        assert!(read.matches(ctx, id, "author", "first"));
        assert!(!read.contains(ctx, id, "selected"));
        let snapshot = settled_semantic_snapshot(option.as_mut(), ctx, (160., 50.)).unwrap();
        let authored = snapshot.unique_node_by_automation_id("authored").unwrap();
        assert_eq!(authored.role, SemanticRole::ListBoxOption);
        assert_eq!(authored.selected, Some(true));
        assert_eq!(authored.name.as_deref(), Some("Green Apple"));
        let padding = authored_padding.unwrap();
        assert_eq!(
            padding.get_val(),
            gfx_ui::lib::taffy::LengthPercentage::length(18.)
        );
        let caption = authored_caption.unwrap();
        disabled.set(true);
        assert_eq!(*caption.get_ref(), "Muted");
        attrs.set(Attributes::default().with("author", "updated"));
        assert!(read.matches(ctx, id, "author", "updated"));

        option
            .configure(
                ctx,
                &theme,
                &context,
                SelectItemProps::new("g".to_owned(), "Renamed"),
                SelectItemRender::Default,
            )
            .unwrap();
        model.prepare(ctx).unwrap();
        state.value.set(SelectSelection::Single(None));
        model.prepare(ctx).unwrap();
        disabled.set(false);
        assert_eq!(*caption.get_ref(), "Muted");
        assert_eq!(
            padding.get_val(),
            gfx_ui::lib::taffy::LengthPercentage::length(18.)
        );
        attrs.set(Attributes::default().with("author", "retired"));
        assert!(!read.contains(ctx, id, "author"));
        assert!(read.element(ctx, id) == Some(SourceElement::Other));
        assert_eq!(option.rendered_root().id(), id);
        assert_eq!(option.content().id(), content);
    });
}

#[test]
fn rendered_item_rejects_a_paint_surface_with_a_different_identity() {
    with_build_context(|ctx| {
        let result = SelectItemWithRoot::<SplitOption>::build(ctx);
        assert!(
            result
                .err()
                .unwrap()
                .to_string()
                .contains("on its authored root")
        );
    });
}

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
            model.finish_initial_layout(ctx.tree, false);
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
