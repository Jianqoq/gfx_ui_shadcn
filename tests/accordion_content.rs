//! Actual dynamic bodies, retained identity, labelled regions and source keyframe lifecycle.
use gfx_ui_shadcn::{
    accordion::*,
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::Display,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, SemanticRole},
        testing::{layout_node_count, settled_semantic_snapshot, with_build_context},
    },
    theme::Theme,
};
use std::{cell::Cell, rc::Rc};

#[component(hierarchy:root {trigger panel})]
struct Parts {
    #[child]
    root: Rect,
    #[child]
    trigger: AccordionTrigger,
    #[child]
    panel: AccordionContent,
}
struct Fixture {
    _owner: Box<Accordion>,
    entry: Box<AccordionItem<Parts>>,
    state: AccordionState,
    theme: Theme,
    mounts: Rc<Cell<usize>>,
    removals: Rc<Cell<usize>>,
}
impl Fixture {
    fn new(ctx: &mut BuildContext, open: bool, retained: bool) -> Self {
        let state = AccordionState::new(if open { vec!["entry".into()] } else { vec![] });
        state.keep_mounted.set(retained);
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let mut owner = Accordion::build(ctx).unwrap();
        owner
            .configure(ctx, &state, AccordionEvents::default())
            .unwrap();
        let mut entry: Box<AccordionItem<Parts>> = AccordionItem::build(ctx).unwrap();
        entry.content.root.display(Display::Block);
        entry
            .configure(
                ctx,
                &theme,
                &owner.context(),
                AccordionItemProps {
                    value: Some("entry"),
                    ..Default::default()
                },
                AccordionItemEvents::default(),
            )
            .unwrap();
        let item = entry.context();
        entry
            .content
            .trigger
            .configure(
                ctx,
                &theme,
                &item,
                AccordionTriggerProps {
                    label: "Disclosure",
                    ..Default::default()
                },
            )
            .unwrap();
        let mounts = Rc::new(Cell::new(0));
        let removals = Rc::new(Cell::new(0));
        let count = mounts.clone();
        let removed = removals.clone();
        entry
            .content
            .panel
            .configure::<Text, _>(
                ctx,
                &theme,
                &item,
                AccordionContentProps::default(),
                move |body, ctx| {
                    count.set(count.get() + 1);
                    body.text("Persistent content".to_owned())
                        .font_size(14.0)
                        .line_height(20.0)
                        .width(pct(100.0))
                        .automation_id("panel-body");
                    let removed = removed.clone();
                    ctx.on_unmount(body.id(), move |_| {
                        removed.set(removed.get() + 1);
                        Ok(())
                    })?;
                    Ok(())
                },
            )
            .unwrap();
        Self {
            _owner: owner,
            entry,
            state,
            theme,
            mounts,
            removals,
        }
    }
    fn frame(&mut self, ctx: &mut BuildContext) -> AutomationSnapshot {
        // Queued changes use the same next-snapshot eligibility as native windows.
        let mut snapshot = None;
        for _ in 0..4 {
            snapshot =
                Some(settled_semantic_snapshot(&mut *self.entry, ctx, (420.0, 320.0)).unwrap());
        }
        snapshot.unwrap()
    }
}

#[test]
fn initially_open_content_is_labelled_and_each_default_reopen_builds_fresh_state() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        let snapshot = f.frame(ctx);
        let first = snapshot
            .unique_node_by_automation_id("panel-body")
            .unwrap()
            .id;
        let region = snapshot
            .nodes
            .iter()
            .find(|n| n.role == SemanticRole::Region)
            .unwrap();
        assert_eq!(region.labelled_by.len(), 1);
        assert_eq!(
            snapshot
                .node(region.labelled_by[0])
                .unwrap()
                .name
                .as_deref(),
            Some("Disclosure")
        );
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Open
        );
        assert_eq!(f.mounts.get(), 1);
        f.state.value.set(vec![]);
        let closed = f.frame(ctx);
        assert!(closed.unique_node_by_automation_id("panel-body").is_none());
        assert_eq!(f.removals.get(), 1);
        f.state.value.set(vec!["entry".into()]);
        let reopened = f.frame(ctx);
        assert_ne!(
            first,
            reopened
                .unique_node_by_automation_id("panel-body")
                .unwrap()
                .id
        );
        assert_eq!(f.mounts.get(), 2);
    });
}

