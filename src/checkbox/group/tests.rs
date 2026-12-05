//! Select-all and mixed restoration use the pinned Base group's remembered child selection.
use super::selection::{ChildEdit, Cycle};
use super::*;

fn values(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

#[test]
fn checkbox_group_parent_cycles_through_all_valid_none_and_remembered_partial() {
    let all = values(&["alpha", "beta", "gamma", "delta"]);
    let remembered = values(&["beta", "gamma"]);
    let disabled = |key: &str| matches!(key, "gamma" | "delta");
    let (checked, cycle) = Cycle::Mixed.parent(&all, &remembered, &remembered, disabled);
    assert_eq!(checked, values(&["alpha", "beta", "gamma"]));
    let (unchecked, cycle) = cycle.parent(&all, &checked, &remembered, disabled);
    assert_eq!(unchecked, values(&["gamma"]));
    let (restored, cycle) = cycle.parent(&all, &unchecked, &remembered, disabled);
    assert_eq!(restored, remembered);
    assert_eq!(cycle, Cycle::Mixed);

    let (checked, cycle) = Cycle::Mixed.parent(&all, &[], &[], disabled);
    assert_eq!(checked, values(&["alpha", "beta"]));
    let (unchecked, cycle) = cycle.parent(&all, &checked, &[], disabled);
    assert!(unchecked.is_empty());
    assert_eq!(cycle, Cycle::Mixed);
}

#[test]
fn checkbox_group_child_edits_keep_source_order_and_parent_mode_removes_one_match() {
    let current = values(&["beta", "alpha", "beta"]);
    assert_eq!(
        ChildEdit::WithParent.apply(&current, "beta", false),
        values(&["alpha", "beta"])
    );
    assert_eq!(
        ChildEdit::Plain.apply(&current, "beta", false),
        values(&["alpha"])
    );
    assert_eq!(
        ChildEdit::WithParent.apply(&current, "gamma", false),
        values(&["beta", "alpha"])
    );
    assert_eq!(ChildEdit::Plain.apply(&current, "gamma", false), current);
    assert_eq!(
        ChildEdit::WithParent.apply(&current, "beta", true),
        values(&["beta", "alpha", "beta", "beta"])
    );
}

#[test]
fn checkbox_group_links_follow_order_and_retire_live_member_bindings() {
    use gfx_ui::{elements::Rect, testing::with_build_context};
    #[component(hierarchy:group {first second})]
    struct Pair {
        #[child]
        group: CheckboxGroup,
        #[child]
        first: Rect,
        #[child]
        second: Rect,
    }
    with_build_context(|ctx| {
        let mut pair = Pair::build(ctx).unwrap();
        let state = CheckboxGroupState::default();
        state.all_values.set(Some(values(&["b", "missing", "a"])));
        pair.group
            .configure(ctx, &state, "Options", Default::default())
            .unwrap();
        let model = pair.group.context().model().unwrap();
        let first = crate::bindings::Bindings::default();
        let second = crate::bindings::Bindings::default();
        let key = State::new("a".to_owned());
        model.register(&first, pair.first.id(), &key, &StateCell::default(), false);
        model.register(
            &second,
            pair.second.id(),
            &State::new("b".to_owned()),
            &StateCell::default(),
            false,
        );
        model.prepare(ctx);
        assert_eq!(
            *model.controls().get_ref(),
            [pair.second.id(), pair.first.id()]
        );

        key.set("missing".to_owned());
        model.prepare(ctx);
        assert_eq!(
            *model.controls().get_ref(),
            [pair.second.id(), pair.first.id()]
        );
        state.all_values.set(Some(values(&["missing", "b"])));
        model.prepare(ctx);
        assert_eq!(
            *model.controls().get_ref(),
            [pair.first.id(), pair.second.id()]
        );
        first.clear();
        model.prepare(ctx);
        assert_eq!(*model.controls().get_ref(), [pair.second.id()]);
        ctx.remove(pair.second.id()).unwrap();
        model.prepare(ctx);
        assert!(model.controls().get_ref().is_empty());
    });
}

#[test]
fn checkbox_group_rebind_retires_previous_sources_and_context_unmounts() {
    use gfx_ui::testing::with_build_context;
    with_build_context(|ctx| {
        let mut group = CheckboxGroup::build(ctx).unwrap();
        let first = CheckboxGroupState::new(values(&["a"]));
        let second = CheckboxGroupState::new(values(&["b"]));
        group
            .configure(ctx, &first, "", Default::default())
            .unwrap();
        let context = group.context();
        group
            .configure(ctx, &second, "", Default::default())
            .unwrap();
        let model = context.model().unwrap();
        first.values.set(values(&["c"]));
        first.disabled.set(true);
        assert_eq!(context.values().unwrap(), values(&["b"]));
        assert!(model.snapshot().get_ref().selected.contains("b"));
        assert!(!model.disabled().get_val());
        second.values.set(values(&["d", "e"]));
        assert_eq!(context.values().unwrap(), values(&["d", "e"]));
        assert!(model.snapshot().get_ref().selected.contains("e"));
        ctx.remove(group.id()).unwrap();
        assert!(context.values().is_err());
    });
}
