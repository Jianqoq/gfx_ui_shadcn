use super::*;
use gfx_ui::build::BuildContext;

const SIZE: (f32, f32) = (240.0, 200.0);
const DURATION: Duration = Duration::from_millis(600);

fn browser() -> Value {
    serde_json::from_str(include_str!(
        "../../../tests/fixtures/collapsible-phases-browser.json"
    ))
    .unwrap()
}

fn disclosure(
    ctx: &mut BuildContext,
    state: &CollapsibleState,
    events: CollapsibleEvents,
    animated: bool,
    found: bool,
) -> (Box<Disclosure>, Reading) {
    let mut ui = Disclosure::build(ctx).unwrap();
    ui.root.configure(ctx, state, events).unwrap();
    let root = ui.root.context();
    ui.trigger
        .root
        .configure(ctx, &root, Default::default())
        .unwrap();
    if animated {
        let policy = StateCell::new(MotionPolicy::Animated(DURATION));
        ui.panel
            .root
            .configure_height_transition(ctx, &policy, DURATION, Ease::Linear)
            .unwrap();
    }
    let props = CollapsibleContentProps {
        hidden_until_found: found,
        ..Default::default()
    };
    ui.panel
        .root
        .configure::<Rect, _>(ctx, &root, props, |body, _| {
            body.height(Dimension::length(48.0));
            Ok(())
        })
        .unwrap();
    crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
    let source = Reading::new(ctx, Rc::downgrade(&ui.get_base().get_redraw_signal()));
    (ui, source)
}

fn check(ui: &Disclosure, ctx: &BuildContext, source: &Reading, expected: &Value, step: &str) {
    assert_eq!(
        Some(ui.root.context().snapshot().unwrap().open),
        expected["open"].as_bool(),
        "{step}"
    );
    for (part, id) in [
        ("root", ui.root.id()),
        ("trigger", ui.trigger.id()),
        ("panel", ui.panel.id()),
    ] {
        let starting = source.contains(ctx, id, "starting-style");
        let ending = source.contains(ctx, id, "ending-style");
        assert!(
            !(starting && ending),
            "{step}/{part} must have at most one phase"
        );
        let phase = if !source.is_mounted(ctx, id) {
            None
        } else if starting {
            Some("starting")
        } else if ending {
            Some("ending")
        } else {
            Some("resting")
        };
        assert_eq!(phase, expected[part].as_str(), "{step}/{part}");
    }
}

fn frame(ui: &mut Disclosure, ctx: &mut BuildContext) {
    settled_semantic_snapshot(ui, ctx, SIZE).unwrap();
}

fn seek(ui: &mut Disclosure, ctx: &mut BuildContext, fraction: u32) {
    ctx.motion_manager.update_animations().unwrap();
    let track = ctx.motion_manager.get_component_animations(&ui.panel.id())[0];
    let duration = ctx.motion_manager.get(track).unwrap().duration;
    ctx.motion_manager.pause_animation(track);
    ctx.motion_manager
        .get_mut(track)
        .unwrap()
        .seek(duration / fraction);
    ctx.motion_manager.update_animations().unwrap();
    frame(ui, ctx);
}

#[test]
fn shared_phase_matches_chromium_on_entry_close_and_reversal() {
    let browser = browser();
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        let (mut ui, source) = disclosure(ctx, &state, Default::default(), true, false);
        check(
            &ui,
            ctx,
            &source,
            &browser["motionOpen"][0],
            "initial closed",
        );

        state.open.set(true);
        check(&ui, ctx, &source, &browser["motionOpen"][1], "shared entry");
        crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
        seek(&mut ui, ctx, 1);
        check(&ui, ctx, &source, &browser["motionOpen"][2], "open settled");
        let body = ui.panel.root.context().body_id().unwrap();

        state.open.set(false);
        check(
            &ui,
            ctx,
            &source,
            &browser["motionClose"][1],
            "close requested before frame",
        );
        seek(&mut ui, ctx, 3);
        check(&ui, ctx, &source, &browser["motionClose"][2], "shared exit");
        assert_eq!(ui.panel.root.context().body_id(), Some(body));

        state.open.set(true);
        check(&ui, ctx, &source, &browser["reverse"][1], "reversed entry");
        seek(&mut ui, ctx, 1);
        check(
            &ui,
            ctx,
            &source,
            &browser["reverse"][2],
            "reversed settled",
        );
        assert_eq!(ui.panel.root.context().body_id(), Some(body));

        state.open.set(false);
        seek(&mut ui, ctx, 1);
        crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
        check(
            &ui,
            ctx,
            &source,
            &browser["motionClosed"],
            "exit completed",
        );
    });
}

