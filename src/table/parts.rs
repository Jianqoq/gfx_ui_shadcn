use super::{
    CellAlign, TableBlockSizing, TableCellProps, TableColumnVisibility, TableHeadScope,
    TableInlineSizing, TableRowState, TableScrollbarMode, background, borders,
    context::{Kind, Part, Scope},
    direction::Flow,
    selectors, skin,
};
use crate::{
    bindings::Bindings,
    data,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    native_alias::native_alias,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, SceneInfo, Widget},
    elements::{CanvasView, DynChildren, DynChildrenHandle, ScrollBarX, ScrollBarY},
    layout::BlockInlineLayout,
    lib::taffy::{Display, ExpandedDimension, ExpandedLengthPercentageAuto},
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
    var::{StateCell, VarArg, VarCellArg},
};
use std::{marker::PhantomData, rc::Rc};
#[doc(hidden)]
#[component(hierarchy:root {content})]
pub struct TableSurface {
    #[child]
    #[opacity]
    pub root: DynChildren,
    #[child]
    #[view_transform]
    pub content: DynChildren,
}
#[doc(hidden)]
#[component(hierarchy:root {
    body {viewport {grid {background content {rules}}} vertical_gutter {vertical_scrollbar}}
    bottom {gutter {scrollbar} corner}
})]
pub struct TableGridSurface {
    #[child]
    pub root: DynChildren,
    #[child]
    pub(super) body: DynChildren,
    #[child]
    pub(super) viewport: DynChildren,
    #[child]
    pub(super) vertical_gutter: DynChildren,
    #[child]
    pub(super) vertical_scrollbar: ScrollBarY,
    #[child]
    pub(super) bottom: DynChildren,
    #[child]
    pub(super) gutter: DynChildren,
    #[child]
    pub(super) scrollbar: ScrollBarX,
    #[child]
    pub(super) corner: DynChildren,
    #[child]
    #[view_transform]
    pub grid: DynChildren,
    #[child]
    #[view_transform]
    pub content: DynChildren,
    #[child]
    background: CanvasView,
    #[child]
    #[overlay]
    rules: CanvasView,
}
#[doc(hidden)]
pub trait Surface: Widget + gfx_ui::layout::StyleExt {
    fn content(&self) -> &DynChildren;
    fn parts_mut(&mut self) -> (&mut DynChildren, &mut DynChildren);
    fn table_surface_mut(&mut self) -> Option<&mut TableGridSurface> {
        None
    }
    fn layers_mut(&mut self) -> Option<(&mut CanvasView, &mut CanvasView)> {
        None
    }
}
impl Surface for TableSurface {
    fn content(&self) -> &DynChildren {
        &self.content
    }
    fn parts_mut(&mut self) -> (&mut DynChildren, &mut DynChildren) {
        (&mut self.root, &mut self.content)
    }
}
impl Surface for TableGridSurface {
    fn content(&self) -> &DynChildren {
        &self.content
    }
    fn parts_mut(&mut self) -> (&mut DynChildren, &mut DynChildren) {
        (&mut self.root, &mut self.content)
    }
    fn table_surface_mut(&mut self) -> Option<&mut TableGridSurface> {
        Some(self)
    }
    fn layers_mut(&mut self) -> Option<(&mut CanvasView, &mut CanvasView)> {
        Some((&mut self.background, &mut self.rules))
    }
}
#[doc(hidden)]
pub trait Recipe: 'static {
    const KIND: Kind;
    type Surface: Surface;
}

struct HeadScope {
    value: StateCell<TableHeadScope>,
    bindings: Bindings,
}

#[derive(Clone, Copy, PartialEq)]
enum BlockProbe {
    UsedWidth,
    ExpandedWidth(f32),
}

