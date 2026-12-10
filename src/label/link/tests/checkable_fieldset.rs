use crate::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    field::{FieldSet, GroupKind},
    label::{Label, LabelProps},
    switch::{Switch, SwitchProps},
    theme::Theme,
};
use gfx_ui::{
    build::Widget,
    elements::Rect,
    macros::component,
    testing::{settled_semantic_snapshot, with_build_context},
    var::StateCell,
};

#[component(hierarchy:root { label fieldset })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    fieldset: FieldSet,
}

#[test]
fn a_label_reads_the_live_disability_of_the_generated_checkable_input() {
    with_build_context(|ctx| {
        let mut scene = Scene::build(ctx).unwrap();
        let theme = Theme::default();
        let disabled = StateCell::new(false);
        scene
            .fieldset
            .configure(&theme, Some(&disabled), GroupKind::Default);
        scene
            .label
            .configure(ctx, &theme, LabelProps::default())
            .unwrap();
        let checkbox = StateCell::new(None);
        let toggle = StateCell::new(None);
        let handle = scene.fieldset.content.handle();
        let id = checkbox.clone();
        handle
            .push_with::<Checkbox, _>(move |control, ctx| {
                control.configure(
                    ctx,
                    &Theme::default(),
                    &CheckableState::default(),
                    CheckboxProps::default(),
                    CheckableEvents::default(),
                )?;
                id.set(Some(control.id()));
                Ok(())
            })
            .unwrap();
        let id = toggle.clone();
        handle
            .push_with::<Switch, _>(move |control, ctx| {
                control.configure(
                    ctx,
                    &Theme::default(),
                    &CheckableState::default(),
                    SwitchProps::default(),
                    CheckableEvents::default(),
                )?;
                id.set(Some(control.id()));
                Ok(())
            })
            .unwrap();
        let link = scene.label.link();
        let index = link
            .relations
            .borrow()
            .as_ref()
            .unwrap()
            .index
            .upgrade()
            .unwrap();
        for state in [false, true, false] {
            disabled.set(state);
            settled_semantic_snapshot(scene.as_mut(), ctx, (360., 180.)).unwrap();
            for (name, id) in [
                ("Checkbox", checkbox.get_val()),
                ("Switch", toggle.get_val()),
            ] {
                assert_eq!(
                    index.native_action_enabled(id.unwrap()),
                    Some(!state),
                    "{name}: Label availability follows the generated input's disabled state"
                );
            }
        }
    });
}
