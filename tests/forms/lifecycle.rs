//! Ownership transactions and callback lifetime, independently of field-specific rendering.
use super::*;
#[test]
fn rejected_new_fields_release_readers_and_do_not_change_the_committed_form() {
    use gfx_ui_shadcn::{
        form::{Control, FieldSnapshot},
        gfx_ui::testing::semantic_snapshot,
    };
    use std::{cell::RefCell, rc::Rc};
    with_build_context(|ctx| {
        let case = setup(ctx);
        let owner = case.main.context();
        owner
            .bind(
                ctx,
                case.first.as_ref(),
                FieldProps {
                    name: Some("original"),
                },
            )
            .unwrap();
        let token = Rc::new(());
        let weak = Rc::downgrade(&token);
        let pending = Rc::new(RefCell::new(Some(token)));
        let binding = owner.clone();
        let mut host = DynChildren::build(ctx).unwrap();
        host.handle()
            .push_with::<Input, _>(move |input, ctx| {
                let token = pending.borrow_mut().take().unwrap();
                let reader = Control::new(ctx, move |_| {
                    let _ = &token;
                    Ok(FieldSnapshot::default())
                });
                binding.bind_control(
                    ctx,
                    input.as_ref(),
                    FieldProps {
                        name: Some("rejected"),
                    },
                    reader,
                )?;
                Err(anyhow::anyhow!("Reject this candidate after registering its field").into())
            })
            .unwrap();
        assert!(semantic_snapshot(host.as_mut(), ctx, (100., 100.)).is_err());
        assert!(
            weak.upgrade().is_none(),
            "rolled-back field retained its value reader"
        );
        assert_eq!(
            owner.data(ctx).unwrap().entries,
            [("original".into(), "first".into())]
        );
    });
}
#[test]
fn replacing_ownership_and_retiring_forms_release_old_readers_and_handlers() {
    use gfx_ui_shadcn::form::{Control, FieldSnapshot};
    use std::rc::Rc;
    with_build_context(|ctx| {
        let case = setup(ctx);
        let main = case.main.context();
        let other = case.other.context();
        let token = Rc::new(());
        let weak = Rc::downgrade(&token);
        let reader = Control::new(ctx, move |_| {
            let _ = &token;
            Ok(FieldSnapshot::default())
        });
        main.bind_control(ctx, case.first.as_ref(), FieldProps::default(), reader)
            .unwrap();
        other
            .bind(ctx, case.first.as_ref(), FieldProps { name: Some("new") })
            .unwrap();
        assert!(
            weak.upgrade().is_none(),
            "replaced lease retained the old reader"
        );
        let token = Rc::new(());
        let weak = Rc::downgrade(&token);
        case.main
            .configure(
                ctx,
                FormProps::default(),
                FormEvents {
                    on_submit: Some(Rc::new(move |_, _| {
                        let _ = &token;
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        case.main
            .configure(ctx, FormProps::default(), FormEvents::default())
            .unwrap();
        assert!(
            weak.upgrade().is_none(),
            "reconfiguration retained an old submit handler"
        );
        let token = Rc::new(());
        let weak = Rc::downgrade(&token);
        let reader = Control::new(ctx, move |_| {
            let _ = &token;
            Ok(FieldSnapshot::default())
        });
        main.bind_control(ctx, case.second.as_ref(), FieldProps::default(), reader)
            .unwrap();
        ctx.remove(case.main.id()).unwrap();
        assert!(
            weak.upgrade().is_none(),
            "retired form retained a live reader"
        );
        assert!(main.data(ctx).is_err());
    });
}

#[test]
fn empty_forms_and_failed_foreign_reads_have_no_side_effects() {
    with_build_context(|ctx| {
        let form = Form::build(ctx).unwrap();
        let owner = form.context();
        assert!(owner.data(ctx).unwrap().entries.is_empty());
        assert!(owner.check_validity(ctx).unwrap());
        with_build_context(|other| assert!(owner.data(other).is_err()));
        assert!(owner.check_validity(ctx).unwrap());
    });
}

#[test]
fn rejected_candidates_cannot_replace_committed_form_handlers() {
    use gfx_ui_shadcn::gfx_ui::testing::semantic_snapshot;
    use std::rc::Rc;
    with_build_context(|ctx| {
        let case = setup(ctx);
        let token = Rc::new(());
        let weak = Rc::downgrade(&token);
        case.main
            .configure(
                ctx,
                FormProps::default(),
                FormEvents {
                    on_submit: Some(Rc::new(move |_, _| {
                        let _ = &token;
                        Ok(())
                    })),
                    ..Default::default()
                },
            )
            .unwrap();
        let committed = Rc::new(case);
        let mut candidate = DynChildren::build(ctx).unwrap();
        candidate
            .handle()
            .push_with::<Rect, _>(move |_, ctx| {
                committed
                    .main
                    .configure(ctx, FormProps::default(), FormEvents::default())?;
                Err(anyhow::anyhow!("Reject candidate after reconfiguring a committed form").into())
            })
            .unwrap();
        assert!(semantic_snapshot(candidate.as_mut(), ctx, (100., 100.)).is_err());
        assert!(
            weak.upgrade().is_some(),
            "candidate configuration retired committed handlers"
        );
    });
}
