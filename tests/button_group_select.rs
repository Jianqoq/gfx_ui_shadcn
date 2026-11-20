#[path = "../examples/support/button_group_select_fixture.rs"]
mod fixture;

use gfx_ui_shadcn::{
    button_group::{ButtonGroupState, Orientation},
    gfx_ui::{
        build::Widget,
        testing::{settled_semantic_snapshot, with_build_context},
    },
    theme::{FONT_INTER, Theme},
};

#[test]
fn group_reorders_and_reorients_select_triggers_without_losing_identity_or_form_values() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let theme = Theme::default();
        let state = ButtonGroupState::default();
        let mut scene = fixture::Scene::build(ctx).unwrap();
        scene.configure(ctx, &theme, &state).unwrap();
        let group = scene.pair.group.handle();
        let owner = scene.pair.last.context();
        let form = owner.form_snapshot(Some("currency")).unwrap();
        assert_eq!(form.entries, [("currency".to_owned(), "usd".to_owned())]);
        assert!(owner.form_snapshot(None).unwrap().entries.is_empty());

        let take = |scene: &mut fixture::Scene, ctx: &mut _| {
            let snapshot = settled_semantic_snapshot(scene, ctx, (520., 580.)).unwrap();
            ["pair-pair-first", "pair-pair-last"].map(|name| {
                let node = snapshot.unique_node_by_automation_id(name).unwrap();
                (node.id, node.bounds)
            })
        };
        let initial = take(scene.as_mut(), ctx);
        let [first, last]: [_; 2] = group.child_ids().try_into().unwrap();
        assert_eq!(initial[0].1.width, 128.);
        assert!(initial[1].1.width < 128.);
        assert_eq!(initial[1].1.x - initial[0].1.x, 128.);

        state.orientation.set(Orientation::Vertical);
        let vertical = take(scene.as_mut(), ctx);
        assert_eq!(vertical[0].1.width, 128.);
        assert!(vertical[1].1.width < 128.);
        assert_eq!(vertical[0].1.x, vertical[1].1.x);
        assert_eq!(vertical[1].1.y - vertical[0].1.y, vertical[0].1.height);

        group.move_child(last, 0).unwrap();
        let reordered = take(scene.as_mut(), ctx);
        assert_eq!(group.child_ids(), [last, first]);
        assert_eq!(reordered.map(|entry| entry.0), initial.map(|entry| entry.0));
        assert_eq!(reordered[0].1.y - reordered[1].1.y, reordered[1].1.height);
        assert_eq!(owner.form_snapshot(Some("currency")).unwrap(), form);
    });
}
