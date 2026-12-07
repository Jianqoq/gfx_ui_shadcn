use gfx_ui_shadcn::{
    gfx_ui::{
        build::Widget,
        elements::{DynChildrenHandle, Text},
        layout::StyleExt,
        semantics::SemanticRole,
        testing::with_build_context,
        var::StateCell,
    },
    table::{Table, TableCell, TableCellProps, TableHead, TableHeadScope, TableRow, TableRowState},
    theme::Theme,
};
use std::{cell::OnceCell, rc::Rc};

#[path = "support/frames.rs"]
mod frames;
#[path = "../examples/support/table_header_roles.rs"]
mod header_roles;

#[test]
fn automatic_headers_follow_live_authored_cells_instead_of_layout_visibility() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut table = Table::build(ctx).unwrap();
        table.configure(ctx, &theme).unwrap();
        let contents = Rc::<OnceCell<DynChildrenHandle>>::default();
        let authored = contents.clone();
        let visible = StateCell::new(true);
        let data_visibility = visible.clone();
        let scope = StateCell::new(TableHeadScope::Auto);
        let declared = scope.clone();
        table
            .handle()
            .push_with::<TableRow, _>(move |row, ctx| {
                row.configure(ctx, &theme, &TableRowState::default())?;
                let heading_theme = theme.clone();
                let declared = declared.clone();
                row.handle()
                    .push_with::<TableHead, _>(move |head, ctx| {
                        head.configure(ctx, &heading_theme, TableCellProps::default())?;
                        head.set_scope(ctx, &declared)?;
                        head.automation_id("row-heading");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                let cell_theme = theme.clone();
                let visible = data_visibility.clone();
                let contents = authored.clone();
                row.handle()
                    .push_with::<TableCell, _>(move |cell, ctx| {
                        cell.configure(ctx, &cell_theme, TableCellProps::default())?;
                        cell.automation_id("data-cell").visible(&visible);
                        assert!(contents.set(cell.handle()).is_ok());
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .unwrap();

        let frame = frames::idle(table.as_mut(), ctx, (320.0, 180.0)).unwrap();
        let head = frame.unique_node_by_automation_id("row-heading").unwrap();
        assert_eq!(head.role, SemanticRole::ColumnHeader);
        let id = head.id;
        let contents = contents.get().unwrap();
        // Chromium counts the authored Text child even when it contains only whitespace.
        let (text, _) = contents
            .push_with::<Text, _>(|text, _| {
                text.text(" ".to_owned());
                Ok(())
            })
            .unwrap();
        for shown in [true, false, true] {
            visible.set(shown);
            let frame = frames::idle(table.as_mut(), ctx, (320.0, 180.0)).unwrap();
            let head = frame.unique_node_by_automation_id("row-heading").unwrap();
            assert_eq!(head.id, id);
            assert_eq!(head.role, SemanticRole::RowHeader);
            assert_eq!(
                frame.unique_node_by_automation_id("data-cell").is_some(),
                shown
            );
        }
        scope.set(TableHeadScope::ColumnGroup);
        let frame = frames::idle(table.as_mut(), ctx, (320.0, 180.0)).unwrap();
        let head = frame.unique_node_by_automation_id("row-heading").unwrap();
        assert_eq!(head.id, id);
        assert_eq!(head.role, SemanticRole::ColumnHeader);
        scope.set(TableHeadScope::Auto);
        let frame = frames::idle(table.as_mut(), ctx, (320.0, 180.0)).unwrap();
        assert_eq!(
            frame
                .unique_node_by_automation_id("row-heading")
                .unwrap()
                .role,
            SemanticRole::RowHeader
        );
        contents.remove(text).unwrap();
        let frame = frames::idle(table.as_mut(), ctx, (320.0, 180.0)).unwrap();
        let head = frame.unique_node_by_automation_id("row-heading").unwrap();
        assert_eq!(head.id, id);
        assert_eq!(head.role, SemanticRole::ColumnHeader);
    });
}

#[test]
fn table_header_roles_and_authored_text_follow_the_official_cases() {
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/table-header-role-cases.json")).unwrap();
    with_build_context(|ctx| {
        let theme = Theme::default();
        for case in cases.as_array().unwrap() {
            let name = case["id"].as_str().unwrap();
            let mut table = Table::build(ctx).unwrap();
            table.configure(ctx, &theme).unwrap();
            let cells = case["cells"].as_array().unwrap();
            header_roles::add_body(&table.handle(), &theme, cells, "cell").unwrap();
            let frame = frames::idle(table.as_mut(), ctx, (460.0, 180.0)).unwrap();
            for (index, cell) in case["cells"].as_array().unwrap().iter().enumerate() {
                let id = format!("cell-{index}");
                let node = frame.unique_node_by_automation_id(&id);
                if cell["hidden"].as_bool() == Some(true) {
                    assert!(node.is_none(), "{name} cell {index}");
                    continue;
                }
                let node = node.unwrap();
                let expected = match cell["role"].as_str() {
                    Some("rowheader") => SemanticRole::RowHeader,
                    Some("columnheader") => SemanticRole::ColumnHeader,
                    None => SemanticRole::Cell,
                    Some(role) => panic!("Unknown role {role}"),
                };
                assert_eq!(node.role, expected, "{name} cell {index}");
                if let Some(text) = cell["text"].as_str().filter(|text| !text.trim().is_empty()) {
                    assert!(
                        node.children.iter().any(|id| {
                            let child = frame.node(*id).unwrap();
                            child.role == SemanticRole::Label && child.name.as_deref() == Some(text)
                        }),
                        "{name} cell {index} omitted its authored text"
                    );
                }
            }
        }
    });
}

#[test]
fn header_scope_rebinding_validates_window_and_retires_previous_source() {
    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut head = TableHead::build(ctx).unwrap();
        let previous = StateCell::new(TableHeadScope::Column);
        let current = StateCell::new(TableHeadScope::RowGroup);
        head.set_scope(ctx, &previous).unwrap();
        head.configure(ctx, &theme, TableCellProps::default())
            .unwrap();
        head.automation_id("header");
        let first = frames::idle(head.as_mut(), ctx, (160.0, 60.0)).unwrap();
        let original = first.unique_node_by_automation_id("header").unwrap();
        assert_eq!(original.role, SemanticRole::ColumnHeader);

        head.set_scope(ctx, &current).unwrap();
        head.configure(ctx, &theme, TableCellProps::default())
            .unwrap();
        with_build_context(|other| {
            assert!(head.set_scope(other, TableHeadScope::Column).is_err());
        });
        previous.set(TableHeadScope::ColumnGroup);
        let frame = frames::idle(head.as_mut(), ctx, (160.0, 60.0)).unwrap();
        let header = frame.unique_node_by_automation_id("header").unwrap();
        assert_eq!(header.id, original.id);
        assert_eq!(header.role, SemanticRole::RowHeader);
        current.set(TableHeadScope::ColumnGroup);
        let frame = frames::idle(head.as_mut(), ctx, (160.0, 60.0)).unwrap();
        let header = frame.unique_node_by_automation_id("header").unwrap();
        assert_eq!(header.id, original.id);
        assert_eq!(header.role, SemanticRole::ColumnHeader);
    });
}
