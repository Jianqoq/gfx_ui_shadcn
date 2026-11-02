use super::*;
use crate::direction::Direction;
use gfx_ui::input::NamedKey;
use gfx_ui::{
    elements::{DynChildren, Rect},
    layout::StyleExt,
    macros::component,
    prelude::*,
    testing::{settled_semantic_snapshot, with_build_context},
    var::{State, StateCell},
};
#[component(hierarchy:root {a b c d})]
struct Host {
    #[child]
    root: DynChildren,
    #[child]
    a: Rect,
    #[child]
    b: Rect,
    #[child]
    c: Rect,
    #[child]
    d: Rect,
}
fn host(ctx: &mut BuildContext, rtl: bool) -> Box<Host> {
    let mut host = Host::build(ctx).unwrap();
    host.root.flex_direction(if rtl {
        gfx_ui::lib::taffy::FlexDirection::RowReverse
    } else {
        flex_row()
    });
    for rect in [&mut host.a, &mut host.b, &mut host.c, &mut host.d] {
        rect.width(px(40.0)).height(px(25.0));
    }
    host
}
fn nodes(
    ctx: &mut BuildContext,
    host: &mut Host,
    model: &Model<String>,
    disabled: &StateCell<bool>,
    all_disabled: bool,
) -> Vec<Node<String>> {
    [
        (&mut host.a, "account", disabled.clone()),
        (&mut host.b, "password", StateCell::new(all_disabled)),
        (&mut host.c, "locked", StateCell::new(true)),
        (&mut host.d, "billing", StateCell::new(all_disabled)),
    ]
    .into_iter()
    .map(|(root, value, disabled)| {
        Node::new(
            ctx,
            root.as_mut(),
            model,
            Kind::Tab,
            Some(host.root.id()),
            value.to_owned(),
            disabled,
        )
        .unwrap()
    })
    .collect()
}
fn reason(r: TabsChangeReason) -> &'static str {
    match r {
        TabsChangeReason::None => "none",
        TabsChangeReason::Initial => "initial",
        TabsChangeReason::Disabled => "disabled",
        TabsChangeReason::Missing => "missing",
    }
}
fn direction(d: TabsActivationDirection) -> &'static str {
    match d {
        TabsActivationDirection::None => "none",
        TabsActivationDirection::Left => "left",
        TabsActivationDirection::Right => "right",
        TabsActivationDirection::Up => "up",
        TabsActivationDirection::Down => "down",
    }
}
#[test]
fn typed_native_transactions_match_all_144_actual_browser_readings() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/tabs-browser-transactions.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 16);
    for case in cases {
        with_build_context(|ctx| {
            let rtl = case["rtl"].as_bool().unwrap();
            let kind = case["kind"].as_str().unwrap();
            let mut host = host(ctx, rtl);
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = match kind {
                "controlled" => TabsState::controlled(State::new(Some("account".to_owned()))),
                "implicit" | "all-disabled" => TabsState::automatic(),
                "explicit-disabled" => TabsState::new(Some("locked".to_owned())),
                "null" => TabsState::new(None),
                _ => TabsState::new(Some("account".to_owned())),
            };
            let veto = kind == "veto";
            let events = Rc::new(RefCell::new(Vec::new()));
            let output = events.clone();
            model.configure(ctx,&state,TabsEvents::new(move |next,e|{output.borrow_mut().push(serde_json::json!({"name":"default","value":next,"reason":reason(e.reason),"direction":direction(e.activation_direction)}));if veto{e.cancel();}Ok(())})).unwrap();
            let disabled = StateCell::new(kind == "all-disabled");
            let nodes = nodes(ctx, &mut host, &model, &disabled, kind == "all-disabled");
            settled_semantic_snapshot(host.as_mut(), ctx, (200.0, 100.0)).unwrap();
            for (node, rect) in nodes.iter().zip([&host.a, &host.b, &host.c, &host.d]) {
                node.set_position(rect.get_taffy_pos());
            }
            let list = TabsListState {
                activate_on_focus: StateCell::new(kind == "auto"),
                direction: Some(StateCell::new(if rtl {
                    Direction::Rtl
                } else {
                    Direction::Ltr
                })),
                ..Default::default()
            };
            model.prepare(ctx).unwrap();
            let mut focus: Option<ElementId> = None;
            for step in case["steps"].as_array().unwrap() {
                let action = step["action"].as_str().unwrap();
                if action != "initial"
                    && focus.is_none()
                    && action != "disable"
                    && action != "remove"
                {
                    focus = Some(nodes[0].id());
                    model.focus(&nodes[0]);
                }
                match action {
                    "initial" => {}
                    "disable" => {
                        if let Some(id) = focus.take() {
                            model.blur(nodes.iter().find(|n| n.id() == id).unwrap());
                        }
                        disabled.set(true);
                    }
                    "remove" => {
                        nodes[1].retire();
                    }
                    "Enter" | "Space" => {
                        let node = nodes.iter().find(|n| Some(n.id()) == focus).unwrap();
                        model.request(node, None).unwrap();
                    }
                    _ => {
                        let key = match action {
                            "ArrowRight" => NamedKey::ArrowRight,
                            "ArrowLeft" => NamedKey::ArrowLeft,
                            "Home" => NamedKey::Home,
                            "End" => NamedKey::End,
                            _ => panic!("unexpected source action"),
                        };
                        let old = nodes.iter().find(|n| Some(n.id()) == focus).unwrap();
                        if let Some(next) = model.target(old, key, &list) {
                            let node = nodes.iter().find(|n| n.id() == next).unwrap();
                            model.focus(node);
                            focus = Some(next);
                            if list.activate_on_focus.get_val() && !node.disabled() {
                                model.request(node, None).unwrap();
                            }
                        }
                    }
                }
                model.prepare(ctx).unwrap();
                let expected = step["selected"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter_map(|v| v.as_str()?.strip_prefix("default-"))
                    .next();
                assert_eq!(
                    state.value.get_ref().as_deref(),
                    expected,
                    "{kind} rtl={rtl} {action}"
                );
                let expected_events: Vec<_> = step["events"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|e| e["name"] == "default")
                    .cloned()
                    .collect();
                assert_eq!(
                    *events.borrow(),
                    expected_events,
                    "{kind} rtl={rtl} {action}"
                );
                if action != "initial" && action != "disable" && action != "remove" {
                    let focused = nodes
                        .iter()
                        .find(|n| Some(n.id()) == focus)
                        .and_then(Node::value)
                        .map(|v| format!("default-{v}"));
                    assert_eq!(
                        focused.as_deref(),
                        step["focused"].as_str(),
                        "{kind} rtl={rtl} {action}"
                    );
                }
            }
        });
    }
}
#[test]
fn retiring_the_root_during_an_initial_callback_cancels_the_old_prepare() {
    with_build_context(|ctx| {
        let mut host = host(ctx, false);
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let retired = model.clone();
        model
            .configure(
                ctx,
                &TabsState::automatic(),
                TabsEvents::new(move |_, _| {
                    retired.retire();
                    Ok(())
                }),
            )
            .unwrap();
        let _nodes = nodes(ctx, &mut host, &model, &StateCell::new(false), false);
        assert!(
            model.prepare(ctx).is_ok(),
            "retirement cancels further work owned by that root"
        );
        assert!(model.context().value().is_err());
    });
}

