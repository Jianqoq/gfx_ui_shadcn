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

#[test]
fn popup_active_descendant_belongs_to_the_actual_input_owner() {
    with_build_context(|ctx| {
        let mut scene = super::test_scene::setup(ctx, &NativeSelectState::default());
        scene.select.automation_id("select");
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        scene.select.body_mut().a.automation_id("first-option");
        scene.select.body_mut().b.automation_id("second-option");
        scene.select.model.toggle_open().unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let first = snapshot
            .unique_node_by_automation_id("first-option")
            .unwrap()
            .id;
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("select")
                .unwrap()
                .active_descendant,
            Some(first),
            "the system projects active descendant from the input owner, not its unfocused popup"
        );
        scene
            .select
            .model
            .key(
                &gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::ArrowDown),
                gfx_ui::input::ModifiersState::empty(),
            )
            .unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let second = snapshot
            .unique_node_by_automation_id("second-option")
            .unwrap()
            .id;
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("select")
                .unwrap()
                .active_descendant,
            Some(second)
        );
        scene.select.model.dismiss_popup().unwrap();
        let snapshot = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("select")
                .unwrap()
                .active_descendant,
            None
        );
    });
}

#[test]
fn accessibility_selection_updates_popup_focus_but_keeps_an_existing_keyboard_preview() {
    with_build_context(|ctx| {
        let mut scene = super::test_scene::setup(ctx, &NativeSelectState::default());
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let a = scene.select.body_mut().a.id();
        let b = scene.select.body_mut().b.id();
        let c = scene.select.body_mut().c.id();
        scene.select.model.toggle_open().unwrap();
        scene.select.model.choose_accessibility(b).unwrap();
        assert_eq!(
            scene.select.model.popup_active().get_val(),
            Some(b),
            "an accessibility choice replaces the active option when there is no keyboard preview"
        );
        scene
            .select
            .model
            .key(
                &gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::ArrowDown),
                gfx_ui::input::ModifiersState::empty(),
            )
            .unwrap();
        scene.select.model.choose_accessibility(a).unwrap();
        assert_eq!(scene.select.model.popup_active().get_val(), Some(c));
        assert_eq!(scene.select.context().snapshot().unwrap().value, "a");
        assert_eq!(&*scene.select.model.view().text.get_ref(), "Cherry");
    });
}

#[test]
fn frozen_controlled_accessibility_choice_keeps_the_restored_popup_focus() {
    with_build_context(|ctx| {
        let state = NativeSelectState::controlled(gfx_ui::var::State::new(
            crate::native_select::NativeSelectValue::Single(Some("b".into())),
        ));
        let mut scene = super::test_scene::setup(ctx, &state);
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        let b = scene.select.body_mut().b.id();
        let c = scene.select.body_mut().c.id();
        scene.select.model.toggle_open().unwrap();
        scene.select.model.choose_accessibility(c).unwrap();
        assert_eq!(scene.select.context().snapshot().unwrap().value, "b");
        assert_eq!(scene.select.model.popup_active().get_val(), Some(b));
    });
}

#[test]
fn multiple_owner_exposes_its_keyboard_cursor_without_an_extra_focus_target() {
    with_build_context(|ctx| {
        let state = NativeSelectState::multiple(vec!["a".into(), "c".into()]);
        let mut scene = super::test_scene::setup(ctx, &state);
        scene.select.automation_id("select");
        scene.select.body_mut().a.automation_id("first-option");
        scene.select.body_mut().b.automation_id("second-option");
        frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        scene.select.model.view().focused.set(true);
        let focused = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(
            focused
                .unique_node_by_automation_id("select")
                .unwrap()
                .active_descendant,
            Some(
                focused
                    .unique_node_by_automation_id("first-option")
                    .unwrap()
                    .id
            )
        );
        scene
            .select
            .model
            .key(
                &gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::ArrowDown),
                gfx_ui::input::ModifiersState::empty(),
            )
            .unwrap();
        let moved = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(
            moved
                .unique_node_by_automation_id("select")
                .unwrap()
                .active_descendant,
            Some(
                moved
                    .unique_node_by_automation_id("second-option")
                    .unwrap()
                    .id
            )
        );
        scene.select.model.view().focused.set(false);
        let blurred = frames::idle(scene.as_mut(), ctx, (760., 540.)).unwrap();
        assert_eq!(
            blurred
                .unique_node_by_automation_id("select")
                .unwrap()
                .active_descendant,
            None
        );
    });
}
