use crate::bindings::Bindings;
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynChildrenHandle, Rect},
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, Overflow},
    },
    macros::component,
    prelude::*,
    var::StateCell,
};

/// Window-level painting/hit testing with unchanged real tree ownership.
#[component(hierarchy:root {surface {content}},initialize:initialize)]
pub struct DialogPortal<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    pub surface: Rect,
    #[child]
    pub content: W,
    #[default(StateCell::new((960.0,720.0)))]
    viewport: StateCell<(f32, f32)>,
    #[default(StateCell::new(Affine::IDENTITY))]
    placement: StateCell<Affine>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> DialogPortal<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.root
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(0.0))
            .height(px(0.0))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip);
        // The neutral owner's origin is stable; reading an already-translated surface would feed
        // the previous frame's translation back into placement on the next resize.
        self.surface
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .translate(&self.placement);
        self.content.width(pct(100.0)).height(pct(100.0));
        self.configure_viewport(None);
        let (viewport, placement) = (self.viewport.clone(), self.placement.clone());
        let owner = self.id();
        self.root.on_mounted(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?);
            if let Some((x, y)) = e.global_pos(owner) {
                placement.set_if_changed(Affine::translate((-f64::from(x), -f64::from(y))));
            }
            Ok(())
        });
        let viewport = self.viewport.clone();
        self.root.on_viewport_resize_before_layout(ctx, move |e| {
            viewport.set_if_changed(e.window_size()?);
            Ok(())
        });
        let placement = self.placement.clone();
        self.root.on_pos_update(ctx, move |e| {
            if let Some((x, y)) = e.global_pos(owner) {
                placement.set_if_changed(Affine::translate((-f64::from(x), -f64::from(y))));
            }
            Ok(())
        });
        Ok(())
    }
    /// Omit the source to follow the native window. Explicit logical extents support embedding and
    /// offscreen rendering; replacing/removing that source releases its old observers.
    pub fn configure_viewport(&mut self, source: Option<&StateCell<(f32, f32)>>) {
        self.bindings.clear();
        let viewport = source.cloned().unwrap_or_else(|| self.viewport.clone());
        let size = viewport.clone();
        self.surface
            .width(&self.bindings.cell([viewport.dependency()], move || {
                Dimension::length(size.get_val().0)
            }));
        self.surface
            .height(&self.bindings.cell([viewport.dependency()], move || {
                Dimension::length(viewport.get_val().1)
            }));
    }
    pub(crate) fn viewport_source(&self) -> StateCell<(f32, f32)> {
        self.viewport.clone()
    }
}
impl DialogPortal<DynChildren> {
    pub fn handle(&self) -> DynChildrenHandle {
        self.content.handle()
    }
}
