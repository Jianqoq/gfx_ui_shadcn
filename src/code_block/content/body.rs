//! Native glyph layout is shared by selection, wrapping, and line decoration.
use super::CodeBlockContentState;
use crate::code_block::{
    CodeBlockLineVariant,
    document::{Decoration, Document, NativeText},
    family::Facts,
};
use crate::{
    bindings::Bindings,
    native_alias::native_alias,
    theme::{Theme, Tokens, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Recording, RecordingResultExt, RenderCtx, Widget},
    elements::{Rect, Text},
    hit_test::result::BoxHitTestResult,
    interaction::{PointerEvents, spatial_index::ClipRegion},
    layout::StyleExt,
    lib::taffy::{Dimension, Display, LengthPercentage, LengthPercentageAuto},
    macros::{WidgetTrace, component},
    prelude::*,
    rendering::backend::{Brush as PaintBrush, Canvas, PaintColor, Radius, kurbo::Rect as Bounds},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    text::{RichText, TextAlign, TextSpan, TextSpanStyle, TextWrap},
    var::StateCell,
};
use std::{fmt::Write, rc::Rc};

#[component(hierarchy:root {numbers text markers})]
pub struct CodeBlockBodySurface {
    #[child]
    pub root: Rect,
    #[child]
    pub numbers: Text,
    #[child]
    pub text: Text,
    #[child]
    pub markers: Text,
}

#[derive(WidgetTrace)]
pub struct CodeBlockBody {
    #[widget_trace]
    pub inner: Box<CodeBlockBodySurface>,
    bindings: Bindings,
    state: CodeBlockContentState,
    tokens: StateCell<Tokens>,
    document: Option<Document>,
    document_key: Option<(u64, bool, i64)>,
    wrapped: Option<bool>,
    projection: Option<Projection>,
}

#[derive(Clone, Copy, PartialEq)]
struct LayoutKey {
    width: f32,
    height: f32,
    text_width: f32,
    text_height: f32,
    text_top: f32,
    line_height: f32,
    scale: f32,
    muted: Color,
    muted_foreground: Color,
    destructive: Color,
}
struct Projection {
    key: LayoutKey,
    paint: Option<Rc<Canvas>>,
}

