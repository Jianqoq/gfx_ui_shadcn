use gfx_ui_shadcn::{
    card::CardDescription,
    gfx_ui::{
        Color, Command,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text, TextSelection, TextSelectionHandle},
        layout::StyleExt,
        lib::cosmic_text::Cursor,
        macros::component,
        prelude::*,
        text::{RichText, TextLineHeight, TextSpan, TextSpanStyle, TextWeight, TextWrap},
        var::State,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    textarea::Textarea,
    theme::{Mode, Theme},
};
use std::{cell::RefCell, rc::Rc};
pub fn parameters() -> (String, String, serde_json::Value, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let id = std::env::var("SHADCN_SELECTION_PAINT").unwrap_or_else(|_| "normal".into());
    let cases: serde_json::Value = serde_json::from_str(include_str!(
        "../../tests/fixtures/selection-paint-cases.json"
    ))
    .unwrap();
    let case = cases
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap()
        .clone();
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (style, mode, case, theme)
}
pub struct SelectionReading {
    pub rects: Vec<(f32, f32, f32, f32)>,
}
pub static READING: std::sync::Mutex<Option<SelectionReading>> = std::sync::Mutex::new(None);
#[component(hierarchy:root {card input area})]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    card: CardDescription,
    #[child]
    input: Input,
    #[child]
    area: Textarea,
}
fn cursor(source: &str, at: usize) -> Cursor {
    assert!(source.is_char_boundary(at));
    let prefix = &source[..at];
    Cursor::new(
        prefix.bytes().filter(|&c| c == b'\n').count(),
        at - prefix.rfind('\n').map_or(0, |index| index + 1),
    )
}
fn configure_text(text: &mut Text, case: &serde_json::Value) {
    text.font_size(case["size"].as_f64().unwrap() as f32)
        .line_height(case["line"].as_f64().unwrap() as f32)
        .weight(TextWeight::NORMAL)
        .color(Color::rgb(23, 23, 23))
        .selection_color(Color::rgb(0, 105, 202))
        .selection_foreground(Color::TRANSPARENT)
        .automation_id("text");
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, case, theme) = parameters();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let kind = case["kind"].as_str().unwrap();
        self.card.visible(kind == "card");
        self.input.visible(kind == "input");
        self.area.visible(kind == "textarea");
        let source = case["text"].as_str().unwrap().to_owned();
        let width = case["width"].as_f64().unwrap() as f32;
        let selected = Rc::new(RefCell::new(None::<TextSelectionHandle>));
        if kind == "card" {
            self.card.configure(ctx, &theme)?;
            self.card
                .root
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(24.))
                .width(px(width));
            let case = case.clone();
            let selection = selected.clone();
            self.card
                .root
                .handle()
                .push_with::<Text, _>(move |text, _| {
                    configure_text(text, &case);
                    text.width(pct(100.)).wrap(TextWrap::WordOrGlyph);
                    if case["rich"].as_bool() == Some(true) {
                        let mut large = TextSpan::new("BIG");
                        large.style = TextSpanStyle {
                            font_size: Some(22.),
                            line_height: Some(TextLineHeight::Pixels(
                                case["line"].as_f64().unwrap() as f32,
                            )),
                            weight: Some(TextWeight::BOLD),
                            ..Default::default()
                        };
                        text.rich_text(RichText::new([
                            TextSpan::new("small "),
                            large,
                            TextSpan::new(" small"),
                        ])?);
                    } else {
                        text.text(case["text"].as_str().unwrap().to_owned());
                    }
                    selection.replace(Some(text.selection_handle()));
                    Ok(())
                })?;
        } else {
            let state = InputState {
                value: State::new(source.clone()),
                default_value: State::new(source.clone()),
                ..Default::default()
            };
            let props = InputProps {
                accessible_name: "Selection field",
                ..Default::default()
            };
            if kind == "input" {
                self.input
                    .configure(ctx, &theme, &state, props, InputEvents::default())?;
                self.input
                    .root
                    .root
                    .position(absolute())
                    .inset_left(px(24.))
                    .inset_top(px(24.))
                    .width(px(width))
                    .height(px(case["height"].as_f64().unwrap() as f32))
                    .automation_id("control");
                configure_text(&mut self.input.root.text, &case);
                selected.replace(Some(self.input.root.text.selection_handle()));
            } else {
                self.area
                    .configure(ctx, &theme, &state, props, InputEvents::default())?;
                self.area
                    .root
                    .root
                    .position(absolute())
                    .inset_left(px(24.))
                    .inset_top(px(24.))
                    .width(px(width))
                    .height(px(case["height"].as_f64().unwrap() as f32))
                    .automation_id("control");
                configure_text(&mut self.area.root.text, &case);
                selected.replace(Some(self.area.root.text.selection_handle()));
            }
        }
        let start = case["start"].as_u64().unwrap() as usize;
        let end = case["end"].as_u64().unwrap() as usize;
        let expected = source[start..end].to_owned();
        let command = Command::new("selection.paint", "Select authored source", move |_| {
            let handle = selected.borrow().as_ref().unwrap().clone();
            handle.set(TextSelection::new(
                Some(cursor(&source, start)),
                Some(cursor(&source, end)),
            ));
            handle.set_visible(true);
            anyhow::ensure!(handle.selected_text().as_deref() == Some(expected.as_str()));
            *READING.lock().unwrap() = Some(SelectionReading {
                rects: handle.selection_rects(),
            });
            Ok(())
        });
        ctx.register_command(self.root.id(), &command)?;
        Ok(())
    }
}
