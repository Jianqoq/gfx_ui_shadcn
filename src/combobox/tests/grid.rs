use super::{Host, *};
use crate::{test_frames::idle, theme::Theme};
use gfx_ui::semantics::{SemanticOrientation, SemanticPopup, SemanticRole};

#[component(hierarchy:root {list})]
struct Content {
    #[child]
    root: Rect,
    #[child]
    list: ComboboxList<String, Options>,
}

#[component(hierarchy:root {row tail})]
struct Options {
    #[child]
    root: Rect,
    #[child]
    row: ComboboxRow<Pair>,
    #[child]
    tail: ComboboxItem,
}

#[component(hierarchy:root {one two})]
struct Pair {
    #[child]
    root: Rect,
    #[child]
    one: ComboboxItem,
    #[child]
    two: ComboboxItem,
}

#[test]
fn grid_roles_and_disclosure_follow_live_state_on_the_same_native_nodes() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        let mut host = Host::build(ctx).unwrap();
        host.root.width(pct(100.0)).height(pct(100.0)).pad(px(24.0));

        let state = ComboboxState::new(None::<String>);
        state.grid.set(true);
        host.owner
            .configure(ctx, &state, Default::default(), None, None)
            .unwrap();
        let context = host.owner.context();
        host.input
            .configure(ctx, &theme, &context, Default::default())
            .unwrap();
        host.input.width(px(280.0));
        let colors = theme.clone();
        host.owner
            .set_content::<Content, _>(
                ctx,
                &theme,
                Default::default(),
                move |content, ctx, context| {
                    let list = &mut content.body_mut().list;
                    list.configure(ctx, &colors, context)?;
                    list.root.inner.root.automation_id("options");
                    let parts = list.body_mut();
                    parts.row.root.automation_id("row");
                    for (item, label) in [
                        (&mut parts.row.body.one, "one"),
                        (&mut parts.row.body.two, "two"),
                        (&mut parts.tail, "tail"),
                    ] {
                        item.configure(
                            ctx,
                            &colors,
                            context,
                            ComboboxItemProps::new(label.to_owned(), label),
                        )?;
                        item.root.automation_id(label);
                    }
                    Ok(())
                },
            )
            .unwrap();
        context.open().unwrap();

        let snapshot = idle(host.as_mut(), ctx, (620.0, 460.0)).unwrap();
        let role = |id| {
            snapshot
                .nodes
                .iter()
                .find(|node| node.automation_id.as_deref() == Some(id))
                .unwrap()
        };
        assert_eq!(role("row").role, SemanticRole::Row);
        assert_eq!(role("one").role, SemanticRole::GridCell);
        assert_eq!(role("two").role, SemanticRole::GridCell);
        assert_eq!(role("tail").role, SemanticRole::ListBoxOption);
        let list = role("options");
        assert_eq!(list.role, SemanticRole::Grid);
        assert_eq!(list.orientation, Some(SemanticOrientation::Horizontal));
        let input = snapshot
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::EditableComboBox)
            .unwrap();
        assert_eq!(input.has_popup, Some(SemanticPopup::Grid));
        assert_eq!(input.controls, [list.id]);

        let topology = ctx.tree.structure_generation();
        state.grid.set(false);
        let plain = idle(host.as_mut(), ctx, (620.0, 460.0)).unwrap();
        let plain_list = plain.node(list.id).unwrap();
        assert_eq!(plain_list.role, SemanticRole::ListBox);
        assert_eq!(plain_list.orientation, None);
        assert_eq!(
            plain.node(input.id).unwrap().has_popup,
            Some(SemanticPopup::ListBox)
        );
        assert_eq!(ctx.tree.structure_generation(), topology);
    });
}
