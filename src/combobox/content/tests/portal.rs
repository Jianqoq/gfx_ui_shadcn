use super::super::animation::Phase;
use super::*;
use crate::combobox::{
    ComboboxInputProps, ComboboxTrigger, ComboboxTriggerProps, use_combobox_anchor,
};

#[component(hierarchy:root {combo trigger})]
pub(super) struct PortalHost {
    #[child]
    root: Rect,
    #[child]
    pub(super) combo: Combobox,
    #[child]
    trigger: ComboboxTrigger,
}

#[component(hierarchy:root {editor list})]
struct PortalBody {
    #[child]
    root: Rect,
    #[child]
    editor: ComboboxInput,
    #[child]
    list: ComboboxList,
}

pub(super) fn build_portal(
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &ComboboxState<String>,
    events: ComboboxEvents<String>,
    show_trigger: bool,
    explicit: bool,
    focus: (ComboboxPopupFocus, ComboboxPopupFocus),
) -> (Box<PortalHost>, Rc<RefCell<Option<PopupProbe>>>) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    theme.provide_window_text_style(ctx).unwrap();
    let mut host = PortalHost::build(ctx).unwrap();
    host.root.width(px(VIEWPORT.0)).height(px(VIEWPORT.1));
    let rows = ["Apple", "Banana", "Cherry"];
    let items = State::new(rows.map(str::to_owned).into());
    host.combo
        .configure(ctx, state, events, Some(&items), Some("en-US"))
        .unwrap();
    let combo = host.combo.context();
    host.trigger
        .configure(
            ctx,
            theme,
            &combo,
            ComboboxTriggerProps {
                accessible_name: Some("Fruit"),
                ..Default::default()
            },
        )
        .unwrap();
    let trigger = host.trigger.root_mut();
    trigger
        .position(absolute())
        .inset_left(px(390.))
        .inset_top(px(280.))
        .width(px(57.))
        .height(px(36.));
    let anchor = explicit.then(|| {
        let anchor = use_combobox_anchor();
        anchor.bind(ctx, trigger).unwrap();
        anchor
    });
    let created = Rc::new(RefCell::new(None));
    let report = created.clone();
    let body_theme = theme.clone();
    host.combo
        .set_content::<PortalBody, _>(
            ctx,
            theme,
            ComboboxContentProps {
                anchor,
                ..Default::default()
            },
            move |popup, ctx, combo| {
                popup.set_popup_focus(focus.0.clone(), focus.1.clone());
                report.replace(Some(PopupProbe {
                    id: popup.popup_id(),
                    placement: popup.placement(),
                    frame: popup.motion.frame(),
                }));
                let body = popup.body_mut();
                body.root.flex_direction(flex_column());
                body.editor.configure(
                    ctx,
                    &body_theme,
                    combo,
                    ComboboxInputProps {
                        show_trigger,
                        ..Default::default()
                    },
                )?;
                body.list.configure(ctx, &body_theme, combo)?;
                for label in rows {
                    let theme = body_theme.clone();
                    let combo = combo.clone();
                    body.list
                        .body_mut()
                        .handle()
                        .push_with::<ComboboxItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &combo,
                                ComboboxItemProps::new(label.into(), label),
                            )
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )
        .unwrap();
    (host, created)
}

