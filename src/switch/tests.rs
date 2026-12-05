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