#[derive(WidgetTrace)]
pub struct TablePart<R: Recipe> {
    #[widget_trace]
    pub inner: Box<R::Surface>,
    part: Part,
    selectors: Option<selectors::Part>,
    _source_children: Option<data::Provider>,
    head_scope: Option<HeadScope>,
    scope: StateCell<Scope>,
    inline_sizing: Option<Bindings>,
    block_sizing: Option<Bindings>,
    column_visibility: Option<Bindings>,
    column_background: Option<background::Source>,
    content_wrapping: Option<Bindings>,
    tracks_inline_intrinsics: bool,
    block_probe: Option<BlockProbe>,
    indefinite_child_block_basis: bool,
    mixed_inline_layout: Option<BlockInlineLayout>,
    hover: StateCell<bool>,
    table_flow: Option<Flow>,
    content_flow: Option<LayoutDirectionReading>,
    scroll: Option<Rc<super::scroll::Scroll>>,
    column_backgrounds: Option<background::Layer>,
    borders: Option<borders::Layer>,
    marker: PhantomData<R>,
}
fn build<R: Recipe>(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<TablePart<R>>> {
    let mut inner = R::Surface::build(ctx)?;
    let mut part = Part::new(ctx, inner.as_ref(), R::KIND)?;
    if R::KIND == Kind::Table || R::KIND.cell() {
        part.verify_layout_inputs(ctx)?;
    }
    let _source_children = (R::KIND.cell() || R::KIND == Kind::Row)
        .then(|| data::Provider::children_host(ctx, inner.content()))
        .transpose()?;
    let selectors = if R::KIND.cell() || R::KIND == Kind::Row {
        let mut selectors = selectors::Part::new(ctx, inner.as_ref(), R::KIND)?;
        if R::KIND.cell() {
            selectors.verify_layout_inputs(ctx)?;
        }
        Some(selectors)
    } else {
        None
    };
    let head_scope = if R::KIND == Kind::Head {
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Some(HeadScope {
            bindings,
            value: StateCell::default(),
        })
    } else {
        None
    };
    let hover = StateCell::new(false);
    if R::KIND == Kind::Row {
        let state = hover.clone();
        inner.parts_mut().0.on_hovered(ctx, move |_| {
            state.set_if_changed(true);
            Ok(())
        });
        let state = hover.clone();
        inner.parts_mut().0.on_hovered_out(ctx, move |_| {
            state.set_if_changed(false);
            Ok(())
        });
    }
    let (scroll, table_flow) = if let Some(surface) = inner.table_surface_mut() {
        (
            Some(super::scroll::Scroll::install(ctx, surface)?),
            Some(Flow::install(ctx, surface)?),
        )
    } else {
        (None, None)
    };
    let content_flow = if R::KIND.cell() || R::KIND == Kind::Caption {
        Some(use_layout_direction(ctx, inner.as_ref())?)
    } else {
        None
    };
    let (column_backgrounds, borders) = if let Some((background, rules)) = inner.layers_mut() {
        (
            Some(background::Layer::install(ctx, background)?),
            Some(borders::Layer::install(rules)),
        )
    } else {
        (None, None)
    };
    let inline_sizing = if R::KIND == Kind::Table || R::KIND.cell() || R::KIND.column() {
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Some(bindings)
    } else {
        None
    };
    let block_sizing = if R::KIND != Kind::Caption && !R::KIND.column() {
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Some(bindings)
    } else {
        None
    };
    Ok(Box::new(TablePart {
        inner,
        part,
        selectors,
        _source_children,
        head_scope,
        scope: StateCell::new(Scope::default()),
        inline_sizing,
        block_sizing,
        column_visibility: None,
        column_background: None,
        content_wrapping: None,
        tracks_inline_intrinsics: false,
        block_probe: None,
        indefinite_child_block_basis: false,
        mixed_inline_layout: None,
        hover,
        table_flow,
        content_flow,
        scroll,
        column_backgrounds,
        borders,
        marker: PhantomData,
    }))
}
fn before<R: Recipe>(
    v: &mut TablePart<R>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    if R::KIND.column() {
        let visible = v.inner.before_compute_layout(ctx, visible)?;
        // A track has no measured extent to change when it is hidden. Publish that
        // layout input directly so a cached column allocation cannot outlive it.
        let mut scope = v.scope.get_val();
        scope.column_hidden = !visible;
        v.scope.set_if_changed(scope);
        return Ok(visible);
    }
    if let Some(flow) = &v.table_flow {
        flow.prepare(ctx)?;
    }
    if let Some(flow) = &v.content_flow {
        flow.prepare(ctx)?;
    }
    v.part.prepare(ctx)?;
    if let Some(selectors) = &v.selectors {
        selectors.prepare(ctx)?;
    }
    if R::KIND.cell() {
        let facts = v.part.facts().get_val();
        let scope = v.scope.get_val();
        let mixed = (visible && facts.in_table && scope.mixed_flow).then_some(BlockInlineLayout {
            wrap: scope.content_wrapping,
            minimum_run_height: skin::TABLE_LINE_HEIGHT,
        });
        if mixed != v.mixed_inline_layout {
            ctx.set_block_inline_layout(v.inner.content(), mixed)?;
            v.mixed_inline_layout = mixed;
        }
        let block = visible && facts.resolve_content_block_percentages;
        let inline = visible && (block || scope.uses_allocated_inline_width(facts.in_table));
        let indefinite = visible && facts.in_table && scope.percentage_block_children && !block;
        if indefinite != v.indefinite_child_block_basis {
            ctx.set_indefinite_child_block_basis(v.inner.content(), indefinite)?;
            v.indefinite_child_block_basis = indefinite;
        }
        if inline != v.tracks_inline_intrinsics {
            ctx.track_intrinsic_inline_sizes(v.inner.content(), inline)?;
            v.tracks_inline_intrinsics = inline;
        }
        let probe = if visible {
            facts
                .expanded_width
                .map(|width| BlockProbe::ExpandedWidth((width - scope.inline_insets).max(0.0)))
                .or_else(|| block.then_some(BlockProbe::UsedWidth))
        } else {
            None
        };
        if probe != v.block_probe {
            if let Some(BlockProbe::ExpandedWidth(width)) = probe {
                ctx.track_intrinsic_block_size_at_width(v.inner.content(), width)?;
            } else {
                ctx.track_intrinsic_block_size(v.inner.content(), probe.is_some())?;
            }
            v.block_probe = probe;
        }
    }
    if R::KIND == Kind::Table {
        let facts = v.part.facts().get_val();
        let track = visible && facts.captioned && facts.column_collapse;
        if track != v.tracks_inline_intrinsics {
            // The grid's content query sees the authored caption dimensions and the inline
            // containment of each row group. Measuring a caption as the root would omit
            // its own specified width from the content-only query.
            ctx.track_intrinsic_inline_sizes(v.inner.content(), track)?;
            v.tracks_inline_intrinsics = track;
        }
    }
    let visible = v.inner.before_compute_layout(ctx, visible)?;
    if let Some(scroll) = &v.scroll {
        scroll.note_layout_dirty(visible && ctx.tree.is_dirty(v.id())?);
    }
    Ok(visible)
}
fn after<R: Recipe>(v: &mut TablePart<R>, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let previous_scope = v.scope.get_val();
    let mut scope = previous_scope;
    if R::KIND == Kind::Table {
        let node = ctx.tree.node(v.id())?;
        let viewport = ctx.tree.layout(v.scroll.as_ref().unwrap().viewport())?;
        scope.width = viewport.size.width;
        let grid = ctx.tree.node(v.inner.content().id())?;
        let facts = v.part.facts().get_val();
        scope.resolved_width = match (facts.captioned, facts.column_collapse) {
            (true, true) => grid
                .intrinsic_inline_sizes()
                .map_or(0.0, |sizes| sizes.min_content),
            (true, false) => grid.layout().size.width,
            (false, _) => 0.0,
        };
        // Only a definite viewport can resolve percentages on the grid. An
        // auto-sized viewport gets its height from the grid, not the reverse.
        let definite = node
            .ancestors()
            .map(|node| node.style().size.height.expand())
            .find(|size| !matches!(size, ExpandedDimension::Percent(_)))
            .is_some_and(|size| matches!(size, ExpandedDimension::Length(_)));
        scope.block_basis = definite.then(|| {
            (viewport.size.height
                - viewport.border.top
                - viewport.border.bottom
                - viewport.padding.top
                - viewport.padding.bottom)
                .max(0.0)
        });
        scope.direction = grid.style().direction;
    }
    if R::KIND.cell() {
        let content = ctx.tree.node(v.inner.content().id())?;
        let natural = content.layout();
        let cell = ctx.tree.layout(v.id())?;
        scope.inline_insets =
            cell.padding.left + cell.padding.right + cell.border.left + cell.border.right;
        let facts = v.part.facts().get_val();
        if facts.expanded_width.is_some() {
            // Taffy requires room for padding even in a zero-width box. Restore the
            // original insets only for the intrinsic contributions, not the view.
            let checkbox = v.selectors.as_ref().unwrap().facts().get_val().checkbox;
            scope.inline_insets += skin::cell_inline_padding(checkbox, None)
                .into_iter()
                .sum::<f32>()
                - skin::cell_inline_padding(checkbox, facts.width)
                    .into_iter()
                    .sum::<f32>();
        }
        let intrinsic = content.intrinsic_inline_sizes();
        scope.min_content = intrinsic
            .filter(|_| scope.content_wrapping)
            .map(|sizes| sizes.min_content + scope.inline_insets);
        scope.width =
            intrinsic.map_or(natural.size.width, |sizes| sizes.max_content) + scope.inline_insets;
        scope.height = content
            .intrinsic_block_size()
            .unwrap_or(natural.size.height)
            + cell.padding.top
            + cell.padding.bottom;
        scope.percentage_inline_children = false;
        scope.percentage_block_children = false;
        let mut children = 0;
        let mut block_children = 0;
        for id in content.child_ids() {
            let child = ctx.tree.node(id)?;
            let style = child.style();
            if !child.is_visible() || style.position.is_out_of_flow() {
                continue;
            }
            children += 1;
            block_children +=
                usize::from(matches!(style.display, Display::Block | Display::FlowRoot));
            scope.percentage_inline_children |=
                matches!(style.size.width.expand(), ExpandedDimension::Percent(_))
                    || matches!(
                        style.min_size.width.expand(),
                        ExpandedLengthPercentageAuto::Percent(_)
                    )
                    || matches!(
                        style.max_size.width.expand(),
                        ExpandedLengthPercentageAuto::Percent(_)
                    );
            scope.percentage_block_children |= child.has_block_size_percentage();
        }
        scope.block_flow = block_children != 0;
        scope.mixed_flow = scope.block_flow && block_children < children;
    }
    if R::KIND == Kind::Caption {
        scope.height = ctx.tree.layout(v.inner.content().id())?.size.height;
    }
    v.scope.set_if_changed(scope);
    let scroll_changed = if let Some(scroll) = &v.scroll {
        let root = ctx.tree.node(v.id())?;
        let surface = v.inner.table_surface_mut().unwrap();
        let table = ctx.tree.node(surface.content.id())?;
        let sample = super::scroll::Sample {
            outer: root.size(),
            client: ctx.tree.node(scroll.viewport())?.size(),
            document: (table.size().0, table.size().1.max(table.content_size().1)),
            rtl: root.style().direction == LayoutDirection::Rtl,
            classic: scroll.classic(),
        };
        root.is_visible() && scroll.finish(surface, sample, previous_scope == scope, ctx)?
    } else {
        false
    };
    if let Some(layer) = &mut v.column_backgrounds {
        layer.update(ctx.tree, v.inner.content().id(), &v.part)?;
    }
    if let Some(layer) = &mut v.borders {
        layer.update(ctx, v.inner.content(), &v.part)?;
    }
    Ok(scroll_changed)
}
fn hit<R: Recipe>(
    v: &TablePart<R>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(out, p, clip)
}
fn scene<R: Recipe>(v: &mut TablePart<R>, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<SceneInfo> {
    if let Some(scroll) = &v.scroll {
        let revision = v.part.layout_revision();
        let scene = scroll.scene(v.inner.as_mut(), ctx)?;
        scroll.note_document_changed(v.part.layout_revision() != revision);
        Ok(scene)
    } else {
        v.inner.after_compute_layout(ctx)
    }
}
native_alias!([<R:Recipe>] TablePart<R> => R::Surface,build:build,before:before,hit:hit,scene:scene,after:after);
impl<R: Recipe> TablePart<R> {
    fn bind_inline_sizing(
        &self,
        ctx: &BuildContext,
        sizing: VarCellArg<'_, TableInlineSizing>,
    ) -> gfx_ui::errors::Result<()> {
        self.bind_size(
            ctx,
            self.inline_sizing.as_ref().unwrap(),
            sizing,
            |scope, value| {
                scope.inline_sizing = value;
            },
        )
    }

    fn bind_size<T: Copy + 'static>(
        &self,
        ctx: &BuildContext,
        bindings: &Bindings,
        sizing: VarCellArg<'_, T>,
        update: impl Fn(&mut Scope, T) + 'static,
    ) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        bindings.clear();
        let scope = self.scope.clone();
        let apply = move |value| {
            let mut current = scope.get_val();
            update(&mut current, value);
            scope.set_if_changed(current);
        };
        match sizing {
            VarCellArg::Value(value) => apply(value),
            VarCellArg::State(source) => bindings.watch(source, apply),
        }
        Ok(())
    }

    pub fn handle(&self) -> DynChildrenHandle {
        self.inner.content().handle()
    }
    fn install(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        align: CellAlign,
        selected: Option<&StateCell<bool>>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        self.part.bindings.clear();
        self.part.bind_scope_source(&self.scope);
        if R::KIND.cell() || matches!(R::KIND, Kind::Row | Kind::Footer) {
            let scope = self.scope.clone();
            self.part.bindings.watch(&theme.tokens, move |tokens| {
                let mut current = scope.get_val();
                current.rule_color = Some(tokens.border);
                scope.set_if_changed(current);
            });
        }
        skin::install(
            ctx,
            self.inner.as_mut(),
            &self.part,
            theme,
            align,
            skin::Presentation {
                selected,
                hover: &self.hover,
                selectors: self.selectors.as_ref(),
                direction: self.content_flow.as_ref(),
                scope: &self.scope,
                head_scope: self.head_scope.as_ref().map(|scope| &scope.value),
            },
        )?;
        if let Some(scroll) = &self.scroll {
            scroll.bind_outline(self.inner.parts_mut().0, theme, &self.part.bindings);
        }
        Ok(())
    }
}
macro_rules! part {
    ($name:ident,$recipe:ident,$kind:ident,$surface:ty) => {
        #[doc(hidden)]
        pub struct $recipe;
        impl Recipe for $recipe {
            const KIND: Kind = Kind::$kind;
            type Surface = $surface;
        }
        pub type $name = TablePart<$recipe>;
    };
    ($name:ident,$recipe:ident,$kind:ident) => {
        part!($name, $recipe, $kind, TableSurface);
    };
}
part!(Table, RootRecipe, Table, TableGridSurface);
part!(TableHeader, HeaderRecipe, Header);
part!(TableBody, BodyRecipe, Body);
part!(TableFooter, FooterRecipe, Footer);
part!(TableCaption, CaptionRecipe, Caption);
part!(TableColumn, ColumnRecipe, Column);
part!(TableColumnGroup, ColumnGroupRecipe, ColumnGroup);
impl TablePart<RootRecipe> {
    /// Bind the scrollbar presentation without changing the current scroll position.
    pub fn set_scrollbar_mode<'a>(
        &self,
        ctx: &BuildContext,
        mode: impl Into<VarCellArg<'a, TableScrollbarMode>>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        self.scroll.as_ref().unwrap().bind_mode(mode.into());
        Ok(())
    }

    /// Set the inline sizing of the document grid inside its existing scroll viewport.
    pub fn set_inline_sizing<'a>(
        &self,
        ctx: &BuildContext,
        sizing: impl Into<VarCellArg<'a, TableInlineSizing>>,
    ) -> gfx_ui::errors::Result<()> {
        self.bind_inline_sizing(ctx, sizing.into())
    }

    /// Apply a fixed or live direction to the document table only, as `dir` on the source
    /// table element. Pass `None` to inherit again. The viewport keeps its own direction.
    pub fn set_grid_direction(
        &mut self,
        ctx: &mut BuildContext,
        direction: Option<VarCellArg<'_, LayoutDirection>>,
    ) -> gfx_ui::errors::Result<()> {
        self.table_flow
            .as_mut()
            .unwrap()
            .declare(ctx, self.inner.content(), direction)
    }
}
part!(TableRow, RowRecipe, Row);
part!(TableHead, HeadRecipe, Head);
part!(TableCell, CellRecipe, Cell);