#[test]
fn keep_mounted_preserves_closed_body_identity_and_overrides_follow_live_root_state() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, true);
        let first = f
            .frame(ctx)
            .unique_node_by_automation_id("panel-body")
            .unwrap()
            .id;
        f.state.value.set(vec![]);
        let closed = f.frame(ctx);
        assert!(closed.unique_node_by_automation_id("panel-body").is_none());
        assert_eq!(f.removals.get(), 0);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Retained
        );
        f.state.value.set(vec!["entry".into()]);
        assert_eq!(
            f.frame(ctx)
                .unique_node_by_automation_id("panel-body")
                .unwrap()
                .id,
            first
        );
        assert_eq!(f.mounts.get(), 1);
        f.state.value.set(vec![]);
        f.frame(ctx);
        f.state.keep_mounted.set(false);
        f.frame(ctx);
        assert_eq!(f.removals.get(), 1);
    });
}

#[test]
fn closed_default_does_not_construct_and_hidden_until_found_retains_then_reveals() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        f.frame(ctx);
        assert_eq!(f.mounts.get(), 0);
        assert!(!f.entry.content.panel.context().reveal().unwrap());
        f.state.hidden_until_found.set(true);
        f.frame(ctx);
        assert_eq!(f.mounts.get(), 1);
        assert_eq!(f.removals.get(), 0);
        f.theme
            .motion
            .set(MotionPolicy::Animated(std::time::Duration::from_secs(1)));
        assert!(f.entry.content.panel.context().reveal().unwrap());
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Open
        );
        assert_eq!(&*f.state.value.get_ref(), &["entry"]);
    });
}

#[test]
fn rejected_body_rolls_back_and_removed_content_cannot_reveal_or_construct_again() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        let context = f.entry.content.panel.context();
        let baseline = layout_node_count(ctx);
        f.entry
            .content
            .panel
            .configure::<Text, _>(
                ctx,
                &f.theme,
                &f.entry.context(),
                AccordionContentProps::default(),
                |_, _| Err(anyhow::anyhow!("rejected body").into()),
            )
            .unwrap();
        f.state.value.set(vec!["entry".into()]);
        settled_semantic_snapshot(&mut *f.entry, ctx, (420.0, 320.0)).unwrap();
        assert!(settled_semantic_snapshot(&mut *f.entry, ctx, (420.0, 320.0)).is_err());
        assert_eq!(layout_node_count(ctx), baseline);
        assert_eq!(context.status(), AccordionContentStatus::Failed);
        ctx.remove(f.entry.content.panel.id()).unwrap();
        assert!(context.reveal().is_err());
    });
}

#[test]
fn replacing_a_queued_factory_cannot_construct_the_old_application_body() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        settled_semantic_snapshot(&mut *f.entry, ctx, (420.0, 320.0)).unwrap();
        let count = Rc::new(Cell::new(0));
        let next = count.clone();
        f.entry
            .content
            .panel
            .configure::<Text, _>(
                ctx,
                &f.theme,
                &f.entry.context(),
                AccordionContentProps::default(),
                move |body, _| {
                    next.set(next.get() + 1);
                    body.text("Replacement".to_owned())
                        .automation_id("replacement");
                    Ok(())
                },
            )
            .unwrap();
        let snapshot = f.frame(ctx);
        assert_eq!(
            f.mounts.get(),
            0,
            "retired queued factory ran application setup"
        );
        assert_eq!(count.get(), 1);
        assert!(
            snapshot
                .unique_node_by_automation_id("replacement")
                .is_some()
        );
        assert!(
            snapshot
                .unique_node_by_automation_id("panel-body")
                .is_none()
        );
    });
}
#[test]
fn a_search_reveal_can_be_canceled_and_does_not_toggle_an_already_open_item() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        f.state.hidden_until_found.set(true);
        f._owner
            .configure(
                ctx,
                &f.state,
                AccordionEvents::new(|_, event| {
                    event.cancel();
                    Ok(())
                }),
            )
            .unwrap();
        f.frame(ctx);
        assert!(!f.entry.content.panel.context().reveal().unwrap());
        assert!(f.state.value.get_ref().is_empty());
        f._owner
            .configure(ctx, &f.state, AccordionEvents::default())
            .unwrap();
        assert!(f.entry.content.panel.context().reveal().unwrap());
        f.frame(ctx);
        assert!(!f.entry.content.panel.context().reveal().unwrap());
        assert_eq!(&*f.state.value.get_ref(), &["entry"]);
    });
}

