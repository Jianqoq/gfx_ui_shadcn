//! CSS flow reaches actual prepared text fragments, independently of nonvisual DirectionProvider.
use gfx_ui_shadcn::{
    direction::Direction,
    gfx_ui::{
        build::Widget,
        elements::{Rect, Text, TextSelection},
        layout::StyleExt,
        lib::cosmic_text::{Cursor, Direction as ParagraphDirection},
        macros::component,
        prelude::*,
        testing::with_build_context,
        text::{TextAlign, TextDirection, TextStyle, TextWrap},
        var::StateCell,
    },
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
#[path = "support/frames.rs"]
mod frames;
#[component(hierarchy:root {line})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    line: Text,
}
fn first_line(text: &Text) -> (f32, f32, f32, f32) {
    text.range_rects(TextSelection::new(
        Some(Cursor::new(0, 0)),
        Some(Cursor::new(0, 4)),
    ))
    .unwrap()[0]
}

fn assert_line_at_edge(line: &Text, right: bool) {
    let fragment = first_line(line);
    let x = line.get_base().get_global_pos().0;
    let (actual, expected) = if right {
        (fragment.0 + fragment.2, x + line.get_size().0)
    } else {
        (fragment.0, x)
    };
    assert!(
        (actual - expected).abs() < 0.02 && fragment.2 > 30.,
        "prepared fragment {fragment:?} must align at {expected}, measured {actual}"
    );
    assert_eq!(line.get_buffer().lines[0].text(), "AAPL");
}

#[test]
fn css_rtl_aligns_an_unstyled_latin_paragraph_at_inline_start_and_preserves_explicit_left() {
    with_build_context(|ctx| {
        ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
        ctx.default_font = FONT_FAMILY;
        let mut area = ScrollArea::<Body>::build(ctx).unwrap();
        area.width(px(200.)).height(px(100.));
        area.content_mut().root.width(px(400.)).height(px(100.));
        area.content_mut()
            .line
            .text("AAPL".to_owned())
            .font_size(14.)
            .line_height(24.)
            .width(pct(100.));
        area.content_mut().line.wrap(TextWrap::None);
        let css = StateCell::new(Direction::Rtl);
        area.configure(
            ctx,
            &Theme::default(),
            ScrollAreaProps {
                direction_source: Some(&css),
                ..Default::default()
            },
        )
        .unwrap();
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_line_at_edge(&area.content().line, true);
        let revision = area
            .content()
            .line
            .with_prepared_layout(|view| view.revision())
            .expect("initial text is prepared");
        area.context().scroll_to(72., 0.).unwrap();
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_line_at_edge(&area.content().line, true);
        assert_eq!(
            area.content()
                .line
                .with_prepared_layout(|view| view.revision()),
            Some(revision),
            "scrolling reuses the prepared paragraph"
        );

        area.content_mut().line.align(TextAlign::Left);
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_line_at_edge(&area.content().line, false);
        assert_eq!(
            area.content().line.get_buffer().direction(),
            ParagraphDirection::RightToLeft
        );

        area.content_mut().line.align(TextAlign::Start);
        let id = area.content().line.id();
        css.set(Direction::Ltr);
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_line_at_edge(&area.content().line, false);
        assert_eq!(area.content().line.id(), id);

        ctx.provide_text_style(
            area.content().root.id(),
            TextStyle {
                direction: Some(TextDirection::Rtl),
                ..Default::default()
            },
        )
        .unwrap();
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_line_at_edge(&area.content().line, true);
        area.content_mut().line.direction(TextDirection::Ltr);
        frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
        assert_line_at_edge(&area.content().line, false);
    });
}
