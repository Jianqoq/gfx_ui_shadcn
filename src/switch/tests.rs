use super::*;
use crate::data::Reading;
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};
use std::rc::Rc;

#[test]
fn authored_attributes_keep_the_same_root_and_release_replaced_sources() {
    with_build_context(|ctx| {
        let mut switch = SwitchRender::<DynChildren>::build(ctx).unwrap();
        let id = switch.root.id();
        let theme = Theme::default();
        let old_state = CheckableState::default();
        let current = CheckableState::new(true);
        let authored = State::new(
            Attributes::default()
                .with("slot", "authored")
                .without("checked"),
        );
        let data = Reading::new(ctx, Rc::downgrade(&switch.get_base().get_redraw_signal()));
        let setup = |name, attributes| SwitchRenderProps {
            switch: SwitchProps {
                accessible_name: name,
                size: SwitchSize::Sm,
            },
            native_button: true,
            attributes,
            ..Default::default()
        };
        switch
            .configure_render(
                ctx,
                &theme,
                &old_state,
                setup("Old", None),
                Default::default(),
            )
            .unwrap();
        switch
            .configure_render(
                ctx,
                &theme,
                &current,
                setup("Current", Some(&authored)),
                Default::default(),
            )
            .unwrap();
        switch.automation_id("switch");
        let snapshot = settled_semantic_snapshot(switch.as_mut(), ctx, (96., 96.)).unwrap();
        let node = snapshot.unique_node_by_automation_id("switch").unwrap();
        assert_eq!(switch.id(), id);
        assert_eq!(node.name.as_deref(), Some("Current"));
        assert_eq!(node.role, SemanticRole::Switch);
        assert_eq!(node.checked, Some(true));
        assert_eq!(data.value(ctx, id, "slot").as_deref(), Some("authored"));
        assert_eq!(data.value(ctx, id, "size").as_deref(), Some("sm"));
        assert!(!data.contains(ctx, id, "checked"));
        authored.set(Attributes::default());
        assert!(data.contains(ctx, id, "checked"));
        assert_eq!(data.value(ctx, id, "slot").as_deref(), Some("switch"));
        old_state.disabled.set(true);
        old_state.checked.set(true);
        old_state.checked.set(false);
        assert!(data.contains(ctx, id, "checked") && !data.contains(ctx, id, "disabled"));
        current.checked.set(false);
        current.disabled.set(true);
        assert!(data.contains(ctx, id, "unchecked") && data.contains(ctx, id, "disabled"));
        assert!(!data.contains(ctx, id, "checked"));
    });
}

#[test]
fn invalid_form_owner_preserves_the_live_anchor_until_successful_reconfiguration() {
    use crate::{data::SourceElement, form::Form};

    with_build_context(|ctx| {
        let mut switch = SwitchRender::<DynChildren>::build(ctx).unwrap();
        let id = switch.id();
        switch.automation_id("switch");
        let theme = Theme::default();
        let checked = CheckableState::new(true);
        let anchor = SwitchRenderLink::new("#saved", |_, _| Ok(()));
        switch
            .configure_render(
                ctx,
                &theme,
                &checked,
                SwitchRenderProps {
                    link: Some(&anchor),
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        let data = Reading::new(ctx, Rc::downgrade(&switch.get_base().get_redraw_signal()));
        settled_semantic_snapshot(switch.as_mut(), ctx, (96., 96.)).unwrap();
        assert!(data.element(ctx, id) == Some(SourceElement::Link));

        let next = CheckableState::new(false);
        with_build_context(|foreign| {
            let foreign_form = Form::build(foreign).unwrap();
            assert!(
                switch
                    .configure_render(
                        ctx,
                        &theme,
                        &next,
                        SwitchRenderProps {
                            native_button: true,
                            form: ButtonFormProps {
                                button_type: ButtonType::Submit,
                                owner: Some(&foreign_form.context()),
                                ..Default::default()
                            },
                            ..Default::default()
                        },
                        Default::default()
                    )
                    .is_err()
            );
        });
        let snapshot = settled_semantic_snapshot(switch.as_mut(), ctx, (96., 96.)).unwrap();
        let original = snapshot.unique_node_by_automation_id("switch").unwrap();
        assert!(data.element(ctx, id) == Some(SourceElement::Link));
        assert_eq!(original.url.as_deref(), Some("#saved"));
        assert_eq!(original.checked, Some(true));

        switch
            .configure_render(
                ctx,
                &theme,
                &next,
                SwitchRenderProps {
                    native_button: true,
                    ..Default::default()
                },
                Default::default(),
            )
            .unwrap();
        let snapshot = settled_semantic_snapshot(switch.as_mut(), ctx, (96., 96.)).unwrap();
        let current = snapshot.unique_node_by_automation_id("switch").unwrap();
        assert!(data.element(ctx, id) == Some(SourceElement::Button));
        assert_eq!(current.id, original.id);
        assert_eq!(current.role, SemanticRole::Switch);
        assert_eq!(current.checked, Some(false));
        assert!(current.url.is_none());
    });
}
