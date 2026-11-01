use super::*;
use crate::{accordion::*, theme::Theme};
use gfx_ui::{
    build::Widget,
    elements::Text,
    testing::{settled_semantic_snapshot, with_build_context},
};
use std::rc::Rc;
#[test]
fn a_committed_but_skipped_reservation_cannot_become_an_open_uninitialized_body() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(VisualTransition::Instant);
        let mut root = Accordion::build(ctx).unwrap();
        let state = AccordionState::new(vec!["entry".into()]);
        root.configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &theme,
            &root.context(),
            AccordionItemProps {
                value: Some("entry"),
                ..Default::default()
            },
            AccordionItemEvents::default(),
        )
        .unwrap();
        let mut content = AccordionContent::build(ctx).unwrap();
        let called = Rc::new(Cell::new(0));
        let count = called.clone();
        content
            .configure::<Text, _>(
                ctx,
                &theme,
                &item.context(),
                AccordionContentProps::default(),
                move |body, _| {
                    count.set(count.get() + 1);
                    body.text("Initialized".to_owned())
                        .automation_id("initialized");
                    Ok(())
                },
            )
            .unwrap();
        let model = content.view.model().clone();
        // Source state can invalidate setup while the mutation still commits its reservation.
        // The current selection may reopen before prepare observes that skipped reservation.
        model
            .0
            .lifecycle
            .phase
            .set(AccordionContentStatus::Mounting);
        model.0.lifecycle.mounted.set(true);
        model.0.lifecycle.body.set(None);
        model.prepare(ctx).unwrap();
        assert_ne!(model.context().status(), AccordionContentStatus::Open);
        for _ in 0..5 {
            settled_semantic_snapshot(&mut *content, ctx, (420.0, 320.0)).unwrap();
        }
        assert_eq!(called.get(), 1);
        assert_eq!(model.context().status(), AccordionContentStatus::Open);
    });
}
