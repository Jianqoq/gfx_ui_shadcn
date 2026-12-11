//! Follow real lazy native parts: ARIA relations belong to current exposed owners, not paint alone.
use super::{fixture, frames};
use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        testing::with_build_context,
    },
    select::SelectContext,
    theme::{FONT_INTER, Theme},
};
fn with_case(
    check: impl FnOnce(&mut fixture::Case, &mut BuildContext, &Theme, SelectContext<String>),
) {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        let mut case = fixture::Case::build(ctx).unwrap();
        let theme = Theme::default();
        theme
            .motion
            .set(gfx_ui_shadcn::gfx_ui::motion::MotionPolicy::Instant);
        theme.provide_text_style(ctx, case.id()).unwrap();
        case.configure(
            ctx,
            &theme,
            &serde_json::json!({"id":"semantics","value":"banana"}),
            "light",
        )
        .unwrap();
        let owner = case.select.context();
        owner.open().unwrap();
        check(case.as_mut(), ctx, &theme, owner);
    });
}
#[test]
fn an_open_trigger_controls_its_real_list_and_close_withdraws_the_relation() {
    with_case(|case, ctx, _, owner| {
        let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
        let trigger = snapshot
            .unique_node_by_automation_id("light-semantics-trigger")
            .unwrap();
        let list = snapshot
            .nodes
            .iter()
            .find(|node| node.role == gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::ListBox)
            .unwrap();
        assert_eq!(
            trigger.controls,
            vec![list.id],
            "the real Trigger must expose the List it currently controls"
        );
        owner.close().unwrap();
        let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
        assert!(
            snapshot
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap()
                .controls
                .is_empty()
        );
        owner.open().unwrap();
        let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
        let list = snapshot
            .nodes
            .iter()
            .find(|node| node.role == gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::ListBox)
            .unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap()
                .controls,
            vec![list.id]
        );
    });
}
#[test]
fn a_visible_group_label_has_real_accessible_text_for_its_group_relation() {
    with_case(|case, ctx, _, _| {
        let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
        let group = snapshot
            .unique_node_by_automation_id("light-semantics-group")
            .unwrap();
        let label = snapshot
            .unique_node_by_automation_id("light-semantics-label")
            .unwrap();
        assert_eq!(group.labelled_by, vec![label.id]);
        assert_eq!(
            label.name.as_deref(),
            Some("Fruits"),
            "a label relation to a nameless node cannot name the group for native accessibility"
        );
    });
}

#[test]
fn a_rejected_content_replacement_preserves_the_committed_list_relation() {
    with_case(|case, ctx, theme, _| {
        let initial = frames::idle(case, ctx, (760., 640.)).unwrap();
        let list = initial
            .unique_node_by_automation_id("light-semantics-trigger")
            .unwrap()
            .controls
            .clone();
        assert_eq!(list.len(), 1);
        case.select
            .set_content::<fixture::Menu, _>(ctx, theme, Default::default(), |_, _, _| {
                Err(anyhow::anyhow!("rejected replacement after Content configuration").into())
            })
            .unwrap();
        assert!(frames::idle(case, ctx, (760., 640.)).is_err());
        let retained = frames::idle(case, ctx, (760., 640.)).unwrap();
        assert!(
            retained
                .unique_node_by_automation_id("light-semantics-content")
                .is_some(),
            "the committed popup must remain after rejection"
        );
        assert_eq!(
            retained
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap()
                .controls,
            list,
            "uncommitted Content must not replace or retire the committed List lease"
        );
    });
}

