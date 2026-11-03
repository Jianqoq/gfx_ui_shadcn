use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        layout::StyleExt,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
    },
    item::*,
    theme::Theme,
};
#[test]
fn rejected_item_configuration_keeps_committed_sources_and_rejects_retired_owners() {
    use gfx_ui_shadcn::gfx_ui::{
        elements::{DynChildren, Rect},
        var::StateCell,
    };
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let item = Rc::new(RefCell::new(Item::build(ctx).unwrap()));
        let theme = Theme::default();
        let size = StateCell::new(ItemSize::Default);
        item.borrow_mut()
            .configure(
                ctx,
                &theme,
                ItemProps {
                    size_source: Some(&size),
                    ..Default::default()
                },
                ItemEvents::default(),
            )
            .unwrap();
        item.borrow_mut().automation_id("item").width(px(100.));
        with_build_context(|foreign| {
            assert!(
                item.borrow_mut()
                    .configure(foreign, &theme, ItemProps::default(), ItemEvents::default())
                    .is_err()
            );
        });
        assert!(
            item.borrow_mut()
                .configure(
                    ctx,
                    &theme,
                    ItemProps {
                        render: ItemRender::Anchor {
                            href: Some("#item")
                        },
                        ..Default::default()
                    },
                    ItemEvents::default()
                )
                .is_err()
        );
        let owner = item.clone();
        let palette = theme.clone();
        let mut candidate = DynChildren::build(ctx).unwrap();
        candidate
            .handle()
            .push_with::<Rect, _>(move |_, ctx| {
                owner.borrow_mut().configure(
                    ctx,
                    &palette,
                    ItemProps::default(),
                    ItemEvents::default(),
                )?;
                Ok(())
            })
            .unwrap();
        assert!(semantic_snapshot(candidate.as_mut(), ctx, (100., 100.)).is_err());
        size.set(ItemSize::Xs);
        let snapshot = semantic_snapshot(item.borrow_mut().as_mut(), ctx, (100., 100.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("item")
                .unwrap()
                .bounds
                .height,
            18.
        );
        let id = item.borrow().id();
        ctx.remove(id).unwrap();
        assert!(
            item.borrow_mut()
                .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
                .is_err()
        );
    });
}