#[test]
fn portal_reopening_preserves_the_external_anchor_and_completes_again() {
    let source: Vec<Value> = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/combobox-portal-motion-browser.json"
    ))
    .unwrap();
    for (show_trigger, explicit) in [(false, false), (true, true), (true, false)] {
        let profile = if explicit {
            "explicit-anchor"
        } else {
            "no-disclosure"
        };
        let frames = source
            .iter()
            .find(|entry| entry["profile"] == profile)
            .unwrap()["frames"]
            .as_array()
            .unwrap();
        with_build_context(|ctx| {
            let theme = Theme::default();
            let state = ComboboxState::multiple_values(vec![]);
            let completed = Rc::new(RefCell::new(Vec::new()));
            let report = completed.clone();
            let (mut host, created) = build_portal(
                ctx,
                &theme,
                &state,
                ComboboxEvents {
                    on_open_change_complete: Some(Rc::new(move |open| {
                        report.borrow_mut().push(open);
                        Ok(())
                    })),
                    ..Default::default()
                },
                show_trigger,
                explicit,
                (ComboboxPopupFocus::Default, ComboboxPopupFocus::Default),
            );
            let combo = host.combo.context();
            combo.open().unwrap();
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();
            let popup = created.borrow().clone().unwrap();
            complete(ctx, popup.id);
            idle(host.as_mut(), ctx, VIEWPORT).unwrap();

            let model = combo.model().unwrap();
            assert!(model.insert_editor_text("Ba").unwrap());
            for expected in frames {
                let action = expected["action"].as_str().unwrap();
                match action {
                    "filtered" => {}
                    "exiting" => {
                        model
                            .request_open(false, ComboboxChangeReason::EscapeKey, None)
                            .unwrap();
                        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
                        ctx.motion_manager.update_animations().unwrap();
                        let binding = ctx.motion_manager.get_component_animations(&popup.id)[0];
                        ctx.motion_manager.pause_animation(binding);
                        ctx.motion_manager
                            .seek_component_animations(&popup.id, Duration::from_millis(40))
                            .unwrap();
                        ctx.motion_manager.update_animations().unwrap();
                        assert_eq!(popup.frame.get_val().phase, Phase::Exiting);
                    }
                    "reopened" => {
                        model
                            .request_open(true, ComboboxChangeReason::Keyboard, None)
                            .unwrap();
                        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
                        complete(ctx, popup.id);
                    }
                    "unmounted" => {
                        model
                            .request_open(false, ComboboxChangeReason::EscapeKey, None)
                            .unwrap();
                        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
                        complete(ctx, popup.id);
                    }
                    _ => unreachable!(),
                }
                idle(host.as_mut(), ctx, VIEWPORT).unwrap();

                let mounted = ctx.tree.has_node(created.borrow().as_ref().unwrap().id);
                let same = mounted && created.borrow().as_ref().unwrap().id == popup.id;
                let phase = (show_trigger, explicit, action);
                assert_eq!(Some(mounted), expected["mounted"].as_bool(), "{phase:?}");
                assert_eq!(Some(same), expected["same"].as_bool(), "{phase:?}");
                assert_eq!(
                    Some(state.open.get_val()),
                    expected["expanded"].as_bool(),
                    "{phase:?}"
                );
                assert_eq!(
                    serde_json::json!(*completed.borrow()),
                    expected["completions"],
                    "{phase:?}"
                );
                let shown: Vec<_> = model
                    .members()
                    .iter()
                    .filter_map(|item| item.value())
                    .collect();
                assert_eq!(serde_json::json!(shown), expected["options"], "{phase:?}");
                if mounted {
                    let placement = popup.placement.get_val().unwrap();
                    let anchor = model.0.trigger_anchor.get_val().unwrap();
                    assert_eq!(placement.side, Side::Bottom);
                    assert_eq!(
                        serde_json::json!(*state.input_value.get_ref()),
                        expected["editor"],
                        "{phase:?}"
                    );
                    let gap = placement.y - anchor.y - anchor.height;
                    assert!(
                        (gap - expected["gap"].as_f64().unwrap()).abs() < 0.001,
                        "{phase:?}: {gap}"
                    );
                }
            }
        });
    }
}

/// A vetoed request does not run focus callbacks. Reopening a held popup keeps
/// its scope but starts a new entry, and a direct controlled close has no input source.
#[test]
fn popup_focus_resolves_committed_transitions_and_discards_an_interrupted_return() {
    use crate::combobox::{ComboboxFocusInteraction, ComboboxFocusTarget};
    use gfx_ui::interaction::component_event::ActivationSource;

    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(MotionPolicy::Instant);
        let open = StateCell::new(false);
        let state = ComboboxState::new(None)
            .with_controlled_open(open.clone())
            .with_manual_unmount();
        let accept = Rc::new(std::cell::Cell::new(false));
        let observations = Rc::new(RefCell::new(Vec::new()));
        let policy = |opening| {
            let observations = observations.clone();
            ComboboxPopupFocus::Resolve(Rc::new(move |interaction| {
                observations.borrow_mut().push((opening, interaction));
                ComboboxFocusTarget::Preserve
            }))
        };
        let (mut host, observed) = build_portal(
            ctx,
            &theme,
            &state,
            ComboboxEvents {
                on_open_change: Some(Rc::new({
                    let accept = accept.clone();
                    let open = open.clone();
                    move |change| {
                        if accept.get() {
                            open.set(*change.value);
                        } else {
                            change.cancel();
                        }
                        Ok(())
                    }
                })),
                ..Default::default()
            },
            false,
            false,
            (policy(true), policy(false)),
        );
        let combo = host.combo.context();
        let model = combo.model().unwrap();
        let opening = || {
            model.request_open(
                true,
                ComboboxChangeReason::TriggerPress,
                Some(ActivationSource::Keyboard),
            )
        };
        assert!(!opening().unwrap());
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(observations.borrow().is_empty());

        accept.set(true);
        assert!(opening().unwrap());
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        let first = observed.borrow().as_ref().unwrap().id;
        model
            .request_open(false, ComboboxChangeReason::EscapeKey, None)
            .unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(ctx.tree.has_node(first));
        assert_eq!(
            *observations.borrow(),
            [(true, Some(ComboboxFocusInteraction::Keyboard))]
        );

        model
            .request_open(
                true,
                ComboboxChangeReason::Keyboard,
                Some(ActivationSource::Keyboard),
            )
            .unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert_eq!(observed.borrow().as_ref().unwrap().id, first);
        open.set(false);
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        combo.unmount().unwrap();
        idle(host.as_mut(), ctx, VIEWPORT).unwrap();
        assert!(!ctx.tree.has_node(first));
        assert_eq!(
            *observations.borrow(),
            [
                (true, Some(ComboboxFocusInteraction::Keyboard)),
                (true, None),
                (false, None),
            ]
        );
    });
}
