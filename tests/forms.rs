//! Public native form ownership/order, reactive Input readout and teardown/candidate isolation.
#[path = "support/context.rs"]
mod font_context;
use font_context::with_fonts as with_build_context;
use gfx_ui_shadcn::{
    form::{FieldProps, Form, FormEvents, FormProps},
    gfx_ui::{
        build::Widget,
        elements::{DynChildren, Rect},
        macros::component,
    },
    input::{Input, InputEvents, InputProps, InputState},
    theme::Theme,
};
#[component(hierarchy:root {main {first second} other})]
struct Case {
    #[child]
    root: DynChildren,
    #[child]
    main: Form,
    #[child]
    first: Input,
    #[child]
    second: Input,
    #[child]
    other: Form,
}
fn setup(ctx: &mut gfx_ui_shadcn::gfx_ui::build::BuildContext) -> Box<Case> {
    let mut case = Case::build(ctx).unwrap();
    let theme = Theme::default();
    case.first
        .configure(
            ctx,
            &theme,
            &InputState::new("first"),
            InputProps {
                accessible_name: "First",
                ..Default::default()
            },
            InputEvents::default(),
        )
        .unwrap();
    case.second
        .configure(
            ctx,
            &theme,
            &InputState::new("second"),
            InputProps {
                accessible_name: "Second",
                ..Default::default()
            },
            InputEvents::default(),
        )
        .unwrap();
    case.main
        .configure(ctx, FormProps::default(), FormEvents::default())
        .unwrap();
    case
}
#[test]
fn named_and_repeated_entries_follow_native_tree_order_and_bindings_have_one_owner() {
    with_build_context(|ctx| {
        let case = setup(ctx);
        let main = case.main.context();
        let other = case.other.context();
        // Binding order does not replace actual document order.
        main.bind(
            ctx,
            case.second.as_ref(),
            FieldProps {
                name: Some("value"),
            },
        )
        .unwrap();
        main.bind(
            ctx,
            case.first.as_ref(),
            FieldProps {
                name: Some("value"),
            },
        )
        .unwrap();
        assert_eq!(
            main.data(ctx).unwrap().get_all("value").collect::<Vec<_>>(),
            ["first", "second"]
        );
        other
            .bind(
                ctx,
                case.first.as_ref(),
                FieldProps {
                    name: Some("moved"),
                },
            )
            .unwrap();
        assert_eq!(
            main.data(ctx).unwrap().entries,
            [("value".into(), "second".into())]
        );
        assert_eq!(
            other.data(ctx).unwrap().entries,
            [("moved".into(), "first".into())]
        );
        ctx.remove(case.first.id()).unwrap();
        assert!(other.data(ctx).unwrap().entries.is_empty());
        ctx.remove(case.main.id()).unwrap();
        assert!(main.data(ctx).is_err());
    });
}
#[test]
fn input_reconfiguration_updates_the_existing_binding_and_unnamed_required_still_validates() {
    with_build_context(|ctx| {
        let mut case = setup(ctx);
        let owner = case.main.context();
        owner
            .bind(ctx, case.first.as_ref(), FieldProps::default())
            .unwrap();
        let state = InputState::new("");
        state.required.set(true);
        case.first
            .configure(
                ctx,
                &Theme::default(),
                &state,
                InputProps {
                    accessible_name: "First",
                    ..Default::default()
                },
                InputEvents::default(),
            )
            .unwrap();
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        assert!(!owner.check_validity(ctx).unwrap());
        state.read_only.set(true);
        assert!(owner.check_validity(ctx).unwrap());
        state.read_only.set(false);
        state.disabled.set(true);
        assert!(owner.check_validity(ctx).unwrap());
    });
}
#[test]
fn a_rejected_candidate_cannot_reassign_a_committed_controls_form() {
    use gfx_ui_shadcn::gfx_ui::testing::semantic_snapshot;
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let case = setup(ctx);
        let main = case.main.context();
        let other = case.other.context();
        main.bind(
            ctx,
            case.first.as_ref(),
            FieldProps {
                name: Some("original"),
            },
        )
        .unwrap();
        let case = Rc::new(RefCell::new(case));
        let shared = case.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<Rect, _>(move |_, ctx| {
                other.bind(
                    ctx,
                    shared.borrow().first.as_ref(),
                    FieldProps {
                        name: Some("rejected"),
                    },
                )?;
                Ok(())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (100., 100.)).is_err());
        assert_eq!(
            main.data(ctx).unwrap().entries,
            [("original".into(), "first".into())]
        );
    });
}
#[test]
fn foreign_window_controls_cannot_be_bound_even_when_numeric_ids_collide() {
    with_build_context(|first| {
        let form = Form::build(first).unwrap();
        with_build_context(|second| {
            let mut input = Input::build(second).unwrap();
            input
                .configure(
                    second,
                    &Theme::default(),
                    &InputState::new("foreign"),
                    InputProps {
                        accessible_name: "Foreign",
                        ..Default::default()
                    },
                    InputEvents::default(),
                )
                .unwrap();
            assert!(
                form.context()
                    .bind(
                        first,
                        input.as_ref(),
                        FieldProps {
                            name: Some("foreign")
                        }
                    )
                    .is_err()
            );
        });
    });
}

#[path = "forms/radio.rs"]
mod radio;

#[path = "forms/lifecycle.rs"]
mod lifecycle;

#[path = "forms/text.rs"]
mod text;