#[test]
fn an_implicit_typed_root_with_no_enabled_members_still_notifies_its_initial_null() {
    with_build_context(|ctx| {
        let mut host = host(ctx, false);
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        let log = Rc::new(RefCell::new(Vec::new()));
        let events = log.clone();
        let state = TabsState::<String>::automatic();
        model
            .configure(
                ctx,
                &state,
                TabsEvents::new(move |next, e| {
                    events.borrow_mut().push((next.cloned(), e.reason));
                    Ok(())
                }),
            )
            .unwrap();
        let all_disabled = StateCell::new(true);
        let _a = Node::new(
            ctx,
            host.a.as_mut(),
            &model,
            Kind::Tab,
            Some(host.root.id()),
            "account".to_owned(),
            all_disabled,
        )
        .unwrap();
        model.prepare(ctx).unwrap();
        assert_eq!(*log.borrow(), vec![(None, TabsChangeReason::Initial)]);
        assert_eq!(*state.value.get_ref(), None);
        model.prepare(ctx).unwrap();
        assert_eq!(log.borrow().len(), 1);
    });
}

#[test]
fn an_explicit_initial_selection_is_available_before_paint_bindings_are_created() {
    with_build_context(|ctx| {
        let mut host = host(ctx, false);
        let model = Model::new(ctx, host.root.as_ref()).unwrap();
        model
            .configure(
                ctx,
                &TabsState::new(Some("account".to_owned())),
                TabsEvents::default(),
            )
            .unwrap();
        let node = Node::new(
            ctx,
            host.a.as_mut(),
            &model,
            Kind::Tab,
            Some(host.root.id()),
            "account".to_owned(),
            StateCell::new(false),
        )
        .unwrap();
        assert!(
            node.selected().get_val(),
            "initial active styles must not start as an inactive-to-active hover animation"
        );
    });
}

