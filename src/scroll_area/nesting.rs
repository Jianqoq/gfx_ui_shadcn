//! Physical scrollport ancestry for requests driven by committed presentation geometry.
use super::{ScrollAreaContext, model::Model};
use crate::owner::on_native_retire;
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{GeometryHandle, Rect},
    ids::ElementId,
    layout::LayoutTree,
    lib::peniko::kurbo::Affine,
    var::StateCell,
};
use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
};

struct Source {
    context: Weak<Model>,
    geometry: GeometryHandle,
    user_scroll: StateCell<bool>,
}

#[derive(Clone)]
pub(crate) struct ScrollViewport {
    pub context: ScrollAreaContext,
    pub transform: Affine,
    pub inverse: Affine,
}

#[derive(Default)]
pub(crate) struct ScrollViewports(RefCell<HashMap<ElementId, Source>>);

impl ScrollViewports {
    pub fn window(ctx: &mut BuildContext) -> Weak<Self> {
        ctx.window_shared(Self::default)
    }

    pub(super) fn register(
        ctx: &mut BuildContext,
        viewport: &mut Rect,
        context: &ScrollAreaContext,
        user_scroll: &StateCell<bool>,
    ) -> anyhow::Result<()> {
        let registry = Self::window(ctx);
        let viewport_id = viewport.id();
        let geometry = viewport.geometry_handle(ctx)?;
        let live = registry.upgrade().expect("window owns its viewport index");
        on_native_retire(ctx, viewport, move || {
            if let Some(registry) = registry.upgrade() {
                registry.0.borrow_mut().remove(&viewport_id);
            }
        })?;
        live.0.borrow_mut().insert(
            viewport_id,
            Source {
                context: Rc::downgrade(&context.0),
                geometry,
                user_scroll: user_scroll.clone(),
            },
        );
        Ok(())
    }

    pub fn collect(
        &self,
        tree: &LayoutTree,
        start: ElementId,
        viewports: &mut Vec<ScrollViewport>,
    ) -> anyhow::Result<()> {
        viewports.clear();
        let entries = self.0.borrow();
        for node in tree.node(start)?.ancestors() {
            if let Some(source) = entries.get(&node.id())
                && source.user_scroll.get_val()
                && let Some(model) = source.context.upgrade()
                && let Some(geometry) = source.geometry.snapshot(tree)?
            {
                viewports.push(ScrollViewport {
                    context: ScrollAreaContext(model),
                    transform: geometry.transform,
                    inverse: geometry.transform.inverse(),
                });
            } else if node.id() == start {
                return Ok(());
            }
            // A portal can preserve logical ownership while entering a separate
            // physical viewport. Selection in it cannot scroll the background.
            if tree.is_window_layout_root(node.id()) {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        scroll_area::{ScrollArea, ScrollAreaProps},
        theme::Theme,
    };
    use gfx_ui::{layout::StyleExt, prelude::*, testing::with_build_context};

    #[test]
    fn scroll_chain_respects_visible_ancestors_and_independent_root() {
        with_build_context(|ctx| {
            let mut outer = ScrollArea::<ScrollArea<Rect>>::build(ctx).unwrap();
            let theme = Theme::default();
            outer.width(px(200.)).height(px(120.));
            outer
                .configure(ctx, &theme, ScrollAreaProps::default())
                .unwrap();
            let inner = outer.content_mut();
            inner.width(px(180.)).height(px(200.));
            inner.content_mut().height(px(500.));
            inner
                .configure(ctx, &theme, ScrollAreaProps::default())
                .unwrap();
            let viewport = inner.inner.viewport.id();
            let first = inner.context();
            let second = outer.context();
            let registry = ScrollViewports::window(ctx).upgrade().unwrap();
            let mut chain = Vec::new();
            let mut collect =
                |outer: &mut ScrollArea<ScrollArea<Rect>>, ctx: &mut BuildContext, len| {
                    crate::test_frames::idle(outer, ctx, (200., 120.)).unwrap();
                    registry.collect(ctx.tree, viewport, &mut chain).unwrap();
                    assert_eq!(chain.len(), len);
                    assert!(Rc::ptr_eq(&chain[0].context.0, &first.0));
                    if len == 2 {
                        assert!(Rc::ptr_eq(&chain[1].context.0, &second.0));
                    }
                };
            collect(outer.as_mut(), ctx, 2);
            let user_scroll = StateCell::new(false);
            outer.set_bare_viewport(&user_scroll);
            collect(outer.as_mut(), ctx, 1);
            user_scroll.set(true);
            collect(outer.as_mut(), ctx, 2);
            ctx.set_window_layout_root(outer.content().inner.root.as_ref(), true)
                .unwrap();
            collect(outer.as_mut(), ctx, 1);
        });
    }
}
