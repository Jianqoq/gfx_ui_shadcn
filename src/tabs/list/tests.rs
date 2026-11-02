use super::*;
use crate::tabs::{Tabs, TabsEvents, TabsState};
use gfx_ui::{testing::with_build_context, var::StateCell};
#[test]
fn replacing_list_inputs_keeps_existing_descendant_contexts_live_and_retires_old_sources() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut root = Tabs::build(ctx).unwrap();
        root.configure(ctx, &TabsState::default(), TabsEvents::default())
            .unwrap();
        let mut list = TabsList::build(ctx).unwrap();
        let initial = TabsListState::default();
        list.configure(ctx, &theme, &root.context(), &initial, None)
            .unwrap();
        let retained = list.context().unwrap();
        let next = TabsListState {
            activate_on_focus: StateCell::new(true),
            loop_focus: StateCell::new(false),
            variant: StateCell::new(TabsVariant::Line),
            ..Default::default()
        };
        list.configure(ctx, &theme, &root.context(), &next, None)
            .unwrap();
        assert!(
            retained.validate(ctx).is_ok(),
            "reconfiguring a live List must not retire its descendant context"
        );
        assert!(retained.state.activate_on_focus.get_val());
        assert!(!retained.state.loop_focus.get_val());
        assert_eq!(retained.state.variant.get_val(), TabsVariant::Line);
        next.activate_on_focus.set(false);
        assert!(!retained.state.activate_on_focus.get_val());
        initial.activate_on_focus.set(true);
        assert!(!retained.state.activate_on_focus.get_val());
        ctx.remove(list.id()).unwrap();
        assert!(retained.validate(ctx).is_err());
    });
}

#[test]
fn rebinding_a_list_to_a_new_root_retires_only_the_old_root_context() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut first = Tabs::build(ctx).unwrap();
        let mut second = Tabs::build(ctx).unwrap();
        for root in [&mut first, &mut second] {
            root.configure(ctx, &TabsState::default(), TabsEvents::default())
                .unwrap();
        }
        let mut list = TabsList::build(ctx).unwrap();
        list.configure(
            ctx,
            &theme,
            &first.context(),
            &TabsListState::default(),
            None,
        )
        .unwrap();
        let old = list.context().unwrap();
        list.configure(
            ctx,
            &theme,
            &second.context(),
            &TabsListState::default(),
            None,
        )
        .unwrap();
        assert!(
            old.validate(ctx).is_err(),
            "a context from another Root must retire"
        );
        let next = list.context().unwrap();
        assert!(
            next.validate(ctx).is_ok(),
            "replacement must expose a live context"
        );
        assert!(next.root.same_owner(&second.context()));
    });
}
