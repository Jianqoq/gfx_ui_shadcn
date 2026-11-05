use super::*;
use gfx_ui::{
    elements::{Rect, Text},
    macros::component,
    prelude::*,
    testing::with_build_context,
};
#[derive(Clone, Debug, PartialEq)]
struct Item {
    id: u8,
    label: String,
}
fn item(id: u8, label: &str) -> Item {
    Item {
        id,
        label: label.into(),
    }
}
#[component(hierarchy:root {label})]
struct RowWidget {
    #[child]
    root: Rect,
    #[child]
    label: Text,
}
fn mount(
    ctx: &mut BuildContext,
    root: &mut DynChildren,
    source: &State<Vec<Item>>,
) -> RetainedCollection<Item> {
    RetainedCollection::mount::<RowWidget>(
        ctx,
        root,
        source.clone(),
        Rc::new(|a, b| a.id == b.id),
        |row, ctx, item| {
            row.root
                .width(pct(100.))
                .height(px(20.))
                .automation_id(format!("row-{}", item.value.get_ref().id));
            let scope = crate::bindings::Bindings::default();
            scope.attach(ctx, row.id())?;
            let value = item.value.clone();
            let label = scope.value([value.dependency()], move || value.get_ref().label.clone());
            row.label.text(&label);
            row.root.semantic_value(&label);
            Ok(())
        },
    )
    .unwrap()
}
fn root(ctx: &mut BuildContext) -> Box<DynChildren> {
    let mut root = DynChildren::build(ctx).unwrap();
    root.width(px(500.))
        .height(px(400.))
        .flex_direction(flex_column());
    root
}
#[test]
fn native_rows_reorder_without_remounting_and_foreign_suffix_stays_last() {
    with_build_context(|ctx| {
        let mut root = root(ctx);
        let (_, tail) = root
            .handle()
            .push_with::<Rect, _>(|tail, _| {
                tail.automation_id("tail");
                Ok(())
            })
            .unwrap();
        let source = State::new(vec![item(1, "one"), item(2, "two"), item(3, "three")]);
        let collection = mount(ctx, &mut root, &source);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert!(matches!(
            tail.outcome(),
            DynMutationOutcome::Committed { .. }
        ));
        let original: Vec<_> = root.child_ids().collect();
        source.set(vec![item(3, "THREE"), item(1, "ONE"), item(4, "four")]);
        let snapshot = crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        let ids: Vec<_> = root.child_ids().collect();
        assert_eq!(ids.len(), 4);
        assert_eq!(ids[0], original[2]);
        assert_eq!(ids[1], original[0]);
        assert_eq!(ids[3], original[3]);
        assert!(!ids.contains(&original[1]));
        assert_eq!(collection.0.rows.borrow()[0].item.index.get_val(), 0);
        assert_eq!(collection.0.rows.borrow()[1].item.index.get_val(), 1);
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("row-3")
                .unwrap()
                .value,
            Some(gfx_ui::semantics::AutomationValue::Text("THREE".into()))
        );
    });
}
#[test]
fn dropping_while_a_candidate_is_queued_cleans_its_rows_and_keeps_the_host_suffix() {
    with_build_context(|ctx| {
        let mut root = root(ctx);
        root.handle()
            .push_with::<Rect, _>(|tail, _| {
                tail.automation_id("tail");
                Ok(())
            })
            .unwrap();
        let source = State::new(vec![item(1, "one")]);
        let collection = mount(ctx, &mut root, &source);
        drop(collection);
        let snapshot = crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.len(), 1);
        assert!(snapshot.unique_node_by_automation_id("tail").is_some());
        source.set(vec![item(2, "two")]);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.len(), 1, "a retired collection must not recreate rows");
    });
}
#[test]
fn equality_can_publish_a_newer_source_without_borrows_or_stale_rows() {
    with_build_context(|ctx| {
        let mut root = root(ctx);
        let source = State::new(vec![item(1, "one")]);
        let source_next = source.clone();
        let once = Rc::new(Cell::new(false));
        let flag = once.clone();
        let collection = RetainedCollection::mount::<Rect>(
            ctx,
            &mut root,
            source.clone(),
            Rc::new(move |a, b| {
                if b.id == 2 && !flag.replace(true) {
                    source_next.set(vec![item(3, "latest")]);
                }
                a.id == b.id
            }),
            |_, _, _| Ok(()),
        )
        .unwrap();
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        source.set(vec![item(2, "outdated")]);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.len(), 1);
        assert_eq!(collection.0.rows.borrow()[0].item.value.get_ref().id, 3);
    });
}
#[test]
fn newer_publication_during_commit_cannot_be_overwritten_by_remaining_old_row_updates() {
    with_build_context(|ctx| {
        let mut root = root(ctx);
        let source = State::new(vec![item(1, "old")]);
        let collection = mount(ctx, &mut root, &source);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        let first = collection.0.rows.borrow()[0].item.value.clone();
        let newest = source.clone();
        let _watch = first.watch(move || {
            if first_label_is_trigger(&newest) {
                newest.set(vec![item(1, "latest-one"), item(2, "latest-two")]);
            }
        });
        source.set(vec![item(1, "trigger"), item(2, "outdated-two")]);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        let rows = collection.0.rows.borrow();
        assert_eq!(rows[0].item.value.get_ref().label, "latest-one");
        assert_eq!(rows[1].item.value.get_ref().label, "latest-two");
    });
}
fn first_label_is_trigger(source: &State<Vec<Item>>) -> bool {
    source
        .get_ref()
        .first()
        .is_some_and(|v| v.label == "trigger")
}

