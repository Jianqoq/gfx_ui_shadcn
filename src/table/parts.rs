use super::{
    CellAlign, TableCellProps, TableRowState,
    context::{Kind, Part, Scope},
    selectors, skin,
};
use crate::{native_alias::native_alias, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
use std::marker::PhantomData;
#[doc(hidden)]
#[component(hierarchy:root {content rule})]
pub struct TableSurface {
    #[child]
    pub root: DynChildren,
    #[child]
    #[view_transform]
    pub content: DynChildren,
    #[child]
    pub rule: Rect,
}
#[doc(hidden)]
pub trait Recipe: 'static {
    const KIND: Kind;
}
#[derive(WidgetTrace)]
pub struct TablePart<R: Recipe> {
    #[widget_trace]
    pub inner: Box<TableSurface>,
    part: Part,
    selectors: Option<selectors::Part>,
    scope: StateCell<Scope>,
    hover: StateCell<bool>,
    scroll: Option<super::scroll::Scroll>,
    marker: PhantomData<R>,
}
fn build<R: Recipe>(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<TablePart<R>>> {
    let mut inner = TableSurface::build(ctx)?;
    let part = Part::new(ctx, inner.as_ref(), R::KIND)?;
    let selectors = if R::KIND.cell() || R::KIND == Kind::Row {
        let mut selectors = selectors::Part::new(ctx, inner.as_ref(), R::KIND)?;
        if R::KIND.cell() {
            selectors.verify_layout_inputs(ctx)?;
        }
        Some(selectors)
    } else {
        None
    };
    let hover = StateCell::new(false);
    if R::KIND == Kind::Row {
        let state = hover.clone();
        inner.root.on_hovered(ctx, move |_| {
            state.set_if_changed(true);
            Ok(())
        });
        let state = hover.clone();
        inner.root.on_hovered_out(ctx, move |_| {
            state.set_if_changed(false);
            Ok(())
        });
    }
    let scroll = if R::KIND == Kind::Table {
        Some(super::scroll::Scroll::install(ctx, &mut inner)?)
    } else {
        None
    };
    Ok(Box::new(TablePart {
        inner,
        part,
        selectors,
        scope: StateCell::new(Scope::default()),
        hover,
        scroll,
        marker: PhantomData,
    }))
}
fn before<R: Recipe>(
    v: &mut TablePart<R>,
    ctx: &mut BuildContext,
    visible: bool,
) -> gfx_ui::errors::Result<bool> {
    v.part.prepare(ctx)?;
    if let Some(selectors) = &v.selectors {
        selectors.prepare(ctx)?;
    }
    v.inner.before_compute_layout(ctx, visible)
}
fn after<R: Recipe>(v: &mut TablePart<R>, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
    let mut scope = v.scope.get_val();
    if R::KIND == Kind::Table {
        scope.width = ctx.tree.layout(v.id())?.size.width;
    }
    if R::KIND.cell() {
        let natural = ctx.tree.layout(v.inner.content.id())?;
        let cell = ctx.tree.layout(v.id())?;
        scope.width = natural.size.width + cell.padding.left + cell.padding.right;
        scope.height = natural.size.height + cell.padding.top + cell.padding.bottom;
    }
    if R::KIND == Kind::Caption {
        scope.height = ctx.tree.layout(v.inner.content.id())?.size.height;
    }
    v.scope.set_if_changed(scope);
    if let Some(scroll) = &v.scroll {
        scroll.metrics(
            scope.width,
            ctx.tree.layout(v.inner.content.id())?.size.width,
        );
    }
    Ok(false)
}
fn hit<R: Recipe>(
    v: &TablePart<R>,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    v.inner.hit_test(out, p, clip)
}
native_alias!([<R:Recipe>] TablePart<R> => TableSurface,build:build,before:before,hit:hit,after:after);
impl<R: Recipe> TablePart<R> {
    pub fn handle(&self) -> DynChildrenHandle {
        self.inner.content.handle()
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
        skin::install(
            ctx,
            &mut self.inner,
            &self.part,
            theme,
            align,
            skin::Presentation {
                selected,
                hover: &self.hover,
                selectors: self.selectors.as_ref(),
            },
        )
    }
}
macro_rules! part {
    ($name:ident,$recipe:ident,$kind:ident) => {
        #[doc(hidden)]
        pub struct $recipe;
        impl Recipe for $recipe {
            const KIND: Kind = Kind::$kind;
        }
        pub type $name = TablePart<$recipe>;
    };
}
part!(Table, RootRecipe, Table);
part!(TableHeader, HeaderRecipe, Header);
part!(TableBody, BodyRecipe, Body);
part!(TableFooter, FooterRecipe, Footer);
part!(TableCaption, CaptionRecipe, Caption);
part!(TableRow, RowRecipe, Row);
part!(TableHead, HeadRecipe, Head);
part!(TableCell, CellRecipe, Cell);
macro_rules! plain {($($recipe:ident),*)=>{$(impl TablePart<$recipe> {pub fn configure(&mut self,ctx:&mut BuildContext,theme:&Theme)->gfx_ui::errors::Result<()> {self.install(ctx,theme,CellAlign::Left,None)}})*};}
plain!(
    RootRecipe,
    HeaderRecipe,
    BodyRecipe,
    FooterRecipe,
    CaptionRecipe
);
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