#[test]
fn native_roving_tab_stops_match_the_browser_when_leaving_returning_or_removing_focus() {
    let cases: Vec<serde_json::Value> = serde_json::from_str(include_str!(
        "../../../tests/fixtures/tabs-browser-focus.json"
    ))
    .unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        with_build_context(|ctx| {
            let kind = case["kind"].as_str().unwrap();
            let mut host = host(ctx, false);
            let model = Model::new(ctx, host.root.as_ref()).unwrap();
            let state = if kind == "all-disabled" {
                TabsState::automatic()
            } else {
                TabsState::new(Some("account".to_owned()))
            };
            model.configure(ctx, &state, TabsEvents::default()).unwrap();
            let disabled = StateCell::new(kind == "all-disabled");
            let nodes = nodes(ctx, &mut host, &model, &disabled, kind == "all-disabled");
            let roots = [&host.a, &host.b, &host.c, &host.d];
            let list = TabsListState::default();
            let mut focused = None;
            for step in case["steps"].as_array().unwrap() {
                let action = step["action"].as_str().unwrap();
                match action {
                    "initial" => {}
                    "focus-account" => {
                        model.focus(&nodes[0]);
                        focused = Some(0);
                    }
                    "next" => {
                        let from = focused.unwrap();
                        let target = model
                            .target(&nodes[from], NamedKey::ArrowRight, &list)
                            .unwrap();
                        let next = nodes.iter().position(|n| n.id() == target).unwrap();
                        model.focus(&nodes[next]);
                        focused = Some(next);
                    }
                    "leave" => {
                        if let Some(at) = focused.take() {
                            model.blur(&nodes[at]);
                        }
                    }
                    "return" => {
                        let at = roots
                            .iter()
                            .position(|r| r.interaction_handle().is_tab_stop())
                            .unwrap();
                        model.focus(&nodes[at]);
                        focused = Some(at);
                    }
                    "remove" => {
                        nodes[1].retire();
                        focused = None;
                    }
                    "disable" => {
                        disabled.set(true);
                    }
                    _ => panic!("unexpected browser action"),
                }
                model.prepare(ctx).unwrap();
                let actual:Vec<_>=nodes.iter().zip(roots).filter(|(n,_)|n.alive()).map(|(n,r)|serde_json::json!({"id":format!("default-{}",n.value().unwrap()),"tabIndex":if r.interaction_handle().is_tab_stop(){0}else{-1}})).collect();
                assert_eq!(
                    serde_json::Value::Array(actual),
                    step["tabs"],
                    "{kind} {action}"
                );
            }
        });
    }
}