#[test]
fn a_successful_replacement_publishes_the_new_list_and_old_retirement_cannot_clear_it() {
    with_case(|case, ctx, theme, owner| {
        let initial = frames::idle(case, ctx, (760., 640.)).unwrap();
        let old = initial
            .unique_node_by_automation_id("light-semantics-trigger")
            .unwrap()
            .controls
            .clone();
        let palette = theme.clone();
        case.select
            .set_content::<fixture::Menu, _>(
                ctx,
                theme,
                Default::default(),
                move |content, ctx, owner| {
                    content.popup_mut().automation_id("replacement-content");
                    content
                        .body_mut()
                        .configure(ctx, &palette, owner, "replacement", false, None)
                },
            )
            .unwrap();
        let replaced = frames::idle(case, ctx, (760., 640.)).unwrap();
        assert!(
            replaced
                .unique_node_by_automation_id("light-semantics-content")
                .is_none()
        );
        assert!(
            replaced
                .unique_node_by_automation_id("replacement-content")
                .is_some()
        );
        let list = replaced
            .nodes
            .iter()
            .find(|n| n.role == gfx_ui_shadcn::gfx_ui::semantics::SemanticRole::ListBox)
            .unwrap();
        assert!(!old.contains(&list.id));
        assert_eq!(
            replaced
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap()
                .controls,
            [list.id]
        );
        owner.close().unwrap();
        let closed = frames::idle(case, ctx, (760., 640.)).unwrap();
        assert!(
            closed
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap()
                .controls
                .is_empty()
        );
        owner.open().unwrap();
        let reopened = frames::idle(case, ctx, (760., 640.)).unwrap();
        assert_eq!(
            reopened
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap()
                .controls,
            [list.id]
        );
    });
}

#[test]
fn switching_selection_mode_updates_the_mounted_lists_multi_selection_semantics() {
    use gfx_ui_shadcn::gfx_ui::semantics::SemanticRole;
    use gfx_ui_shadcn::select::{SelectEvents, SelectSelection, SelectState};
    with_case(|case, ctx, _, _| {
        let state = SelectState::new(Some("banana".to_owned()));
        state.open.set(true);
        case.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        for multiple in [false, true, false, true] {
            state.value.set(if multiple {
                SelectSelection::Multiple(vec!["banana".into()])
            } else {
                SelectSelection::Single(Some("banana".into()))
            });
            let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
            let list = snapshot
                .nodes
                .iter()
                .find(|n| n.role == SemanticRole::ListBox)
                .unwrap();
            assert_eq!(
                list.multiselectable,
                if multiple { Some(true) } else { None }
            );
        }
    });
}
#[test]
fn field_context_updates_real_trigger_availability_and_validation_without_replacing_the_value() {
    use gfx_ui_shadcn::gfx_ui::{
        semantics::{AutomationValue, SemanticPopup},
        var::State,
    };
    use gfx_ui_shadcn::{
        field::FieldContext,
        select::{SelectEvents, SelectItemLabel, SelectState},
    };
    with_case(|case, ctx, _, _| {
        let field = FieldContext::default();
        let state = SelectState::new(Some("banana".to_owned()))
            .with_items(State::new(vec![SelectItemLabel::new(
                "banana".to_owned(),
                "Banana",
            )]))
            .with_field(&field);
        state.required.set(true);
        case.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        for (disabled, invalid, readonly) in [
            (false, false, false),
            (true, true, false),
            (false, true, true),
            (false, false, false),
        ] {
            field.disabled.set(disabled);
            field.invalid.set(invalid);
            state.read_only.set(readonly);
            let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
            let trigger = snapshot
                .unique_node_by_automation_id("light-semantics-trigger")
                .unwrap();
            assert_eq!(trigger.disabled, disabled);
            assert_eq!(trigger.invalid, Some(invalid));
            assert_eq!(trigger.read_only, Some(readonly));
            assert_eq!(trigger.required, Some(true));
            assert_eq!(trigger.expandable, !disabled && !readonly);
            assert_eq!(trigger.has_popup, Some(SemanticPopup::ListBox));
            assert_eq!(trigger.value, Some(AutomationValue::Text("Banana".into())));
        }
    });
}

#[test]
fn an_empty_serialized_single_value_exposes_an_empty_semantic_value_when_placeholder_is_painted() {
    use gfx_ui_shadcn::{
        gfx_ui::semantics::AutomationValue,
        select::{SelectEvents, SelectState},
    };
    with_case(|case, ctx, _, _| {
        let state = SelectState::single_with(Some(String::new()), |_| "Empty choice".to_owned());
        case.select
            .configure(ctx, &state, SelectEvents::default())
            .unwrap();
        let snapshot = frames::idle(case, ctx, (760., 640.)).unwrap();
        let trigger = snapshot
            .unique_node_by_automation_id("light-semantics-trigger")
            .unwrap();
        assert_eq!(
            trigger.value,
            Some(AutomationValue::Text(String::new())),
            "AX must not announce the unpainted label while Value paints its placeholder"
        );
    });
}
