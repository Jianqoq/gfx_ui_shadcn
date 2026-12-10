use super::{
    document::{Document, NativeText},
    *,
};

#[test]
fn copy_button_keeps_an_independent_non_focusable_status() {
    use crate::{button::ButtonEvents, test_frames::idle, theme::Theme};
    use gfx_ui::{build::Widget, semantics::SemanticRole, testing::with_build_context, var::State};

    with_build_context(|ctx| {
        let mut copy = CodeBlockCopyButton::build(ctx).unwrap();
        let value = State::new("cargo test".to_owned());
        let theme = Theme::default();
        copy.configure(
            ctx,
            &theme,
            CodeBlockCopyButtonProps::new(&value),
            ButtonEvents::default(),
        )
        .unwrap();
        copy.button.root.automation_id("copy-action");
        let before = idle(copy.as_mut(), ctx, (320., 200.)).unwrap();
        let button = before.unique_node_by_automation_id("copy-action").unwrap();
        let announcement = before
            .nodes
            .iter()
            .find(|node| node.role == SemanticRole::Status)
            .expect("a live region exists before copying");
        assert_eq!(announcement.parent, button.parent);
        assert!(announcement.visible);
        assert!(!announcement.focusable && !announcement.invokable && !announcement.clickable);
        assert!(announcement.name.as_deref().unwrap_or_default().is_empty());
        assert_eq!(button.name.as_deref(), Some("Copy"));
        assert_eq!(
            ctx.tree.size(copy.id()).unwrap(),
            ctx.tree.size(copy.button.id()).unwrap()
        );

        let mut props = CodeBlockCopyButtonProps::new(&value);
        props.accessible_name = Some("Copy this command");
        copy.configure(ctx, &theme, props, ButtonEvents::default())
            .unwrap();
        let after = idle(copy.as_mut(), ctx, (320., 200.)).unwrap();
        assert_eq!(
            after
                .unique_node_by_automation_id("copy-action")
                .unwrap()
                .id,
            button.id
        );
        assert!(after.nodes.iter().any(|node| node.id == announcement.id));
    });
}

#[test]
fn readable_code_and_title_keep_their_text_after_live_updates() {
    use crate::{test_frames::idle, theme::Theme};
    use gfx_ui::{build::Widget, semantics::SemanticRole, testing::with_build_context};

    with_build_context(|ctx| {
        let theme = Theme::default();
        let mut title = CodeBlockTitle::build(ctx).unwrap();
        let title_text = gfx_ui::var::State::new("build.rs".to_owned());
        title.configure(ctx, &theme, &title_text, None).unwrap();
        title.root.automation_id("title");

        let mut code = CodeBlockContent::build(ctx).unwrap();
        let mut first = CodeBlockSpan::new("let");
        first.italic = true;
        let state = CodeBlockContentState::new(
            vec![
                CodeBlockLine {
                    spans: vec![first, CodeBlockSpan::new(" value = 2;")],
                    variant: CodeBlockLineVariant::Added,
                },
                CodeBlockLine::new(""),
                CodeBlockLine::new("    done();"),
            ],
            CodeBlockContentOptions {
                line_numbers: true,
                start_line: 98,
                ..Default::default()
            },
        );
        code.configure(ctx, &theme, &state, "Code output").unwrap();
        code.inner.content_mut().inner.text.automation_id("source");

        for (label, replacement, source) in [
            ("build.rs", None, "let value = 2;\n\n    done();"),
            ("main.rs", Some("fn main() {}\n"), "fn main() {}"),
            ("empty.rs", Some(""), ""),
        ] {
            title_text.set(label.to_owned());
            if let Some(replacement) = replacement {
                state.source.set(replacement.into());
            }
            let title_snapshot = idle(title.as_mut(), ctx, (200., 60.)).unwrap();
            let title_node = title_snapshot
                .unique_node_by_automation_id("title")
                .unwrap();
            assert_eq!(title_node.role, SemanticRole::Label);
            assert_eq!(title_node.name.as_deref(), Some(label));

            let code_snapshot = idle(code.as_mut(), ctx, (220., 120.)).unwrap();
            let source_node = code_snapshot
                .unique_node_by_automation_id("source")
                .unwrap();
            assert_eq!(source_node.role, SemanticRole::Label);
            assert_eq!(source_node.name.as_deref(), Some(source));
            assert!(
                code_snapshot.nodes.iter().all(|node| {
                    !matches!(node.name.as_deref(), Some("98" | "99" | "100" | "+"))
                })
            );
        }
    });
}