impl CodeBlockBody {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        facts: StateCell<Facts>,
        state: &CodeBlockContentState,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        self.state = state.clone();
        self.tokens = theme.tokens.clone();
        self.document_key = None;
        self.wrapped = None;
        self.projection = None;
        let family = crate::theme::ui_monospace_family(ctx.font_system);
        let b = &self.bindings;
        let options = state.options.clone();
        let f = facts.clone();
        let style = theme.style.clone();
        let inline = b.cell([f.dependency(), style.dependency()], move || {
            LengthPercentage::length(f.get_val().spacing(style.get_val()))
        });
        let f = facts.clone();
        let style = theme.style.clone();
        let block_start = b.cell([f.dependency(), style.dependency()], move || {
            let f = f.get_val();
            if f.header {
                if f.small() { 6. } else { 8. }
            } else {
                f.spacing(style.get_val())
            }
        });
        let f = facts.clone();
        let style = theme.style.clone();
        let block_end = b.cell([f.dependency(), style.dependency()], move || {
            let f = f.get_val();
            LengthPercentage::length(if f.footer && !f.small() {
                8.
            } else {
                f.spacing(style.get_val())
            })
        });
        let start = block_start.as_state().clone();
        self.inner
            .root
            .width(pct(100.))
            .flex_direction(flex_row())
            .align_items(align_start())
            .flex_shrink(0.)
            .gap(px(12.))
            .color(Color::TRANSPARENT)
            .pad_left(&inline)
            .pad_right(&inline)
            .pad_top(&b.cell([start.dependency()], move || {
                LengthPercentage::length(start.get_val())
            }))
            .pad_bottom(&block_end);
        let f = facts.clone();
        let font = b.cell([f.dependency()], move || f.get_val().font_size());
        let f = facts.clone();
        let line_height = b.cell([f.dependency()], move || f.get_val().font_size() * 1.625);
        let height = line_height.as_state().clone();
        self.inner
            .text
            .min_height(&b.cell([height.dependency()], move || {
                LengthPercentageAuto::length(height.get_val())
            }));
        for text in [
            &mut self.inner.numbers,
            &mut self.inner.text,
            &mut self.inner.markers,
        ] {
            text.family(family)
                .font_size(&font)
                .line_height(&line_height)
                .flex_shrink(0.);
        }
        let f = facts.clone();
        let tokens = theme.tokens.clone();
        self.inner
            .text
            .color(b.value([f.dependency(), tokens.dependency()], move || {
                let t = tokens.get_val();
                Brush::Solid(if f.get_val().destructive() {
                    t.destructive
                } else {
                    t.foreground
                })
            }))
            .align(TextAlign::Left)
            .semantic_role(SemanticRole::Label);
        let token = theme.tokens.clone();
        self.inner
            .numbers
            .color(b.value([token.dependency()], move || {
                Brush::Solid(token.get_val().muted_foreground)
            }))
            .align(TextAlign::Right)
            .min_width(px(24.))
            .width(Dimension::max_content());
        self.inner.numbers.wrap(TextWrap::None);
        self.inner.numbers.set_pointer_events(PointerEvents::None);
        self.inner
            .markers
            .position(absolute())
            .inset_left(px(4.))
            .inset_top(&b.cell([block_start.dependency()], move || {
                LengthPercentageAuto::length(block_start.get_val())
            }))
            .width(Dimension::max_content())
            .align(TextAlign::Left);
        self.inner.markers.wrap(TextWrap::None);
        self.inner.markers.set_pointer_events(PointerEvents::None);
        // The visible gutter and pseudo-markers are outside the accessibility text and selection.
        let text_ref = self.inner.text.semantic_node_ref();
        self.inner
            .root
            .semantics_handle()
            .set_logical_children([text_ref]);
        let redraw = self.inner.root.get_base().get_redraw_signal();
        let redraw_content = redraw.clone();
        let watch = state.source.watch(move || redraw_content.set(true));
        b.on_retire(move || drop(watch));
        b.watch(&options, move |_| redraw.set(true));
        Ok(())
    }

    fn update_document(&mut self) -> gfx_ui::errors::Result<()> {
        let options = self.state.options.get_val();
        let key = (
            self.state.source.revision(),
            options.line_numbers,
            options.start_line,
        );
        if self.document_key != Some(key) {
            let document = Document::compile(&self.state.source.get_ref(), options)?;
            if self
                .document
                .as_ref()
                .is_none_or(|previous| previous.text != document.text)
            {
                // Painted Text does not publish its string outside a naming scope.
                // Expose the same logical buffer to UIA as to selection, including blank lines.
                let source = match &document.text {
                    NativeText::Plain(text) => {
                        self.inner.text.text(text.clone());
                        text.clone()
                    }
                    NativeText::Rich(text) => {
                        self.inner.text.rich_text(text.clone());
                        text.spans().iter().map(|span| span.text.as_str()).collect()
                    }
                };
                self.inner.text.accessible_name(source);
            }
            self.inner
                .numbers
                .display(if options.line_numbers {
                    Display::Flex
                } else {
                    Display::None
                })
                .visible(options.line_numbers);
            self.inner
                .numbers
                .text(gutter(document.rows.iter().map(|row| row.number)));
            self.inner.markers.text(String::new());
            self.document = Some(document);
            self.document_key = Some(key);
            self.projection = None;
        }
        if self.wrapped != Some(options.wrap) {
            if options.wrap {
                self.inner.root.width(pct(100.)).min_width(px(0.));
            } else {
                self.inner
                    .root
                    .width(Dimension::max_content())
                    .min_width(pct(100.));
            }
            self.inner
                .text
                .min_width(px(0.))
                .width(if options.wrap {
                    Dimension::auto()
                } else {
                    Dimension::max_content()
                })
                .flex_basis(if options.wrap {
                    Dimension::length(0.)
                } else {
                    Dimension::auto()
                })
                .flex_grow(if options.wrap { 1. } else { 0. });
            self.inner.text.wrap(if options.wrap {
                TextWrap::WordOrGlyph
            } else {
                TextWrap::None
            });
            self.wrapped = Some(options.wrap);
            self.projection = None;
        }
        Ok(())
    }
}

fn gutter(rows: impl IntoIterator<Item = Option<i64>>) -> String {
    let mut text = String::new();
    for (index, number) in rows.into_iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        if let Some(number) = number {
            write!(&mut text, "{number}").expect("writing to String");
        }
    }
    text
}

fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<CodeBlockBody>> {
    ctx.construct(|ctx| {
        let inner = CodeBlockBodySurface::build(ctx)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(CodeBlockBody {
            inner,
            bindings,
            state: CodeBlockContentState::default(),
            tokens: Theme::default().tokens,
            document: None,
            document_key: None,
            wrapped: None,
            projection: None,
        }))
    })
}
fn before(
    value: &mut CodeBlockBody,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.update_document()?;
    value.inner.before_compute_layout(ctx, visible)
}
fn hit(
    value: &CodeBlockBody,
    out: &mut BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, p, clip)
}
fn after(value: &mut CodeBlockBody, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let Some(document) = &value.document else {
        return Ok(false);
    };
    if document.rows.is_empty() {
        return Ok(false);
    }
    let body = ctx.tree.layout(value.inner.root.id())?;
    let text = ctx.tree.layout(value.inner.text.id())?;
    let token = value.tokens.get_val();
    let key = LayoutKey {
        width: body.size.width,
        height: body.size.height,
        text_width: text.size.width,
        text_height: text.size.height,
        text_top: text.location.y,
        line_height: value.inner.text.get_line_height(),
        scale: ctx.build_context().scale_factor(),
        muted: token.muted,
        muted_foreground: token.muted_foreground,
        destructive: token.destructive,
    };
    if value.projection.as_ref().is_some_and(|p| p.key == key) {
        return Ok(false);
    }
    let buffer = value.inner.text.get_buffer();
    let mut painted_rows = Vec::new();
    let mut number_rows = Vec::new();
    let mut marker_spans = document
        .rows
        .iter()
        .any(|row| {
            matches!(
                row.variant,
                CodeBlockLineVariant::Added | CodeBlockLineVariant::Removed
            )
        })
        .then(Vec::new);
    let mut previous = None;
    for run in buffer.layout_runs() {
        let row = document.rows.get(run.line_i).copied().unwrap_or_default();
        let first = previous != Some(run.line_i);
        previous = Some(run.line_i);
        number_rows.push(if first { row.number } else { None });
        if let Some(spans) = &mut marker_spans {
            if !spans.is_empty() {
                spans.push(TextSpan::new("\n"));
            }
            spans.push(if first && row.diff_marker {
                marker(row, token)
            } else {
                TextSpan::default()
            });
        }
        let color = match row.variant {
            CodeBlockLineVariant::Added | CodeBlockLineVariant::Highlighted => token.muted,
            CodeBlockLineVariant::Removed => alpha(token.destructive, 0.1),
            CodeBlockLineVariant::Default => continue,
        };
        let top = f64::from(key.text_top + run.line_top);
        painted_rows.push((
            Bounds::new(
                0.,
                top,
                f64::from(key.width),
                top + f64::from(run.line_height),
            ),
            color,
        ));
    }
    drop(buffer);
    if value.state.options.get_val().line_numbers {
        value.inner.numbers.text(gutter(number_rows));
    }
    if let Some(spans) = marker_spans {
        value.inner.markers.rich_text(RichText::new(spans)?);
    }
    let paint = if painted_rows.is_empty() {
        None
    } else {
        let mut canvas = Canvas::new(key.width.ceil() as u32, key.height.ceil() as u32, key.scale);
        for (bounds, color) in painted_rows {
            canvas.push_rect(
                bounds,
                Radius::ZERO,
                PaintBrush::Solid(PaintColor::from_rgba8(color.r, color.g, color.b, color.a)),
            );
        }
        Some(Rc::new(canvas))
    };
    value.projection = Some(Projection { key, paint });
    Ok(false)
}

fn marker(row: Decoration, tokens: Tokens) -> TextSpan {
    let (text, color) = match row.variant {
        CodeBlockLineVariant::Added => ("+", tokens.muted_foreground),
        CodeBlockLineVariant::Removed => ("−", tokens.destructive),
        _ => return TextSpan::default(),
    };
    TextSpan {
        text: text.into(),
        style: TextSpanStyle {
            color: Some(color),
            ..Default::default()
        },
        metadata: 0,
    }
}

fn render(value: &mut CodeBlockBody, ctx: &mut RenderCtx) -> Recording {
    if let Some(paint) = value
        .projection
        .as_ref()
        .and_then(|projection| projection.paint.as_ref())
        && value.inner.root.is_visible()
    {
        ctx.append_cached_scene(
            value.id().retained(27),
            paint,
            value.inner.root.get_base().world_transform(),
        )
        .recording()?;
    }
    value.inner.render(ctx)
}
native_alias!([] CodeBlockBody => CodeBlockBodySurface,build:build,before:before,hit:hit,after:after,render:render);