fn sample_panel(f: &mut Fixture, ctx: &mut BuildContext, milliseconds: u64) -> f32 {
    use std::time::Duration;
    ctx.motion_manager.update_animations().unwrap();
    let ids = ctx
        .motion_manager
        .get_component_animations(&f.entry.content.panel.id());
    assert_eq!(ids.len(), 1, "a panel must reuse its one authored track");
    let id = ids[0];
    {
        let mut track = ctx.motion_manager.get_mut(id).unwrap();
        assert_eq!(track.duration, Duration::from_millis(200));
        assert_eq!(track.delay, Duration::ZERO);
        // Pause/seek exercises the real Motion clock while making midpoint sampling independent
        // of OS scheduling. A terminal seek resumes so completion still occurs in a normal frame.
        track.pause();
        track.seek(Duration::from_millis(milliseconds));
        if milliseconds >= 200 {
            track.resume();
        }
    }
    ctx.motion_manager.update_animations().unwrap();
    f.frame(ctx);
    f.entry.content.panel.get_base().world_bounds().height() as f32
}
#[test]
fn native_keyframes_use_the_full_curve_on_reversal_and_never_reconstruct_during_motion() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        f.frame(ctx);
        f.theme
            .motion
            .set(MotionPolicy::Animated(std::time::Duration::from_millis(
                800,
            )));
        f.state.value.set(vec!["entry".into()]);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Entering
        );
        let half = sample_panel(&mut f, ctx, 100);
        // Independently observed browser CSS ease-out at t=.5 is 0.68464, not t or ease-in-out.
        assert!(
            (half / 30.0 - 0.68464).abs() < 0.015,
            "open half height {half}"
        );
        f.state.value.set(vec![]);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Exiting
        );
        assert_eq!(
            f.entry.content.panel.get_base().world_bounds().height(),
            30.0
        );
        let half = sample_panel(&mut f, ctx, 100);
        assert!(
            (half / 30.0 - 0.31536).abs() < 0.015,
            "closed half height {half}"
        );
        f.state.value.set(vec!["entry".into()]);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.get_base().world_bounds().height(),
            0.0
        );
        sample_panel(&mut f, ctx, 201);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Open
        );
        assert_eq!(f.mounts.get(), 1);
        assert_eq!(f.removals.get(), 0);
        f.state.value.set(vec![]);
        f.frame(ctx);
        sample_panel(&mut f, ctx, 201);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Unmounted
        );
        assert_eq!(f.removals.get(), 1);
    });
}
#[test]
fn an_initially_open_panel_skips_motion_but_its_first_close_still_animates() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        f.theme
            .motion
            .set(MotionPolicy::Animated(std::time::Duration::from_millis(
                800,
            )));
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Open
        );
        assert_eq!(
            f.entry.content.panel.get_base().world_bounds().height(),
            30.0
        );
        f.state.value.set(vec![]);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Exiting
        );
        sample_panel(&mut f, ctx, 201);
        assert_eq!(f.removals.get(), 1);
    });
}

