//! Chromium paints a single-line editor's font box, and a textarea's full line.
#[path = "support/context.rs"]
mod font_context;
use gfx_ui_shadcn::{
    gfx_ui::{build::Widget, elements::TextSelectionBox, testing::semantic_snapshot},
    input::{Input, InputEvents, InputProps, InputState},
    textarea::{Textarea, TextareaEvents, TextareaProps, TextareaState},
    theme::Theme,
};
#[test]
fn native_editors_choose_paint_extent_without_changing_copy_or_line_geometry() {
    font_context::with_fonts(|ctx| {
        let mut input = Input::build(ctx).unwrap();
        let state = InputState::new("keep source");
        for _ in 0..2 {
            input
                .configure(
                    ctx,
                    &Theme::default(),
                    &state,
                    InputProps::default(),
                    InputEvents::default(),
                )
                .unwrap();
            semantic_snapshot(input.as_mut(), ctx, (300., 90.)).unwrap();
            let handle = input.root.text.selection_handle();
            assert_eq!(handle.paint_box(), TextSelectionBox::Font);
            handle.select_all();
            assert_eq!(handle.selected_text().as_deref(), Some("keep source"));
        }
        let mut area = Textarea::build(ctx).unwrap();
        area.configure(
            ctx,
            &Theme::default(),
            &TextareaState::new("one\ntwo"),
            TextareaProps::default(),
            TextareaEvents::default(),
        )
        .unwrap();
        semantic_snapshot(area.as_mut(), ctx, (300., 150.)).unwrap();
        let handle = area.root.text.selection_handle();
        assert_eq!(handle.paint_box(), TextSelectionBox::Line);
        handle.select_all();
        assert_eq!(handle.selected_text().as_deref(), Some("one\ntwo"));
    });
}
