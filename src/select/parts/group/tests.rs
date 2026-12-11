use super::*;
use crate::data::Reading;
use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};

#[test]
fn group_part_overrides_follow_the_authored_nodes_and_restore_their_slots() {
    with_build_context(|ctx| {
        let mut group = SelectGroup::build(ctx).unwrap();
        let theme = Theme::default();
        let group_attributes = State::new(Attributes::default().with("slot", "authored-group"));
        let label_attributes = State::new(Attributes::default().with("slot", "authored-label"));
        group
            .configure_rendered(
                ctx,
                SelectGroupPartProps {
                    attributes: Some(&group_attributes),
                    ..Default::default()
                },
                |root| {
                    root.width(px(200.)).automation_id("group");
                },
            )
            .unwrap();
        let observed = label_attributes.clone();
        group
            .root
            .handle()
            .push_with::<SelectLabel, _>(move |label, ctx| {
                label.configure_rendered(
                    ctx,
                    &theme,
                    None,
                    SelectGroupPartProps {
                        source_element: SourceElement::Link,
                        attributes: Some(&observed),
                    },
                    |root| {
                        root.automation_id("label")
                            .text("Markets".to_owned())
                            .accessible_name("Markets");
                    },
                )
            })
            .unwrap();

        let group_id = group.id();
        let reading = Reading::new(ctx, Rc::downgrade(&group.get_base().get_redraw_signal()));
        let snapshot = settled_semantic_snapshot(group.as_mut(), ctx, (200., 120.)).unwrap();
        let native_group = snapshot.unique_node_by_automation_id("group").unwrap();
        let native_label = snapshot.unique_node_by_automation_id("label").unwrap();
        let label_id = reading.matching_values(ctx, "slot", &["authored-label"])[0].0;
        assert_eq!(
            reading.source_parent(ctx, label_id).unwrap(),
            Some(group_id)
        );
        assert_eq!(native_group.labelled_by, vec![native_label.id]);
        assert!(matches!(
            reading.element(ctx, label_id),
            Some(SourceElement::Link)
        ));
        assert!(reading.matches(ctx, group_id, "slot", "authored-group"));
        assert!(reading.matches(ctx, label_id, "slot", "authored-label"));

        group_attributes.set(Attributes::default());
        label_attributes.set(Attributes::default());
        assert!(reading.matches(ctx, group_id, "slot", "select-group"));
        assert!(reading.matches(ctx, label_id, "slot", "select-label"));
        let snapshot = settled_semantic_snapshot(group.as_mut(), ctx, (200., 120.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("group")
                .unwrap()
                .labelled_by,
            vec![native_label.id]
        );
    });
}
