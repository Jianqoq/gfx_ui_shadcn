//! Authored lines compile to one selectable buffer. Gutter and diff glyphs are paint only.
use super::content::CodeBlockContentOptions;
use gfx_ui::{
    Color,
    text::{RichText, TextSpan, TextSpanStyle, TextWeight},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockLineVariant {
    #[default]
    Default,
    Added,
    Removed,
    Highlighted,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBlockSpan {
    pub text: String,
    pub color: Option<Color>,
    pub weight: Option<TextWeight>,
    pub italic: bool,
}
impl CodeBlockSpan {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Default::default()
        }
    }
    fn styled(&self) -> bool {
        self.color.is_some() || self.weight.is_some() || self.italic
    }
    fn to_native(&self) -> TextSpan {
        TextSpan {
            text: self.text.clone(),
            style: TextSpanStyle {
                color: self.color,
                weight: self.weight,
                italic: self.italic,
                ..Default::default()
            },
            metadata: 0,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeBlockLine {
    pub spans: Vec<CodeBlockSpan>,
    pub variant: CodeBlockLineVariant,
}
impl CodeBlockLine {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            spans: vec![CodeBlockSpan::new(text)],
            ..Default::default()
        }
    }
    pub fn with_variant(mut self, variant: CodeBlockLineVariant) -> Self {
        self.variant = variant;
        self
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CodeBlockSource {
    Text(String),
    Lines(Vec<CodeBlockLine>),
}
impl Default for CodeBlockSource {
    fn default() -> Self {
        Self::Text(String::new())
    }
}
impl From<String> for CodeBlockSource {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}
impl From<&str> for CodeBlockSource {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}
impl From<Vec<CodeBlockLine>> for CodeBlockSource {
    fn from(value: Vec<CodeBlockLine>) -> Self {
        Self::Lines(value)
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Decoration {
    pub number: Option<i64>,
    pub variant: CodeBlockLineVariant,
    pub diff_marker: bool,
}

#[derive(PartialEq)]
pub(super) enum NativeText {
    Plain(String),
    Rich(RichText),
}
pub(super) struct Document {
    pub text: NativeText,
    pub rows: Vec<Decoration>,
}
impl Document {
    pub fn compile(
        source: &CodeBlockSource,
        options: CodeBlockContentOptions,
    ) -> anyhow::Result<Self> {
        let (text, rows) = match source {
            CodeBlockSource::Text(source) => {
                // The numbered source removes one terminal newline before splitting.
                // In plain preformatted text a terminal newline is not a second painted line.
                let displayed = source.strip_suffix('\n').unwrap_or(source);
                let rows = if options.line_numbers {
                    displayed
                        .split('\n')
                        .enumerate()
                        .map(|(index, _)| Decoration {
                            number: Some(line_number(options.start_line, index)),
                            ..Default::default()
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let text = if options.line_numbers {
                    displayed
                } else {
                    source
                };
                (NativeText::Plain(text.to_owned()), rows)
            }
            CodeBlockSource::Lines(lines) => {
                let mut rows = Vec::with_capacity(lines.len());
                let mut spans = Vec::new();
                for (index, line) in lines.iter().enumerate() {
                    if index > 0 {
                        spans.push(TextSpan::new("\n"));
                    }
                    rows.push(Decoration {
                        number: options
                            .line_numbers
                            .then(|| line_number(options.start_line, index)),
                        variant: line.variant,
                        diff_marker: true,
                    });
                    for span in &line.spans {
                        rows.extend(span.text.bytes().filter(|b| *b == b'\n').map(|_| {
                            Decoration {
                                variant: line.variant,
                                ..Default::default()
                            }
                        }));
                        spans.push(span.to_native());
                    }
                }
                let has_style = lines
                    .iter()
                    .flat_map(|line| &line.spans)
                    .any(CodeBlockSpan::styled);
                let text = if has_style {
                    NativeText::Rich(RichText::new(spans)?)
                } else {
                    NativeText::Plain(spans.into_iter().map(|span| span.text).collect())
                };
                (text, rows)
            }
        };
        Ok(Self { text, rows })
    }
}

fn line_number(start: i64, index: usize) -> i64 {
    start.saturating_add(i64::try_from(index).unwrap_or(i64::MAX))
}