#[test]
fn own_retention_overrides_root_but_searchable_content_cannot_be_unmounted() {
    with_build_context(|ctx| {
        use gfx_ui_shadcn::gfx_ui::var::StateCell;
        let mut f = Fixture::new(ctx, false, true);
        let own_keep = StateCell::new(false);
        let own_found = StateCell::new(true);
        f.entry
            .content
            .panel
            .configure::<Text, _>(
                ctx,
                &f.theme,
                &f.entry.context(),
                AccordionContentProps {
                    keep_mounted: Some(&own_keep),
                    hidden_until_found: Some(&own_found),
                },
                |body, _| {
                    body.text("Searchable".to_owned())
                        .automation_id("searchable");
                    Ok(())
                },
            )
            .unwrap();
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Retained
        );
        own_found.set(false);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Unmounted
        );
        own_keep.set(true);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Retained
        );
    });
}
#[test]
fn closing_before_a_queued_mount_skips_application_setup() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        settled_semantic_snapshot(&mut *f.entry, ctx, (420.0, 320.0)).unwrap();
        f.state.value.set(vec![]);
        f.frame(ctx);
        assert_eq!(f.mounts.get(), 0);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Unmounted
        );
    });
}
#[test]
fn resized_wrapped_content_updates_the_natural_height_without_restarting_motion() {
    with_build_context(|ctx| {
        use gfx_ui_shadcn::gfx_ui::text::TextWrap;
        let mut f = Fixture::new(ctx, false, false);
        f.entry.content.panel.configure::<Text,_>(ctx,&f.theme,&f.entry.context(),
            AccordionContentProps::default(), |body,_| {
                body.text("A natural height must follow the available width while keeping its animation clock and native body.".to_owned())
                    .font_size(14.0).line_height(20.0).width(pct(100.0));
                body.wrap(TextWrap::WordOrGlyph);
                Ok(())
            }).unwrap();
        f.frame(ctx);
        f.theme
            .motion
            .set(MotionPolicy::Animated(std::time::Duration::from_millis(
                150,
            )));
        f.state.value.set(vec!["entry".into()]);
        f.frame(ctx);
        let wide = sample_panel(&mut f, ctx, 100);
        let id = ctx
            .motion_manager
            .get_component_animations(&f.entry.content.panel.id())[0];
        let progress = ctx.motion_manager.get(id).unwrap().progress();
        for _ in 0..3 {
            settled_semantic_snapshot(&mut *f.entry, ctx, (180.0, 320.0)).unwrap();
        }
        let narrow = f.entry.content.panel.get_base().world_bounds().height() as f32;
        assert!(
            narrow > wide + 10.0,
            "wrapped height did not grow: {wide} -> {narrow}"
        );
        assert_eq!(ctx.motion_manager.get(id).unwrap().progress(), progress);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Entering
        );
    });
}

#[test]
fn controlled_search_reveal_waits_for_publication_and_skips_only_that_open_animation() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, false, false);
        let controlled = AccordionState::controlled(f.state.value.clone());
        controlled.hidden_until_found.set(true);
        f._owner
            .configure(ctx, &controlled, AccordionEvents::default())
            .unwrap();
        f.theme
            .motion
            .set(MotionPolicy::Animated(std::time::Duration::from_millis(
                150,
            )));
        f.frame(ctx);
        assert!(f.entry.content.panel.context().reveal().unwrap());
        assert!(controlled.value.get_ref().is_empty());
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Retained
        );
        controlled.value.set(vec!["entry".into()]);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Open
        );
        controlled.value.set(vec![]);
        f.frame(ctx);
        assert_eq!(
            f.entry.content.panel.context().status(),
            AccordionContentStatus::Exiting
        );
    });
}
#[test]
fn a_foreign_window_configuration_is_rejected_before_replacing_live_content_bindings() {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        f.frame(ctx);
        with_build_context(|foreign| {
            assert!(
                f.entry
                    .content
                    .panel
                    .configure::<Text, _>(
                        foreign,
                        &f.theme,
                        &f.entry.context(),
                        AccordionContentProps::default(),
                        |_, _| Ok(())
                    )
                    .is_err()
            );
        });
        f.state.value.set(vec![]);
        f.frame(ctx);
        assert_eq!(f.removals.get(), 1);
        f.state.value.set(vec!["entry".into()]);
        assert!(
            f.frame(ctx)
                .unique_node_by_automation_id("panel-body")
                .is_some()
        );
        assert_eq!(f.mounts.get(), 2);
    });
}

#[test]
fn item_state_hides_only_after_the_actual_panel_exit_for_retained_and_default_bodies() {
    with_build_context(|ctx| {
        for retained in [false, true] {
            let mut f = Fixture::new(ctx, true, retained);
            f.theme
                .motion
                .set(MotionPolicy::Animated(std::time::Duration::from_millis(
                    150,
                )));
            f.frame(ctx);
            let state = f.entry.context().view_state().unwrap();
            assert_eq!(
                state.get_val().transition_status,
                Some(AccordionTransitionStatus::Idle)
            );
            f.state.value.set(vec![]);
            assert!(!state.get_val().hidden);
            f.frame(ctx);
            assert_eq!(
                state.get_val().transition_status,
                Some(AccordionTransitionStatus::Ending)
            );
            sample_panel(&mut f, ctx, 100);
            assert!(!state.get_val().hidden);
            sample_panel(&mut f, ctx, 201);
            assert!(state.get_val().hidden);
            assert_eq!(state.get_val().transition_status, None);
            assert_eq!(f.removals.get(), usize::from(!retained));
            f.state.value.set(vec!["entry".into()]);
            assert!(!state.get_val().hidden);
            assert_eq!(
                state.get_val().transition_status,
                Some(AccordionTransitionStatus::Starting)
            );
            f.frame(ctx);
            assert_eq!(
                state.get_val().transition_status,
                Some(AccordionTransitionStatus::Idle)
            );
        }
    });
}

