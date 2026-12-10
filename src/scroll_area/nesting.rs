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
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::{Rc, Weak},
};

struct Source {
    context: Weak<Model>,
    geometry: GeometryHandle,
    user_scroll: StateCell<bool>,
}

#[derive(Clone)]
pub(crate) struct TouchViewport {
    context: Weak<Model>,
    user_scroll: StateCell<bool>,
}

impl TouchViewport {
    pub(crate) fn context(&self) -> Option<ScrollAreaContext> {
        if self.user_scroll.get_val() {
            self.context.upgrade().map(ScrollAreaContext)
        } else {
            None
        }
    }
}

#[derive(Clone)]
pub(crate) struct ScrollViewport {
    pub context: ScrollAreaContext,
    pub transform: Affine,
    pub inverse: Affine,
}

#[derive(Default)]
pub(crate) struct ScrollViewports {
    sources: RefCell<HashMap<ElementId, Source>>,
    touch_barriers: RefCell<HashSet<ElementId>>,
    touch_pan: Cell<Option<ElementId>>,
    drawer_swipe: Cell<Option<ElementId>>,
    touch_fling: RefCell<Weak<Model>>,
}

impl ScrollViewports {
    pub fn window(ctx: &mut BuildContext) -> Weak<Self> {
        ctx.window_shared(Self::default)
    }

    pub(super) fn begin_touch_pan(&self, owner: ElementId) {
        self.touch_pan.set(Some(owner));
    }

    pub(super) fn end_touch_pan(&self, owner: ElementId) {
        if self.touch_pan.get() == Some(owner) {
            self.touch_pan.set(None);
        }
    }

    pub(crate) fn begin_drawer_swipe(&self, owner: ElementId) {
        self.drawer_swipe.set(Some(owner));
    }

    pub(crate) fn end_drawer_swipe(&self, owner: ElementId) {
        if self.drawer_swipe.get() == Some(owner) {
            self.drawer_swipe.set(None);
        }
    }

    pub(super) fn drawer_owns_touch(&self) -> bool {
        self.drawer_swipe.get().is_some()
    }

    pub(crate) fn touch_pan_in_progress(&self) -> bool {
        self.touch_pan.get().is_some()
    }

    /// Like Chromium's default wheel gesture, viewport scrolling waits for the
    /// window's touchscreen scroll to end. Explicit wheel handlers still get the input.
    pub(super) fn touchscreen_scrolling(&self) -> bool {
        self.touch_pan_in_progress()
            || self
                .touch_fling
                .borrow()
                .upgrade()
                .is_some_and(|model| ScrollAreaContext(model).viewport_motion().fling_active())
    }

    pub(super) fn start_touch_fling(
        &self,
        context: &ScrollAreaContext,
        origin: [f64; 2],
        velocity: [f64; 2],
        window: Option<(f32, f32)>,
    ) -> anyhow::Result<()> {
        if context
            .viewport_motion()
            .fling(context, origin, velocity, window)?
        {
            self.touch_fling.replace(Rc::downgrade(&context.0));
        }
        Ok(())
    }

