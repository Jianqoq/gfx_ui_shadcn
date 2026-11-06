use super::*;
use crate::{
    message_scroller::{
        MessageScrollerItem, MessageScrollerItemProps, MessageScrollerViewport, Options,
    },
    style::Style,
    theme::Mode,
};
use gfx_ui::lib::peniko::kurbo::Rect as Bounds;
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};

#[component(hierarchy:root {viewport start end})]
struct Case {
    #[child]
    root: Rect,
    #[child]
    viewport: MessageScrollerViewport,
    #[child]
    start: MessageScrollerButton,
    #[child]
    end: MessageScrollerButton,
}
fn setup(ctx: &mut BuildContext, theme: &Theme) -> (Box<Case>, MessageScrollerProvider) {
    let mut case = Case::build(ctx).unwrap();
    case.root.width(px(520.)).height(px(240.));
    let provider =
        MessageScrollerProvider::new(ctx, case.root.as_ref(), Options::default()).unwrap();
    case.viewport.apply(ctx, theme, &provider).unwrap();
    case.viewport.content_mut().apply(ctx, &provider).unwrap();
    let handle = case.viewport.content().root.handle();
    for index in 1..=4 {
        let provider = provider.clone();
        handle
            .push_with::<MessageScrollerItem, _>(move |item, ctx| {
                item.apply(
                    ctx,
                    &provider,
                    MessageScrollerItemProps {
                        message_id: Some(format!("m{index}")),
                        scroll_anchor: false,
                    },
                )?;
                item.root.height(px(120.));
                Ok(())
            })
            .unwrap();
    }
    case.start
        .configure(
            ctx,
            theme,
            &provider,
            MessageScrollerButtonProps {
                direction: MessageScrollerButtonDirection::Start,
                ..Default::default()
            },
            None,
        )
        .unwrap();
    case.end
        .configure(
            ctx,
            theme,
            &provider,
            MessageScrollerButtonProps::default(),
            None,
        )
        .unwrap();
    case.start.view_mut().root.automation_id("start");
    case.end.view_mut().root.automation_id("end");
    (case, provider)
}
fn rect(button: &MessageScrollerButton) -> Bounds {
    button.view().get_base().world_bounds()
}

#[test]
fn active_native_button_is_centered_and_the_exiting_button_is_immediately_inert() {
    for (style, side) in [(Style::Nova, 28.), (Style::Vega, 32.)] {
        with_build_context(|ctx| {
            let theme = Theme::new(Mode::Light, style);
            theme.motion.set(MotionPolicy::Instant);
            let (mut case, provider) = setup(ctx, &theme);
            let shot = settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
            assert_eq!(case.viewport.position(), 240.);
            let left = 260. - side * 0.5;
            assert_eq!(
                rect(&case.start),
                Bounds::new(left, 16., left + side, 16. + side)
            );
            assert!((rect(&case.end).width() - side * 0.95).abs() < 0.001);
            assert!((rect(&case.end).y1 - (224. + side * 0.975)).abs() < 0.001);
            assert!(shot.unique_node_by_automation_id("start").is_some());
            assert!(shot.unique_node_by_automation_id("end").is_none());
            assert!(case.start.view().interaction_handle().is_tab_stop());
            assert!(!case.end.view().interaction_handle().is_tab_stop());
            provider.scroll_to_start(Behavior::Instant).unwrap();
            let shot = settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
            assert!(shot.unique_node_by_automation_id("start").is_none());
            assert!(shot.unique_node_by_automation_id("end").is_some());
            assert_eq!(
                rect(&case.end),
                Bounds::new(left, 224. - side, left + side, 224.)
            );
        });
    }
}

#[test]
fn private_frames_keep_source_parent_and_button_metadata_through_real_layout() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let (mut case, _) = setup(ctx, &theme);
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        let read = data::Reading::new(
            ctx,
            Rc::downgrade(&case.root.get_base().get_redraw_signal()),
        );
        assert_eq!(
            read.source_parent(ctx, case.viewport.content().id())
                .unwrap(),
            Some(case.viewport.id())
        );
        assert_eq!(
            read.source_parent(ctx, case.start.view().id()).unwrap(),
            Some(case.root.id())
        );
        assert!(read.matches(
            ctx,
            case.start.view().id(),
            "slot",
            "message-scroller-button"
        ));
        assert!(read.matches(ctx, case.start.view().id(), "active", "true"));
        assert!(read.matches(ctx, case.end.view().id(), "active", "false"));
    });
}

#[test]
fn subscriptions_report_native_changes_and_retire_with_their_lease_or_consumer() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let (mut case, provider) = setup(ctx, &theme);
        let consumer = Rect::build(ctx).unwrap();
        let edges = Rc::new(RefCell::new(Vec::new()));
        let seen = edges.clone();
        let edge_lease = provider
            .watch_scrollable(ctx, consumer.id(), move |state| {
                seen.borrow_mut().push(state)
            })
            .unwrap();
        let rows = Rc::new(RefCell::new(Vec::new()));
        let seen = rows.clone();
        let visibility_lease = provider
            .watch_visibility(ctx, consumer.id(), move |state| {
                seen.borrow_mut().push(state.visible_message_ids)
            })
            .unwrap();
        assert_eq!(&*edges.borrow(), &[Scrollable::default()]);
        assert_eq!(rows.borrow().len(), 1);
        assert!(rows.borrow()[0].is_empty());
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(
            edges.borrow().last(),
            Some(&Scrollable {
                start: true,
                end: false
            })
        );
        assert_eq!(rows.borrow().last().unwrap(), &["m3", "m4"]);
        drop(edge_lease);
        provider.scroll_to_start(Behavior::Instant).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(edges.borrow().len(), 2);
        // m3 starts at the exact client bottom. Chromium counts edge contact.
        assert_eq!(rows.borrow().last().unwrap(), &["m1", "m2", "m3"]);
        let seen_count = rows.borrow().len();
        ctx.remove(consumer.id()).unwrap();
        assert_eq!(provider.0.visibility_readers.get(), 0);
        provider.scroll_to_end(Behavior::Instant).unwrap();
        settled_semantic_snapshot(case.as_mut(), ctx, (520., 240.)).unwrap();
        assert_eq!(rows.borrow().len(), seen_count);
        drop(visibility_lease);
        with_build_context(|foreign| {
            let foreign_owner = Rect::build(foreign).unwrap();
            assert!(
                provider
                    .watch_visibility(foreign, foreign_owner.id(), |_| {})
                    .is_err()
            );
        });
    });
}

#[test]
fn a_retired_provider_releases_a_button_bound_to_a_separate_owner() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let (mut source, provider) = setup(ctx, &theme);
        settled_semantic_snapshot(source.as_mut(), ctx, (520., 240.)).unwrap();
        let mut view = MessageScrollerButton::build(ctx).unwrap();
        view.configure(
            ctx,
            &theme,
            &provider,
            MessageScrollerButtonProps {
                direction: MessageScrollerButtonDirection::Start,
                ..Default::default()
            },
            None,
        )
        .unwrap();
        assert!(view.state().active);
        ctx.remove(source.root.id()).unwrap();
        assert!(
            !view.state().active,
            "retired provider left a separate button active"
        );
        assert!(!view.view().interaction_handle().is_tab_stop());
    });
}