#[component(hierarchy:root {plain explicit})]
struct UnstyledContent {
    #[child]
    root: Rect,
    #[child]
    plain: Text,
    #[child]
    explicit: Text,
}
#[test]
fn plain_native_content_inherits_panel_typography_without_overriding_explicit_controls_or_remounting()
 {
    with_build_context(|ctx| {
        let mut f = Fixture::new(ctx, true, false);
        let mounts = Rc::new(Cell::new(0));
        let count = mounts.clone();
        f.entry
            .content
            .panel
            .configure::<UnstyledContent, _>(
                ctx,
                &f.theme,
                &f.entry.context(),
                AccordionContentProps::default(),
                move |body, _| {
                    count.set(count.get() + 1);
                    body.root.display(Display::Block).width(pct(100.0));
                    body.plain
                        .text("Plain native content".to_owned())
                        .automation_id("unstyled-native-text");
                    body.explicit
                        .text("Explicit native control".to_owned())
                        .font_size(18.0)
                        .line_height(27.0)
                        .automation_id("explicit-native-text");
                    Ok(())
                },
            )
            .unwrap();
        let snapshot = f.frame(ctx);
        let plain = snapshot
            .unique_node_by_automation_id("unstyled-native-text")
            .unwrap();
        let explicit = snapshot
            .unique_node_by_automation_id("explicit-native-text")
            .unwrap();
        assert_eq!(
            plain.bounds.height, 20.0,
            "raw native children did not inherit the source Panel's text-sm line height"
        );
        assert_eq!(explicit.bounds.height, 27.0);
        let ids = (plain.id, explicit.id);
        f.theme.tokens.set(gfx_ui_shadcn::theme::Tokens::neutral(
            gfx_ui_shadcn::theme::Mode::Dark,
        ));
        f.theme.style.set(gfx_ui_shadcn::style::Style::Vega);
        let snapshot = f.frame(ctx);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("unstyled-native-text")
                .unwrap()
                .id,
            ids.0
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("explicit-native-text")
                .unwrap()
                .id,
            ids.1
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("unstyled-native-text")
                .unwrap()
                .bounds
                .height,
            20.0
        );
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("explicit-native-text")
                .unwrap()
                .bounds
                .height,
            27.0
        );
        assert_eq!(mounts.get(), 1);
    });
}

#[test]
fn closing_a_native_context_releases_a_retained_panels_application_factory() {
    struct Resource(Rc<Cell<bool>>);
    impl Drop for Resource {
        fn drop(&mut self) {
            self.0.set(true);
        }
    }
    let released = Rc::new(Cell::new(false));
    let retained = Rc::new(std::cell::RefCell::new(None));
    let output = retained.clone();
    let flag = released.clone();
    with_build_context(|ctx| {
        let mut owner = Accordion::build(ctx).unwrap();
        owner
            .configure(ctx, &AccordionState::default(), AccordionEvents::default())
            .unwrap();
        let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
        item.configure(
            ctx,
            &Theme::default(),
            &owner.context(),
            AccordionItemProps::default(),
            AccordionItemEvents::default(),
        )
        .unwrap();
        let mut panel = AccordionContent::build(ctx).unwrap();
        let resource = Resource(flag);
        panel
            .configure::<Text, _>(
                ctx,
                &Theme::default(),
                &item.context(),
                AccordionContentProps::default(),
                move |body, _| {
                    let _ = &resource;
                    body.text("Application factory".to_owned());
                    Ok(())
                },
            )
            .unwrap();
        *output.borrow_mut() = Some(panel);
    });
    assert!(
        released.get(),
        "a retained panel kept application resources after its native window context closed"
    );
    assert!(
        retained
            .borrow()
            .as_ref()
            .unwrap()
            .context()
            .prose()
            .is_err()
    );
}

#[path = "accordion_content/inner.rs"]
mod inner;
