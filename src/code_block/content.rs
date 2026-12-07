//! Focusable preformatted viewport with a typed, live code document.
mod body;
mod selection_drag;
use super::{
    CodeBlockSource,
    family::{CodePart, Kind, Scope},
};
use crate::{
    native_alias::native_alias,
    scroll_area::{ScrollArea, ScrollAreaContext, ScrollAreaProps, ScrollOrientation},
    scroll_fade as fade,
    theme::Theme,
};
use body::CodeBlockBody;
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RenderCtx, Widget},
    elements::TextSelectionHandle,
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    var::{State, StateCell},
};
use selection_drag::SelectionDragScroll;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodeBlockContentOptions {
    pub wrap: bool,
    pub line_numbers: bool,
    pub start_line: i64,
    pub tab_stop: bool,
}
impl Default for CodeBlockContentOptions {
    fn default() -> Self {
        Self {
            wrap: false,
            line_numbers: false,
            start_line: 1,
            tab_stop: true,
        }
    }
}
#[derive(Clone, Default)]
pub struct CodeBlockContentState {
    pub source: State<CodeBlockSource>,
    pub options: StateCell<CodeBlockContentOptions>,
}
impl CodeBlockContentState {
    pub fn new(source: impl Into<CodeBlockSource>, options: CodeBlockContentOptions) -> Self {
        Self {
            source: State::new(source.into()),
            options: StateCell::new(options),
        }
    }
}

#[derive(WidgetTrace)]
pub struct CodeBlockContent {
    #[widget_trace]
    pub inner: Box<ScrollArea<CodeBlockBody>>,
    part: CodePart,
    state: CodeBlockContentState,
    fade: fade::ScrollFade,
    gutters: StateCell<(bool, bool)>,
    gutter_inputs: Option<GutterInputs>,
    selection_drag: SelectionDragScroll,
}

impl CodeBlockContent {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CodeBlockContentState,
        name: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.part.part.validate(ctx)?;
        self.selection_drag.stop();
        let b = &self.part.part.bindings;
        b.clear();
        let options = state.options.clone();
        let wrap = b.cell([options.dependency()], move || !options.get_val().wrap);
        self.inner.configure(
            ctx,
            theme,
            ScrollAreaProps {
                horizontal_scrollbar_source: Some(wrap.as_state()),
                accessible_name: name,
                ..Default::default()
            },
        )?;
        self.inner
            .inner
            .root
            .min_width(px(0.))
            .min_height(px(0.))
            .width(pct(100.));
        // The browser's thin scrollbar reserves a gutter only on an overflowing
        // axis. A natural-height pre grows to include its horizontal rail.
        self.inner
            .inner
            .root
            .display(flex())
            .flex_direction(flex_column())
            .align_items(align_stretch());
        let gutters = self.gutters.clone();
        let right = b.cell([gutters.dependency()], move || gutter(gutters.get_val().1));
        let gutters = self.gutters.clone();
        let bottom = b.cell([gutters.dependency()], move || gutter(gutters.get_val().0));
        self.inner
            .inner
            .viewport
            .width(Dimension::auto())
            .height(Dimension::auto())
            .min_width(px(0.))
            .min_height(px(0.))
            .flex_grow(1.)
            .flex_shrink(1.)
            .margin_right(&right)
            .margin_bottom(&bottom)
            .ring(0., Color::TRANSPARENT);
        self.inner
            .inner
            .vertical
            .use_thin_skin(ctx, theme, ScrollOrientation::Vertical)?;
        self.inner
            .inner
            .horizontal
            .use_thin_skin(ctx, theme, ScrollOrientation::Horizontal)?;
        let focus = self.inner.focus_visible_source();
        let scope = b.cell([focus.dependency()], move || Scope::Content {
            focus_visible: focus.get_val(),
        });
        self.part.part.bind_scope_source(scope.as_state());
        let options = state.options.clone();
        let attributes = self.part.attributes();
        self.part.data(
            ctx,
            b.value([options.dependency()], move || {
                let options = options.get_val();
                let mut attributes = attributes.clone();
                if options.wrap {
                    attributes = attributes.with("wrap", "true");
                }
                if options.line_numbers {
                    attributes = attributes.with("numbered", "true");
                }
                attributes
            })
            .as_state(),
        )?;
        self.inner
            .content_mut()
            .configure(ctx, theme, self.part.facts(), state)?;
        self.state = state.clone();
        self.gutter_inputs = None;
        self.inner
            .set_viewport_tab_stop(Some(state.options.get_val().tab_stop));
        Ok(())
    }

    pub fn scroll(&self) -> ScrollAreaContext {
        self.inner.context()
    }

    pub fn selection(&mut self) -> TextSelectionHandle {
        self.inner.content_mut().inner.text.selection_handle()
    }
}

fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<CodeBlockContent>> {
    ctx.construct(|ctx| {
        let mut inner = ScrollArea::build(ctx)?;
        let part = CodePart::new(ctx, inner.as_ref(), Kind::Content)?;
        let selection_drag = SelectionDragScroll::new(ctx, inner.as_mut())?;
        Ok(Box::new(CodeBlockContent {
            inner,
            part,
            state: CodeBlockContentState::default(),
            fade: fade::ScrollFade::default(),
            gutters: StateCell::default(),
            gutter_inputs: None,
            selection_drag,
        }))
    })
}
#[derive(PartialEq)]
struct GutterInputs {
    source_revision: u64,
    wrap: bool,
    line_numbers: bool,
    start_line: i64,
    small: bool,
    window: Option<(f32, f32)>,
}

fn before(
    value: &mut CodeBlockContent,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    value.part.prepare(ctx)?;
    let options = value.state.options.get_val();
    value.inner.set_viewport_tab_stop(Some(options.tab_stop));
    let inputs = GutterInputs {
        source_revision: value.state.source.revision(),
        wrap: options.wrap,
        line_numbers: options.line_numbers,
        start_line: options.start_line,
        small: value.part.facts().get_val().small(),
        window: ctx.viewport_size(),
    };
    if value
        .gutter_inputs
        .as_ref()
        .is_some_and(|previous| previous.source_revision != inputs.source_revision)
    {
        value.selection_drag.stop();
    }
    // Start a new content measurement without the previous scrollbars. Otherwise two
    // old gutters can keep each other alive after the document shrinks.
    if value.gutter_inputs.as_ref() != Some(&inputs) {
        value.gutter_inputs = Some(inputs);
        value.gutters.set_if_changed((false, false));
    }
    let visible = value.inner.before_compute_layout(ctx, visible)?;
    if !visible {
        value.selection_drag.stop();
    }
    Ok(visible)
}
fn hit(
    value: &CodeBlockContent,
    out: &mut BoxHitTestResult,
    point: (f32, f32),
    clip: Option<&ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, point, clip)
}
fn gutter(reserved: bool) -> LengthPercentageAuto {
    LengthPercentageAuto::length(if reserved { 10. } else { 0. })
}

fn after(value: &mut CodeBlockContent, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let (horizontal, vertical) = value.inner.context().snapshot()?.has_overflow();
    if value.gutters.get_val() != (horizontal, vertical) {
        value.gutters.set((horizontal, vertical));
        ctx.request_redraw();
    }
    Ok(false)
}

fn projected(value: &mut CodeBlockContent, _: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
    value.selection_drag.project(
        value.inner.inner.viewport.as_ref(),
        value.inner.content().inner.text.as_ref(),
    )?;
    Ok(())
}

fn render(value: &mut CodeBlockContent, ctx: &mut RenderCtx) -> Recording {
    let view = value.inner.inner.root.get_base();
    let scroll = value.inner.context().snapshot();
    let vertical = value.state.options.get_val().wrap;
    let Some((start, end)) = scroll.ok().map(|s| {
        let edges = s.overflow_distances();
        if vertical {
            (edges.y_start, edges.y_end)
        } else {
            (edges.x_start, edges.x_end)
        }
    }) else {
        return value.inner.render(ctx);
    };
    let geometry = fade::View {
        size: view.get_size(),
        transform: view.world_transform(),
        border_clip: None,
        vertical,
        start,
        end,
    };
    let id = value.id();
    value
        .fade
        .render(ctx, id, geometry, |ctx| value.inner.render(ctx))
}

native_alias!([] CodeBlockContent => ScrollArea<CodeBlockBody>, build:build, before:before, hit:hit, after:after, projected:projected, render:render);
