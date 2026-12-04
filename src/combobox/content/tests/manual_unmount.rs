use super::*;
use crate::combobox::ComboboxContext;

#[test]
fn manual_unmount_tracks_the_browser_across_both_editor_locations() {
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/combobox-manual-unmount-browser.json"
    ))
    .unwrap();
    for profile in source {
        let portal = profile["mode"] == "portal";
        let frames = profile["frames"].as_array().unwrap();
        with_build_context(|ctx| {
            let theme = Theme::default();
            let state = ComboboxState::multiple_values(vec![]).with_manual_unmount();
            let completed = Rc::new(RefCell::new(Vec::new()));
            let report = completed.clone();
            let events = ComboboxEvents {
                on_open_change_complete: Some(Rc::new(move |open| {
                    report.borrow_mut().push(open);
                    Ok(())
                })),
                ..Default::default()
            };
            if portal {
                let (mut host, popup) = super::portal::build_portal(
                    ctx,
                    &theme,
                    &state,
                    events,
                    false,
                    false,
                    (ComboboxPopupFocus::Default, ComboboxPopupFocus::Default),
                );
                let combo = host.combo.context();
                replay(ctx, host.as_mut(), &combo, &popup, &completed, frames, true);
            } else {
                let (mut host, popup) = build(ctx, &theme, Side::Bottom, &state, events);
                let combo = host.combo.context();
                replay(
                    ctx,
                    host.as_mut(),
                    &combo,
                    &popup,
                    &completed,
                    frames,
                    false,
                );
            }
        });
    }
}

fn replay<W: Widget>(
    ctx: &mut BuildContext,
    host: &mut W,
    combo: &ComboboxContext,
    popup: &RefCell<Option<PopupProbe>>,
    completed: &RefCell<Vec<bool>>,
    frames: &[Value],
    portal: bool,
) {
    let state = combo.state().unwrap();
    let model = combo.model().unwrap();
    let mut first = None;
    let mut fresh = None;

    for expected in frames {
        let action = expected["action"].as_str().unwrap();
        match action {
            "unmount-before-opening" | "unmount-again" | "unmount-while-open" => {
                combo.unmount().unwrap();
            }
            "filtered" | "fresh-open" => {
                combo.open().unwrap();
                idle(host, ctx, VIEWPORT).unwrap();
                assert!(model.insert_editor_text("Ba").unwrap());
                idle(host, ctx, VIEWPORT).unwrap();
                let id = popup.borrow().as_ref().unwrap().id;
                complete(ctx, id);
                if action == "filtered" {
                    first = Some(id);
                } else {
                    fresh = Some(id);
                    assert_ne!(fresh, first);
                }
            }
            "exiting" | "unmount-mid-animation" => {
                model
                    .request_open(false, ComboboxChangeReason::EscapeKey, None)
                    .unwrap();
                idle(host, ctx, VIEWPORT).unwrap();
                let id = popup.borrow().as_ref().unwrap().id;
                hold_exit(ctx, id);
                if action == "unmount-mid-animation" {
                    combo.unmount().unwrap();
                }
            }
            "held-after-motion" => complete(ctx, popup.borrow().as_ref().unwrap().id),
            "reopened-without-unmount" => {
                model
                    .request_open(true, ComboboxChangeReason::Keyboard, None)
                    .unwrap();
                idle(host, ctx, VIEWPORT).unwrap();
                complete(ctx, popup.borrow().as_ref().unwrap().id);
            }
            _ => unreachable!(),
        }
        idle(host, ctx, VIEWPORT).unwrap();
        let mounted = popup
            .borrow()
            .clone()
            .filter(|probe| ctx.tree.has_node(probe.id));
        let id = mounted.as_ref().map(|probe| probe.id);
        let editor = (!portal || mounted.is_some()).then(|| state.input_value.get_ref().clone());
        let items: Vec<_> = model
            .members()
            .iter()
            .filter_map(|item| item.value())
            .collect();
        let observed = serde_json::json!({
            "mounted": mounted.is_some(),
            "same": id.is_some() && id == first,
            "sameAsFresh": id.is_some() && id == fresh,
            "expanded": state.open.get_val(),
            "editor": editor,
            "options": items,
            "completions": *completed.borrow(),
        });
        for (key, value) in observed.as_object().unwrap() {
            assert_eq!(value, &expected[key], "portal={portal} {action} {key}");
        }
        match mounted {
            Some(popup) => {
                let opacity = f64::from(popup.frame.get_val().opacity);
                let source = expected["opacity"].as_f64().unwrap();
                assert!(
                    (opacity - source).abs() < 0.0001,
                    "portal={portal} {action} opacity {opacity} vs {source}"
                );
                if action == "held-after-motion" {
                    assert!(popup.placement.get_val().is_some());
                }
            }
            None => assert!(expected["opacity"].is_null()),
        }
    }
}

fn hold_exit(ctx: &mut BuildContext, popup: ElementId) {
    ctx.motion_manager.update_animations().unwrap();
    let binding = ctx.motion_manager.get_component_animations(&popup)[0];
    ctx.motion_manager.pause_animation(binding);
    ctx.motion_manager
        .seek_component_animations(&popup, Duration::from_millis(40))
        .unwrap();
    ctx.motion_manager.update_animations().unwrap();
}

#[test]
fn manual_unmount_keeps_an_instant_exit_until_release() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let state = ComboboxState::new(None).with_manual_unmount();
        let (mut host, popup) = build(ctx, &theme, Side::Bottom, &state, Default::default());
        let combo = host.combo.context();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(popup.borrow().is_none());

        combo.open().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        let probe = popup.borrow().clone().unwrap();
        combo.close().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(ctx.tree.has_node(probe.id));
        assert_eq!(probe.frame.get_val().opacity, 1.);

        combo.unmount().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(!ctx.tree.has_node(probe.id));
    });
}