    /// Any new contact in the window can stop inertia before hit ancestry selects a pan.
    /// The weak slot never retains the viewport and is consumed once across all observers.
    pub(super) fn interrupt_touch_fling(&self) -> bool {
        self.touch_fling
            .take()
            .upgrade()
            .is_some_and(|model| ScrollAreaContext(model).viewport_motion().cancel_fling())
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
                let retired = registry.sources.borrow_mut().remove(&viewport_id);
                registry.end_touch_pan(viewport_id);
                if retired
                    .is_some_and(|source| registry.touch_fling.borrow().ptr_eq(&source.context))
                {
                    registry.touch_fling.take();
                }
            }
        })?;
        live.sources.borrow_mut().insert(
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
        let entries = self.sources.borrow();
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

    /// The source ScrollBar uses touch-action:none. A contact on a rail bypasses viewport pan.
    pub(super) fn block_touch_pan(
        ctx: &mut BuildContext,
        track: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        let registry = Self::window(ctx);
        let track_id = track.id();
        registry
            .upgrade()
            .expect("window owns its viewport index")
            .touch_barriers
            .borrow_mut()
            .insert(track_id);
        on_native_retire(ctx, track, move || {
            if let Some(registry) = registry.upgrade() {
                registry.touch_barriers.borrow_mut().remove(&track_id);
            }
        })
    }

    pub(super) fn touch_route(
        &self,
        owner: ElementId,
        path: impl Iterator<Item = ElementId>,
    ) -> Option<Vec<TouchViewport>> {
        let sources = self.sources.borrow();
        let barriers = self.touch_barriers.borrow();
        let mut route = Vec::new();
        for id in path {
            if barriers.contains(&id) {
                return None;
            }
            if let Some(source) = sources
                .get(&id)
                .filter(|source| source.user_scroll.get_val())
            {
                if route.is_empty() && id != owner {
                    return None;
                }
                route.push(TouchViewport {
                    context: source.context.clone(),
                    user_scroll: source.user_scroll.clone(),
                });
            }
        }
        (!route.is_empty()).then_some(route)
    }

    /// Find the nearest user-scrollable viewport on each axis, before the Drawer boundary.
    /// The original physical hit route excludes the background behind independent portals.
    pub(crate) fn touch_viewports_within(
        &self,
        boundary: ElementId,
        path: impl Iterator<Item = ElementId>,
    ) -> [Option<TouchViewport>; 2] {
        let sources = self.sources.borrow();
        let mut axes = [None, None];
        for id in path.take_while(|&id| id != boundary) {
            let Some(source) = sources
                .get(&id)
                .filter(|source| source.user_scroll.get_val())
            else {
                continue;
            };
            let Some(snapshot) = source
                .context
                .upgrade()
                .and_then(|model| ScrollAreaContext(model).snapshot().ok())
            else {
                continue;
            };
            let (horizontal, vertical) = snapshot.has_overflow();
            for (axis, overflows) in axes.iter_mut().zip([horizontal, vertical]) {
                if axis.is_none() && overflows {
                    *axis = Some(TouchViewport {
                        context: source.context.clone(),
                        user_scroll: source.user_scroll.clone(),
                    });
                }
            }
            if axes.iter().all(Option::is_some) {
                break;
            }
        }
        axes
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
    fn a_window_consumes_only_its_active_fling_on_the_first_contact_notification() {
        with_build_context(|ctx| {
            let area = ScrollArea::<Rect>::build(ctx).unwrap();
            let scroll = area.context();
            let registry = ScrollViewports::window(ctx).upgrade().unwrap();
            let other_window = ScrollViewports::default();
            scroll.measure((200., 100.), (200., 300.)).unwrap();

            registry
                .start_touch_fling(&scroll, [0., 0.], [1000., 0.], None)
                .unwrap();
            assert!(!registry.interrupt_touch_fling());

            registry
                .start_touch_fling(&scroll, [0., 0.], [0., 1000.], None)
                .unwrap();
            assert!(!other_window.interrupt_touch_fling());
            assert!(registry.interrupt_touch_fling());
            assert!(!registry.interrupt_touch_fling());
            assert_eq!(scroll.snapshot().unwrap().offset, (0., 0.));

            registry
                .start_touch_fling(&scroll, [0., 0.], [0., 1000.], None)
                .unwrap();
            scroll.viewport_motion().cancel();
            assert!(!registry.interrupt_touch_fling());
        });
    }

    #[test]
    fn wheel_default_tracks_the_window_pan_and_live_fling_without_consuming_them() {
        with_build_context(|ctx| {
            let area = ScrollArea::<Rect>::build(ctx).unwrap();
            let scroll = area.context();
            let viewport = area.inner.viewport.id();
            let root = area.inner.root.id();
            let registry = ScrollViewports::window(ctx).upgrade().unwrap();
            scroll.measure((200., 100.), (200., 500.)).unwrap();

            assert!(!registry.touchscreen_scrolling());
            registry.begin_touch_pan(viewport);
            registry.end_touch_pan(root);
            assert!(registry.touchscreen_scrolling());
            registry.end_touch_pan(viewport);
            assert!(!registry.touchscreen_scrolling());

            registry
                .start_touch_fling(&scroll, [0., 0.], [0., 1000.], None)
                .unwrap();
            assert!(!ScrollViewports::default().touchscreen_scrolling());
            assert!(registry.touchscreen_scrolling());
            assert!(registry.touchscreen_scrolling());
            assert!(registry.interrupt_touch_fling());
            assert!(!registry.touchscreen_scrolling());

            registry
                .start_touch_fling(&scroll, [0., 0.], [0., 1000.], None)
                .unwrap();
            assert!(registry.touchscreen_scrolling());
            ctx.remove(viewport).unwrap();
            assert!(!registry.touchscreen_scrolling());
        });
    }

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