impl TablePart<HeadRecipe> {
    /// Set a fixed or live author scope for this header. Auto resumes same-row inference.
    pub fn set_scope<'a>(
        &self,
        ctx: &BuildContext,
        scope: impl Into<VarCellArg<'a, TableHeadScope>>,
    ) -> gfx_ui::errors::Result<()> {
        self.part.validate(ctx)?;
        let target = self.head_scope.as_ref().unwrap();
        target.bindings.clear();
        let value = target.value.clone();
        match scope.into() {
            VarCellArg::Value(scope) => value.set_if_changed(scope),
            VarCellArg::State(source) => target.bindings.watch(source, move |scope| {
                value.set_if_changed(scope);
            }),
        }
        Ok(())
    }
}

macro_rules! block_sizing {
    ($($recipe:ident),*) => {$(
        impl TablePart<$recipe> {
            /// Set a fixed or live height declaration for the shared table layout.
            pub fn set_block_sizing<'a>(
                &self,
                ctx: &BuildContext,
                sizing: impl Into<VarCellArg<'a, TableBlockSizing>>,
            ) -> gfx_ui::errors::Result<()> {
                self.bind_size(ctx, self.block_sizing.as_ref().unwrap(), sizing.into(), |scope, value| {
                    scope.block_sizing = value;
                })
            }
        }
    )*};
}
block_sizing!(
    RootRecipe,
    HeaderRecipe,
    BodyRecipe,
    FooterRecipe,
    RowRecipe,
    HeadRecipe,
    CellRecipe
);
macro_rules! plain {($($recipe:ident),*)=>{$(impl TablePart<$recipe> {pub fn configure(&mut self,ctx:&mut BuildContext,theme:&Theme)->gfx_ui::errors::Result<()> {self.install(ctx,theme,CellAlign::Left,None)}})*};}
plain!(
    RootRecipe,
    HeaderRecipe,
    BodyRecipe,
    FooterRecipe,
    CaptionRecipe,
    ColumnRecipe,
    ColumnGroupRecipe
);

