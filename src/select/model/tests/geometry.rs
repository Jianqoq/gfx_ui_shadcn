//! Rejected dynamic parts must never acquire geometry or pointer ownership from committed parts.
use super::*;
use crate::select::{Select, SelectTrigger, SelectValue};
use crate::theme::Theme;
use gfx_ui::{
    elements::DynChildren, layout::StyleExt, prelude::*, testing::settled_semantic_snapshot,
};
#[component(hierarchy:root {select trigger})]
struct Native {
    #[child]
    root: DynChildren,
    #[child]
    select: Select<String>,
    #[child]
    trigger: SelectTrigger<String, SelectValue>,
}
fn with_committed(check: impl FnOnce(&mut Native, &mut BuildContext, Model<String>, Theme)) {
    with_build_context(|ctx| {
        let mut host = Native::build(ctx).unwrap();
        host.root
            .width(px(300.))
            .height(px(200.))
            .flex_direction(flex_column());
        let theme = Theme::default();
        let state = SelectState::new(Some("banana".to_owned()));
        host.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let owner = host.select.context();
        host.trigger
            .configure(ctx, &theme, &owner, Default::default())
            .unwrap();
        host.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")
            .unwrap();
        settled_semantic_snapshot(host.as_mut(), ctx, (300., 200.)).unwrap();
        let model = owner.model().unwrap();
        check(host.as_mut(), ctx, model, theme);
    });
}
#[test]
fn a_rejected_trigger_cannot_steal_committed_trigger_or_pointer_ownership() {
    with_committed(|host, ctx, model, theme| {
        let original = model.trigger_id();
        assert_eq!(original, Some(host.trigger.id()));
        let owner = host.select.context();
        host.root
            .handle()
            .push_with::<SelectTrigger<String>, _>(move |trigger, ctx| {
                trigger.configure(ctx, &theme, &owner, Default::default())?;
                Err(anyhow::anyhow!("reject the configured Trigger candidate").into())
            })
            .unwrap();
        assert!(settled_semantic_snapshot(host, ctx, (300., 200.)).is_err());
        assert_eq!(model.trigger_id(), original);
        assert_eq!(
            model.0.trigger_pointer.borrow().as_ref().map(|pointer| (
                pointer.owner,
                pointer.movement.is_alive(),
                pointer.release.is_alive()
            )),
            original.map(|id| (id, true, true))
        );
        assert!(
            model.anchor().is_some(),
            "the committed trigger still owns its measured anchor"
        );
    });
}
#[test]
fn a_rejected_authored_value_cannot_replace_committed_geometry_or_accessible_value() {
    with_committed(|host, ctx, model, _| {
        let owner = host.select.context();
        host.trigger
            .content_mut()
            .configure_with(ctx, &owner, |_| "Committed".into())
            .unwrap();
        settled_semantic_snapshot(host, ctx, (300., 200.)).unwrap();
        let original = model.value_geometry();
        assert!(original.is_some());

        host.root
            .handle()
            .push_with::<SelectValue, _>(move |value, ctx| {
                value.configure_with(ctx, &owner, |_| "Rejected".into())?;
                Err(anyhow::anyhow!("reject the configured Value candidate").into())
            })
            .unwrap();
        assert!(settled_semantic_snapshot(host, ctx, (300., 200.)).is_err());
        assert_eq!(model.value_geometry(), original);
        assert_eq!(
            model.view().authored_value.get_ref().as_deref(),
            Some("Committed")
        );
    });
}

#[test]
fn a_committed_formatter_tracks_root_reconfiguration_and_retires_its_projection() {
    with_committed(|host, ctx, model, _| {
        let original = model.state().unwrap().value;
        let owner = host.select.context();
        host.trigger
            .content_mut()
            .configure_with(ctx, &owner, |state| {
                if state.placeholder {
                    "No desk".into()
                } else {
                    state.value.values().join(", ")
                }
            })
            .unwrap();
        settled_semantic_snapshot(host, ctx, (300., 200.)).unwrap();
        assert_eq!(
            model.view().authored_value.get_ref().as_deref(),
            Some("banana")
        );

        let next = SelectState::multiple(vec!["bravo".to_owned(), "alpha".to_owned()]);
        host.select
            .configure(ctx, &next, SelectEvents::default())
            .unwrap();
        original.set(SelectSelection::Single(Some("retired".into())));
        settled_semantic_snapshot(host, ctx, (300., 200.)).unwrap();
        assert_eq!(
            model.view().authored_value.get_ref().as_deref(),
            Some("bravo, alpha")
        );

        next.value.set(SelectSelection::Multiple(vec![]));
        settled_semantic_snapshot(host, ctx, (300., 200.)).unwrap();
        assert_eq!(
            model.view().authored_value.get_ref().as_deref(),
            Some("No desk")
        );

        host.trigger
            .content_mut()
            .configure(ctx, &owner, "Choose")
            .unwrap();
        next.value
            .set(SelectSelection::Single(Some("ordinary".into())));
        settled_semantic_snapshot(host, ctx, (300., 200.)).unwrap();
        assert!(model.view().authored_value.get_ref().is_none());
        assert_eq!(model.view().text.get_ref().as_str(), "ordinary");
    });
}
