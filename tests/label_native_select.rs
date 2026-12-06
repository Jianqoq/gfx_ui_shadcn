//! The HTML select remains labelable in either input mode and when disabled.
#[path = "support/frames.rs"]
mod frames;

use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, testing::with_build_context},
    label::{Label, LabelProps},
    native_select::{NativeSelect, NativeSelectEvents, NativeSelectProps, NativeSelectState},
    theme::{FONT_INTER, Theme},
};

#[test]
fn implicit_label_names_single_and_multiple_selects_until_a_name_is_authored() {
    for (disabled, multiple, authored_name) in [
        (false, false, None),
        (false, true, None),
        (true, false, None),
        (false, false, Some("Favorite fruit")),
    ] {
        with_build_context(|ctx| {
            ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
            let theme = Theme::default();
            let mut label = Label::build(ctx).unwrap();
            label.automation_id("label");
            label
                .configure(
                    ctx,
                    &theme,
                    LabelProps {
                        text: "Choose fruit",
                        has_custom_content: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            label
                .content
                .handle()
                .push_with::<NativeSelect, _>(move |select, ctx| {
                    let state = NativeSelectState::default();
                    state.disabled.set(disabled);
                    state.multiple.set(multiple);
                    select.configure(
                        ctx,
                        &theme,
                        &state,
                        NativeSelectProps {
                            accessible_name: authored_name,
                            ..Default::default()
                        },
                        NativeSelectEvents::default(),
                    )?;
                    select.automation_id("select");
                    Ok(())
                })
                .unwrap();

            let snapshot = frames::idle(label.as_mut(), ctx, (500., 160.)).unwrap();
            let label = snapshot.unique_node_by_automation_id("label").unwrap();
            let select = snapshot.unique_node_by_automation_id("select").unwrap();
            // Layout snapshots publish relations, and UI Automation resolves their names.
            assert_eq!(label.name.as_deref(), Some("Choose fruit"));
            assert_eq!(select.name.as_deref(), authored_name);
            assert_eq!(
                select.labelled_by.contains(&label.id),
                authored_name.is_none()
            );
            assert_eq!(select.disabled, disabled);
        });
    }
}