macro_rules! columns {
    ($($recipe:ident),*) => {$(
        impl TablePart<$recipe> {
            /// Bind visibility while preserving the declaration's allocation and logical index.
            pub fn set_column_visibility<'a>(
                &mut self,
                ctx: &mut BuildContext,
                visibility: impl Into<VarCellArg<'a, TableColumnVisibility>>,
            ) -> gfx_ui::errors::Result<()> {
                self.part.validate(ctx)?;
                if self.column_visibility.is_none() {
                    let bindings = Bindings::default();
                    bindings.attach(ctx, self.id())?;
                    self.column_visibility = Some(bindings);
                }
                self.bind_size(ctx, self.column_visibility.as_ref().unwrap(), visibility.into(), |scope, value| {
                    scope.column_visibility = value;
                })
            }

            /// Paint this declaration behind cells originating in its tracks.
            pub fn set_column_background<'a>(
                &mut self,
                ctx: &mut BuildContext,
                brush: impl Into<VarArg<'a, gfx_ui::Brush>>,
            ) -> gfx_ui::errors::Result<()> {
                self.part.validate(ctx)?;
                if self.column_background.is_none() {
                    self.column_background = Some(background::Source::new(ctx, self.inner.as_ref())?);
                }
                self.column_background.as_ref().unwrap().bind(brush.into());
                Ok(())
            }

            /// Declare this column's inline dimensions. A group's own sizing describes its
            /// implicit columns when it has no authored column children.
            pub fn set_inline_sizing<'a>(
                &self,
                ctx: &BuildContext,
                sizing: impl Into<VarCellArg<'a, TableInlineSizing>>,
            ) -> gfx_ui::errors::Result<()> {
                self.bind_inline_sizing(ctx, sizing.into())
            }

            /// Repeat the declaration for 1 to 1,000 contiguous columns. A group with explicit
            /// column children uses those children's spans instead of its own.
            pub fn set_span(&self, span: usize) {
                let mut scope = self.scope.get_val();
                scope.span = span.clamp(1, 1000);
                self.scope.set_if_changed(scope);
            }
        }
    )*};
}
columns!(ColumnRecipe, ColumnGroupRecipe);
impl TablePart<RowRecipe> {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &TableRowState,
    ) -> gfx_ui::errors::Result<()> {
        self.install(ctx, theme, CellAlign::Left, Some(&state.selected))
    }
}
macro_rules! cell {
    ($($recipe:ident),*) => {$(
        impl TablePart<$recipe> {
            /// Allow the content to wrap within the allocated column width.
            /// Individual text children still choose their native word or glyph break policy.
            pub fn set_content_wrapping<'a>(
                &mut self,
                ctx: &mut BuildContext,
                enabled: impl Into<VarCellArg<'a, bool>>,
            ) -> gfx_ui::errors::Result<()> {
                self.part.validate(ctx)?;
                if self.content_wrapping.is_none() {
                    let bindings = Bindings::default();
                    bindings.attach(ctx, self.id())?;
                    self.content_wrapping = Some(bindings);
                }
                self.bind_size(
                    ctx,
                    self.content_wrapping.as_ref().unwrap(),
                    enabled.into(),
                    |scope, value| scope.content_wrapping = value,
                )
            }

            /// Contribute an inline size constraint to every row that uses these columns.
            pub fn set_inline_sizing<'a>(
                &self,
                ctx: &BuildContext,
                sizing: impl Into<VarCellArg<'a, TableInlineSizing>>,
            ) -> gfx_ui::errors::Result<()> {
                self.bind_inline_sizing(ctx, sizing.into())
            }

            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                props: TableCellProps,
            ) -> gfx_ui::errors::Result<()> {
                self.part.validate(ctx)?;
                let mut scope = self.scope.get_val();
                scope.span = props.col_span.clamp(1, 1000);
                self.scope.set_if_changed(scope);
                self.install(ctx, theme, props.align, None)
            }

            /// Span this many rows in the current group. Zero extends to the group's last row.
            pub fn set_row_span(&self, span: usize) {
                let mut scope = self.scope.get_val();
                scope.row_span = span.min(65_534);
                self.scope.set_if_changed(scope);
            }
        }
    )*};
}
cell!(HeadRecipe, CellRecipe);
