use super::*;
use crate::data::{DataAttributes, Reading};
use gfx_ui::{
    elements::Text,
    prelude::*,
    semantics::{AutomationNode, SemanticRole},
    testing::{semantic_snapshot, settled_semantic_snapshot, with_build_context},
    var::State,
};

use std::rc::Rc;

#[test]
fn default_source_metadata_is_on_the_actual_native_root() {
    with_build_context(|ctx| {
        let mut separator = Separator::build(ctx).unwrap();
        separator.root.automation_id("rule");
        let id = separator.id();
        let data = Reading::new(
            ctx,
            Rc::downgrade(&separator.get_base().get_redraw_signal()),
        );
        let snapshot = settled_semantic_snapshot(&mut *separator, ctx, (120.0, 32.0)).unwrap();
        let node = snapshot.unique_node_by_automation_id("rule").unwrap();
        assert_eq!(separator.root.id(), id);
        assert_eq!(node.role, SemanticRole::Separator);
        assert_eq!(node.orientation, Some(SemanticOrientation::Horizontal));
        assert_eq!(data.value(ctx, id, "slot").as_deref(), Some("separator"));
        assert_eq!(
            data.value(ctx, id, "orientation").as_deref(),
            Some("horizontal")
        );
        assert!(!node.focusable && !node.invokable);
        separator.configure(&Theme::default(), Default::default());
    });
}

#[test]
fn dropping_a_separator_does_not_invalidate_another_native_root() {
    with_build_context(|ctx| {
        let mut retired = Separator::build(ctx).unwrap();
        semantic_snapshot(retired.as_mut(), ctx, (120.0, 41.0)).unwrap();
        let id = retired.id();
        drop(retired);
        assert!(
            ctx.tree.has_node(id),
            "native removal and wrapper retirement are independent"
        );
        let mut live = Separator::build(ctx).unwrap();
        semantic_snapshot(live.as_mut(), ctx, (120.0, 41.0)).unwrap();
    });
}

#[component(hierarchy:root,prepare:prepare)]
struct LatePublication {
    #[child]
    root: Rect,
    #[default(None)]
    pending: Option<(State<Attributes>, Attributes)>,
}
impl LatePublication {
    fn prepare(&mut self, _: &BuildContext) -> anyhow::Result<()> {
        if let Some((source, next)) = self.pending.take() {
            source.set(next);
        }
        Ok(())
    }
}

#[component(hierarchy:root {rule late})]
struct Row {
    #[child]
    root: Rect,
    #[child]
    rule: DataAttributes<Separator>,
    #[child]
    late: LatePublication,
}
impl Row {
    fn setup(&mut self) {
        self.root
            .width(px(120.0))
            .height(px(41.0))
            .flex_direction(flex_row())
            .align_items(align_center());
        self.rule.automation_id("rule");
        self.late
            .width(px(0.0))
            .height(px(0.0))
            .position(absolute());
    }
}

fn measure(row: &mut Row, ctx: &mut BuildContext) -> AutomationNode {
    settled_semantic_snapshot(row, ctx, (120.0, 41.0))
        .unwrap()
        .unique_node_by_automation_id("rule")
        .unwrap()
        .clone()
}

#[test]
fn live_marker_override_removal_and_restoration_settle_in_the_same_frame() {
    with_build_context(|ctx| {
        let mut row = Row::build(ctx).unwrap();
        row.setup();
        let source = StateCell::new(Orientation::Horizontal);
        let attributes = State::new(Attributes::default());
        row.rule.configure(ctx, &attributes).unwrap();
        row.rule.root.configure_with_props(
            &Theme::default(),
            SeparatorProps {
                orientation_source: Some(&source),
                ..Default::default()
            },
        );
        let initial = measure(&mut row, ctx);
        assert_eq!((initial.bounds.width, initial.bounds.height), (120.0, 1.0));
        assert_eq!(initial.orientation, Some(SemanticOrientation::Horizontal));

        source.set(Orientation::Vertical);
        let vertical = measure(&mut row, ctx);
        assert_eq!((vertical.bounds.width, vertical.bounds.height), (1.0, 41.0));
        assert_eq!(vertical.orientation, Some(SemanticOrientation::Vertical));

        let data = Reading::new(ctx, Rc::downgrade(&row.get_base().get_redraw_signal()));
        for (override_value, expected, marker) in [
            (
                Attributes::default().with("orientation", "horizontal"),
                (120.0, 1.0),
                Some("horizontal"),
            ),
            (
                Attributes::default().without("orientation"),
                (0.0, 0.0),
                None,
            ),
            (
                Attributes::default().with("orientation", "diagonal"),
                (0.0, 0.0),
                Some("diagonal"),
            ),
            (Attributes::default(), (1.0, 41.0), Some("vertical")),
        ] {
            // The alias publishes after the rule has prepared, before Taffy or paint.
            row.late.pending = Some((attributes.clone(), override_value));
            let settled = measure(&mut row, ctx);
            assert_eq!(settled.id, initial.id);
            assert_eq!((settled.bounds.width, settled.bounds.height), expected);
            assert_eq!(settled.orientation, Some(SemanticOrientation::Vertical));
            assert_eq!(
                data.value(ctx, row.rule.id(), "orientation").as_deref(),
                marker
            );
        }
    });
}