#[test]
fn root_phases_respect_initial_open_unstyled_reveal_and_rejected_proposals() {
    let browser = browser();
    with_build_context(|ctx| {
        let state = CollapsibleState::new(true);
        let (ui, source) = disclosure(ctx, &state, Default::default(), true, false);
        check(
            &ui,
            ctx,
            &source,
            &browser["initialOpen"],
            "initial default-open",
        );
    });
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        let (mut ui, source) = disclosure(ctx, &state, Default::default(), false, false);
        state.open.set(true);
        check(
            &ui,
            ctx,
            &source,
            &browser["plainOpen"][1],
            "unstyled entry",
        );
        crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
        check(&ui, ctx, &source, &browser["plainOpen"][2], "unstyled open");
        state.open.set(false);
        check(
            &ui,
            ctx,
            &source,
            &browser["plainClose"][1],
            "unstyled exit",
        );
        crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
        check(
            &ui,
            ctx,
            &source,
            &browser["plainClose"][1],
            "no late ending phase",
        );
    });
    with_build_context(|ctx| {
        let state = CollapsibleState::default();
        state.disabled.set(true);
        let (mut ui, source) = disclosure(ctx, &state, Default::default(), true, true);
        check(
            &ui,
            ctx,
            &source,
            &browser["reveal"][0],
            "closed searchable panel",
        );
        assert!(ui.panel.root.context().reveal().unwrap());
        check(
            &ui,
            ctx,
            &source,
            &browser["reveal"][1],
            "search reveal entry",
        );
        crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
        check(
            &ui,
            ctx,
            &source,
            &browser["reveal"][2],
            "search reveal settled",
        );
    });
    for controlled in [false, true] {
        with_build_context(|ctx| {
            let (name, state, events) = if controlled {
                (
                    "controlled",
                    CollapsibleState::controlled(StateCell::new(false)),
                    CollapsibleEvents::default(),
                )
            } else {
                let events = CollapsibleEvents::new(|_, event| {
                    event.cancel();
                    Ok(())
                });
                ("veto", CollapsibleState::default(), events)
            };
            let (mut ui, source) = disclosure(ctx, &state, events, true, false);
            assert_eq!(ui.root.context().request_open(true).unwrap(), controlled);
            crate::test_frames::idle(ui.as_mut(), ctx, SIZE).unwrap();
            check(&ui, ctx, &source, &browser[name][0], name);
        });
    }
}

#[test]
fn a_retired_panel_registration_cannot_finish_the_current_exit() {
    use crate::collapsible::attributes::Phase;

    with_build_context(|ctx| {
        let mut root = Collapsible::build(ctx).unwrap();
        let state = CollapsibleState::new(true);
        root.configure(ctx, &state, Default::default()).unwrap();
        let context = root.context();
        let model = context.validate(ctx).unwrap();
        let panel = Rect::build(ctx).unwrap();
        let obsolete = model.register_panel(panel.id());
        let stale_serial = obsolete.serial();
        drop(obsolete);
        let current = model.register_panel(panel.id());

        state.open.set(false);
        settled_semantic_snapshot(root.as_mut(), ctx, SIZE).unwrap();
        assert!(context.view().unwrap().phase == Phase::Ending);
        context.panel_finished_closing(panel.id(), stale_serial);
        assert!(context.view().unwrap().phase == Phase::Ending);
        context.panel_finished_closing(panel.id(), current.serial());
        assert!(context.view().unwrap().phase == Phase::Resting);

        // The intervening close queues a new frame. It cannot override the latest reopen.
        state.open.set(true);
        state.open.set(false);
        state.open.set(true);
        assert!(context.view().unwrap().phase == Phase::Starting);
        settled_semantic_snapshot(root.as_mut(), ctx, SIZE).unwrap();
        assert!(context.view().unwrap().phase == Phase::Resting);
        assert!(context.snapshot().unwrap().open);
    });
}