#[test]
fn rejected_candidates_keep_the_previous_rows_and_values_and_do_not_retry_forever() {
    with_build_context(|ctx| {
        let mut root = root(ctx);
        let source = State::new(vec![item(1, "old")]);
        let attempts = Rc::new(Cell::new(0));
        let calls = attempts.clone();
        let collection = RetainedCollection::mount::<Rect>(
            ctx,
            &mut root,
            source.clone(),
            Rc::new(|a, b| a.id == b.id),
            move |_, _, data| {
                if data.value.get_ref().id == 2 {
                    calls.set(calls.get() + 1);
                    return Err(anyhow::anyhow!("rejected collection row").into());
                }
                Ok(())
            },
        )
        .unwrap();
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        let original: Vec<_> = root.child_ids().collect();
        source.set(vec![item(1, "uncommitted"), item(2, "bad")]);
        let error = crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap_err();
        assert!(error.to_string().contains("rejected collection row"));
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.child_ids().collect::<Vec<_>>(), original);
        assert_eq!(
            collection.0.rows.borrow()[0].item.value.get_ref().label,
            "old"
        );
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(attempts.get(), 1);
        source.set(vec![item(1, "latest")]);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.child_ids().collect::<Vec<_>>(), original);
        assert_eq!(
            collection.0.rows.borrow()[0].item.value.get_ref().label,
            "latest"
        );
    });
}
#[test]
fn repeated_values_preserve_each_occurrence_and_emptying_removes_all_owned_rows() {
    with_build_context(|ctx| {
        let mut root = root(ctx);
        let source = State::new(vec![item(1, "first"), item(1, "second")]);
        let collection = mount(ctx, &mut root, &source);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.len(), 2);
        let ids: Vec<_> = root.child_ids().collect();
        source.set(vec![item(1, "changed")]);
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.child_ids().collect::<Vec<_>>(), [ids[0]]);
        assert_eq!(
            collection.0.rows.borrow()[0].item.value.get_ref().label,
            "changed"
        );
        source.set(Vec::new());
        crate::test_frames::idle(root.as_mut(), ctx, (500., 400.)).unwrap();
        assert_eq!(root.len(), 0);
    });
}