#[test]
fn numbered_text_retains_interior_blank_lines_and_strips_one_terminal_newline() {
    let source = CodeBlockSource::from("first\n\nlast\n\n");
    let document = Document::compile(
        &source,
        CodeBlockContentOptions {
            line_numbers: true,
            start_line: -1,
            ..Default::default()
        },
    )
    .unwrap();
    let NativeText::Plain(text) = document.text else {
        panic!("expected one plain buffer")
    };
    assert_eq!(text, "first\n\nlast\n");
    assert_eq!(
        document
            .rows
            .iter()
            .filter_map(|row| row.number)
            .collect::<Vec<_>>(),
        [-1, 0, 1, 2]
    );
}

#[test]
fn wrapping_and_start_line_updates_keep_the_same_selectable_document() {
    use crate::{test_frames::idle, theme::Theme};
    use gfx_ui::{build::Widget, layout::StyleExt, prelude::*, testing::with_build_context};

    with_build_context(|ctx| {
        let mut content = CodeBlockContent::build(ctx).unwrap();
        let first = "    a_very_long_unbroken_name_that_needs_more_than_one_line";
        let source = vec![
            CodeBlockLine::new(first).with_variant(CodeBlockLineVariant::Removed),
            CodeBlockLine::new(""),
            CodeBlockLine::new("    Ok(())").with_variant(CodeBlockLineVariant::Added),
        ];
        let expected = format!("{first}\n\n    Ok(())");
        let state = CodeBlockContentState::new(
            source,
            CodeBlockContentOptions {
                line_numbers: true,
                start_line: 98,
                ..Default::default()
            },
        );
        content
            .configure(ctx, &Theme::default(), &state, "Code output")
            .unwrap();
        content.width(px(220.)).height(px(200.));
        let snapshot = idle(content.as_mut(), ctx, (300., 250.)).unwrap();
        let before = content.scroll().snapshot().unwrap();
        assert!(before.maximum().0 > 0.);
        assert_eq!(before.viewport.1, 190.);
        assert!(
            snapshot
                .nodes
                .iter()
                .all(|node| !matches!(node.name.as_deref(), Some("98" | "99" | "100" | "+" | "−")))
        );
        let selection = content.selection();
        selection.select_all();
        assert_eq!(
            selection.selected_text().as_deref(),
            Some(expected.as_str())
        );

        state.options.set(CodeBlockContentOptions {
            line_numbers: true,
            wrap: true,
            start_line: 1998,
            ..Default::default()
        });
        idle(content.as_mut(), ctx, (300., 250.)).unwrap();
        let after = content.scroll().snapshot().unwrap();
        assert!(after.maximum().0 < 0.01);
        assert_eq!(after.viewport.1, 200.);
        assert_eq!(
            selection.selected_text().as_deref(),
            Some(expected.as_str())
        );
    });
}

#[test]
fn replacing_the_document_can_release_two_mutually_dependent_gutters() {
    use crate::{test_frames::idle, theme::Theme};
    use gfx_ui::{build::Widget, layout::StyleExt, prelude::*, testing::with_build_context};

    with_build_context(|ctx| {
        let mut content = CodeBlockContent::build(ctx).unwrap();
        let state = CodeBlockContentState::new("a".repeat(70) + "\na\na\na\na", Default::default());
        content
            .configure(ctx, &Theme::default(), &state, "Code output")
            .unwrap();
        content.width(px(220.)).height(px(97.));
        idle(content.as_mut(), ctx, (320., 250.)).unwrap();
        let line = "abcdefghijklmnopqrstuvwxy";
        let width = content
            .inner
            .content()
            .inner
            .text
            .measure_text_size(line, ctx.font_system)
            .0
            + 29.;
        content.width(px(width));
        idle(content.as_mut(), ctx, (320., 250.)).unwrap();
        assert_eq!(
            content.scroll().snapshot().unwrap().has_overflow(),
            (true, true)
        );
        assert!(content.inner.inner.vertical.is_visible());
        assert!(content.inner.inner.horizontal.is_visible());
        state
            .source
            .set(CodeBlockSource::from(format!("{line}\nx\nx")));
        idle(content.as_mut(), ctx, (320., 250.)).unwrap();
        let view = content.scroll().snapshot().unwrap();
        assert_eq!(view.has_overflow(), (false, false));
        assert_eq!(view.viewport, (width, 97.));
        assert!(!content.inner.inner.vertical.is_visible());
        assert!(!content.inner.inner.horizontal.is_visible());
    });
}
