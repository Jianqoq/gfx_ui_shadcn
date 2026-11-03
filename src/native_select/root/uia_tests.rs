//! Actual retained parts must advertise an effective native expansion contract.
use super::*;
use crate::test_frames as frames;
use gfx_ui::testing::with_build_context;
#[test]
fn native_select_expansion_is_actionable_only_for_enabled_single_select() {
    with_build_context(|ctx| {
        let state = NativeSelectState::default();
        let mut scene = super::test_scene::setup(ctx, &state);
        scene.select.automation_id("select");
        let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("select")
                .unwrap()
                .expandable,
            "Windows UIA Expand must invoke the actual native select popup transaction"
        );
        state.disabled.set(true);
        let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert!(
            !snapshot
                .unique_node_by_automation_id("select")
                .unwrap()
                .expandable
        );
        state.disabled.set(false);
        state.multiple.set(true);
        let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let owner = snapshot.unique_node_by_automation_id("select").unwrap();
        assert!(!owner.expandable);
        assert_eq!(owner.expanded, None);
        assert_eq!(owner.has_popup, None);
        assert_eq!(
            owner.value, None,
            "multiple select has selection items, no owner text value"
        );
    });
}
