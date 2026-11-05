use super::*;
use crate::{
    combobox::{Combobox, ComboboxState},
    input::InputProps,
    theme::FONT_INTER,
};
use gfx_ui::{elements::Rect, macros::component, testing::with_build_context};
#[component(hierarchy:root {owner field {input}})]
struct Host {
    #[child]
    root: Rect,
    #[child]
    owner: Combobox,
    #[child]
    field: Rect,
    #[child]
    input: ComboboxChipsInput,
}
fn host(ctx: &mut BuildContext) -> (Box<Host>, ComboboxState<String>) {
    ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
    let mut host = Host::build(ctx).unwrap();
    host.root.width(px(900.)).height(px(650.)).pad(px(24.));
    host.field
        .width(px(280.))
        .height(px(20.))
        .flex_direction(flex_row());
    let state = ComboboxState::multiple_values(vec!["Apple".to_owned()]);
    host.owner
        .configure(ctx, &state, Default::default(), None, Some("en-US"))
        .unwrap();
    host.input
        .configure(
            ctx,
            &Theme::default(),
            &host.owner.context(),
            InputProps {
                accessible_name: "Fruit",
                placeholder: "Choose fruit",
            },
        )
        .unwrap();
    host.input.automation_id("bare-input");
    (host, state)
}
#[test]
fn bare_editor_keeps_source_dimensions_semantics_and_live_query_without_touching_selection() {
    with_build_context(|ctx| {
        let (mut host, state) = host(ctx);
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let node = snapshot.unique_node_by_automation_id("bare-input").unwrap();
        assert_eq!(node.role, gfx_ui::semantics::SemanticRole::EditableComboBox);
        assert_eq!(node.name.as_deref(), Some("Fruit"));
        assert_eq!((node.bounds.width, node.bounds.height), (280., 20.));
        state.input_value.set("bl".to_owned());
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        assert_eq!(host.input.inner.root.text.editing_handle().text(), "bl");
        assert_eq!(state.value.get_ref().values(), &["Apple".to_owned()]);
        host.field.width(px(32.));
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (450., 650.)).unwrap();
        let node = snapshot.unique_node_by_automation_id("bare-input").unwrap();
        assert_eq!((node.bounds.width, node.bounds.height), (64., 20.));
    });
}
#[test]
fn foreign_reconfiguration_does_not_retire_original_editor_bindings() {
    with_build_context(|ctx| {
        let (mut host, state) = host(ctx);
        with_build_context(|other| {
            let (foreign, _) = self::host(other);
            assert!(
                host.input
                    .configure(
                        other,
                        &Theme::default(),
                        &foreign.owner.context(),
                        InputProps {
                            accessible_name: "Foreign",
                            placeholder: ""
                        }
                    )
                    .is_err()
            );
        });
        state.input_value.set("retained".to_owned());
        state.disabled.set(true);
        let snapshot = crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("bare-input")
                .unwrap()
                .disabled
        );
        assert_eq!(
            host.input.inner.root.text.editing_handle().text(),
            "retained"
        );
    });
}
#[test]
fn removing_the_root_retires_the_still_retained_bare_editor() {
    with_build_context(|ctx| {
        let (mut host, _) = host(ctx);
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        host.owner.drop_widget(ctx).unwrap();
        let snapshot = crate::test_frames::idle(host.field.as_mut(), ctx, (900., 650.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("bare-input")
                .unwrap()
                .disabled
        );
    });
}

#[test]
fn bare_input_publishes_and_retires_its_default_anchor_and_focus_reference() {
    with_build_context(|ctx| {
        let (mut host, _) = host(ctx);
        let context = host.owner.context();
        crate::test_frames::idle(host.as_mut(), ctx, (900., 650.)).unwrap();
        let model = context.model().unwrap();
        assert_eq!(model.0.input.get(), Some(host.input.id()));
        assert!(
            model.0.anchor.get_val().is_some(),
            "a bare Input is still the default positioner reference"
        );
        host.input.drop_widget(ctx).unwrap();
        assert!(
            model.0.input.get().is_none(),
            "unmounted native editors must not remain focus targets"
        );
        assert!(model.0.anchor.get_val().is_none());
    });
}
