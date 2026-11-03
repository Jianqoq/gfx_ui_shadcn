use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::Text,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{semantic_snapshot, with_build_context},
        var::StateCell,
    },
    item::{Item, ItemDescription, ItemEvents, ItemProps, ItemSize},
    theme::Theme,
};
const COPY: &str = "This long description tests the actual two line clamp and the ellipsis at the end of the second line. The remaining text must not increase the height of the item or escape its content area.";
#[component(hierarchy:root {description {text}})]
struct Row {
    #[child]
    root: Item,
    #[child]
    description: ItemDescription,
    #[child]
    text: Text,
}
#[test]
fn description_shapes_a_real_second_line_ellipsis_and_keeps_original_copy() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut row = Row::build(ctx).unwrap();
        let size = StateCell::new(ItemSize::Default);
        row.root
            .configure(
                ctx,
                &theme,
                ItemProps {
                    size_source: Some(&size),
                    ..Default::default()
                },
                ItemEvents::default(),
            )
            .unwrap();
        row.root.width(px(260.));
        row.description.configure(ctx, &theme).unwrap();
        row.description.width(px(180.));
        row.text.text(COPY.to_owned());
        for (mode, height) in [
            (ItemSize::Default, 42.),
            (ItemSize::Xs, 36.),
            (ItemSize::Default, 42.),
        ] {
            size.set(mode);
            semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
            let buffer = row.text.get_buffer();
            assert_eq!(buffer.lines[0].text(), COPY);
            assert!(
                buffer
                    .layout_runs()
                    .any(|r| r.glyphs.iter().any(|g| g.start == g.end)),
                "clipping without a shaped ellipsis is not the source line clamp"
            );
            assert_eq!(buffer.layout_runs().count(), 2);
            drop(buffer);
            assert_eq!(row.text.get_size().1, height);
            assert_eq!(row.description.get_base().get_size().1, height);
            let selection = row.text.selection_handle();
            selection.select_all();
            assert_eq!(selection.selected_text().as_deref(), Some(COPY));
        }
        row.text.text("Short description".to_owned());
        semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        assert!(
            !row.text
                .get_buffer()
                .layout_runs()
                .any(|r| r.glyphs.iter().any(|g| g.start == g.end))
        );
        assert_eq!(row.text.get_size().1, 21.);
    });
}

#[test]
fn description_preserves_the_source_paragraph_role() {
    use gfx_ui_shadcn::gfx_ui::semantics::SemanticRole;
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut row = Row::build(ctx).unwrap();
        row.root
            .configure(ctx, &theme, ItemProps::default(), ItemEvents::default())
            .unwrap();
        row.root.width(px(260.));
        row.description.configure(ctx, &theme).unwrap();
        row.description.automation_id("description");
        row.text.text("Paragraph content".to_owned());
        let snapshot = semantic_snapshot(row.as_mut(), ctx, (480., 300.)).unwrap();
        assert_eq!(
            snapshot
                .unique_node_by_automation_id("description")
                .unwrap()
                .role,
            SemanticRole::Paragraph
        );
    });
}