#[test]
fn source_replacement_and_retirement_preserve_authored_style_and_accessible_orientation() {
    with_build_context(|ctx| {
        let mut row = Row::build(ctx).unwrap();
        row.setup();
        let old = StateCell::new(Orientation::Horizontal);
        let next = StateCell::new(Orientation::Vertical);
        let theme = Theme::default();
        row.rule.root.configure_with_props(
            &theme,
            SeparatorProps {
                orientation_source: Some(&old),
                ..Default::default()
            },
        );
        row.rule.root.root.width(px(96.0)).height(px(3.0));
        let before = measure(&mut row, ctx);
        row.rule.root.configure_with_props(
            &theme,
            SeparatorProps {
                orientation_source: Some(&next),
                accessible_orientation: Some(Orientation::Horizontal),
                ..Default::default()
            },
        );
        old.set(Orientation::Vertical);
        old.set(Orientation::Horizontal);
        let data = Reading::new(ctx, Rc::downgrade(&row.get_base().get_redraw_signal()));
        let id = row.rule.id();
        let current = measure(&mut row, ctx);
        assert_eq!(current.id, before.id);
        assert_eq!(
            data.value(ctx, id, "orientation").as_deref(),
            Some("vertical")
        );
        assert_eq!((current.bounds.width, current.bounds.height), (96.0, 3.0));
        assert_eq!(current.orientation, Some(SemanticOrientation::Horizontal));
        next.set(Orientation::Horizontal);
        let moved = measure(&mut row, ctx);
        assert_eq!(moved.bounds, before.bounds);
        assert_eq!(
            data.value(ctx, id, "orientation").as_deref(),
            Some("horizontal")
        );
        ctx.remove(id).unwrap();
        let revision = data.revision();
        next.set(Orientation::Vertical);
        assert_eq!(data.revision(), revision);
        assert!(!data.contains(ctx, id, "orientation"));
    });
}

#[test]
fn authored_render_root_preserves_content_and_authored_semantics_without_a_wrapper() {
    with_build_context(|ctx| {
        let mut rule = DataAttributes::<SeparatorRender<DynChildren>>::build(ctx).unwrap();
        let id = rule.id();
        let attrs = State::new(Attributes::default().with("slot", "custom-divider"));
        rule.configure(ctx, &attrs).unwrap();
        let orientation = StateCell::new(Orientation::Horizontal);
        rule.root.configure_with_props(
            &Theme::default(),
            SeparatorProps {
                orientation_source: Some(&orientation),
                ..Default::default()
            },
        );
        rule.root.root.width(px(120.0)).height(px(24.0));
        rule.semantic_role(SemanticRole::Group)
            .accessible_name("Custom divider")
            .automation_id("authored");
        rule.root
            .root
            .handle()
            .push_with::<Text, _>(|label, _| {
                label
                    .text("Retained content".to_owned())
                    .automation_id("content");
                Ok(())
            })
            .unwrap();
        let first = settled_semantic_snapshot(&mut *rule, ctx, (160.0, 40.0)).unwrap();
        let node = first.unique_node_by_automation_id("authored").unwrap();
        let label = first.unique_node_by_automation_id("content").unwrap();
        assert_eq!(rule.root.root.id(), id);
        assert_eq!(label.parent, Some(node.id));
        assert_eq!(node.role, SemanticRole::Group);
        assert_eq!(node.name.as_deref(), Some("Custom divider"));
        let data = Reading::new(ctx, Rc::downgrade(&rule.get_base().get_redraw_signal()));
        assert_eq!(
            data.value(ctx, id, "slot").as_deref(),
            Some("custom-divider")
        );

        orientation.set(Orientation::Vertical);
        let second = settled_semantic_snapshot(&mut *rule, ctx, (160.0, 40.0)).unwrap();
        let updated = second.unique_node_by_automation_id("authored").unwrap();
        assert_eq!(updated.id, node.id);
        assert_eq!(updated.role, node.role);
        assert_eq!(updated.bounds, node.bounds);
        assert_eq!(
            second.unique_node_by_automation_id("content").unwrap().id,
            label.id
        );
        rule.exclude_from_semantics();
        let hidden = settled_semantic_snapshot(&mut *rule, ctx, (160.0, 40.0)).unwrap();
        assert!(hidden.unique_node_by_automation_id("authored").is_none());
        assert_eq!(ctx.tree.node(id).unwrap().size(), (120.0, 24.0));
    });
}
