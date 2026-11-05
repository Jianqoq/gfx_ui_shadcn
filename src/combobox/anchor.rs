//! A native ref observes committed geometry without retaining the source widget or window.
use super::AnchorRect;
use crate::bindings::Bindings;
use gfx_ui::{
    build::{BuildContext, FrameCallbackTrigger, Widget},
    elements::GeometryHandle,
    ids::ElementId,
    layout::{LayoutTree, LayoutTreeScope, StyleExt},
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[derive(Clone)]
enum Source {
    Element(GeometryHandle),
    Virtual(StateCell<Option<AnchorRect>>),
}
struct Request {
    scope: LayoutTreeScope,
    id: ElementId,
    trigger: FrameCallbackTrigger,
}
struct Inner {
    source: RefCell<Option<Source>>,
    bounds: StateCell<Option<AnchorRect>>,
    sequence: Cell<u64>,
    committed: Cell<u64>,
    requested: RefCell<Option<Request>>,
    bindings: Bindings,
}
impl Drop for Inner {
    fn drop(&mut self) {
        self.bindings.clear();
    }
}
#[derive(Clone)]
pub struct ComboboxAnchor(Rc<Inner>);
impl Default for ComboboxAnchor {
    fn default() -> Self {
        Self(Rc::new(Inner {
            source: RefCell::new(None),
            bounds: StateCell::new(None),
            sequence: Cell::new(0),
            committed: Cell::new(0),
            requested: RefCell::new(None),
            bindings: Bindings::default(),
        }))
    }
}
/// Equivalent to the source ref hook. Bind the native root during construction/attachment.
pub fn use_combobox_anchor() -> ComboboxAnchor {
    ComboboxAnchor::default()
}
impl ComboboxAnchor {
    /// Explicit virtual rects remain reactive. Switching to an element stops this old source.
    pub fn from_rect(source: &StateCell<Option<AnchorRect>>) -> Self {
        let anchor = Self::default();
        anchor
            .0
            .source
            .replace(Some(Source::Virtual(source.clone())));
        anchor.0.bounds.set(source.get_val());
        let weak = Rc::downgrade(&anchor.0);
        let watcher = source.watch(move |value| {
            if let Some(inner) = weak.upgrade().filter(|i| i.committed.get() == 0) {
                inner.bounds.set_if_changed(value);
            }
        });
        anchor.0.bindings.on_retire(move || drop(watcher));
        anchor
    }
    pub fn bind<W: Widget + StyleExt>(
        &self,
        ctx: &mut BuildContext,
        root: &mut W,
    ) -> gfx_ui::errors::Result<()> {
        // Registering the weak reader validates actual scene identity, including colliding IDs.
        let geometry = root.geometry_handle(ctx)?;
        if self.0.requested.borrow().as_ref().is_some_and(|r| {
            r.scope == *ctx.tree.scope() && r.id == root.id() && r.trigger.is_alive()
        }) {
            return Ok(());
        }
        let sequence = self
            .0
            .sequence
            .get()
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("anchor binding generation exhausted"))?;
        self.0.sequence.set(sequence);
        let weak = Rc::downgrade(&self.0);
        // Candidate factories may fail. Publish attachment only on a real frame after commit;
        // owner rollback cancels this callback. A failed newer candidate cannot steal the ref.
        let trigger = ctx.frame_callback(root.id(), move || {
            if let Some(inner) = weak.upgrade().filter(|i| sequence >= i.committed.get()) {
                inner.committed.set(sequence);
                inner.bindings.clear();
                inner
                    .source
                    .replace(Some(Source::Element(geometry.clone())));
                inner.bounds.set_if_changed(None);
            }
            Ok(())
        })?;
        trigger.request();
        self.0.requested.replace(Some(Request {
            scope: ctx.tree.scope().clone(),
            id: root.id(),
            trigger,
        }));
        Ok(())
    }
    pub fn snapshot(&self, tree: &LayoutTree) -> anyhow::Result<Option<AnchorRect>> {
        let source = self.0.source.borrow().clone();
        let bounds = match source {
            Some(Source::Virtual(value)) => value.get_val(),
            Some(Source::Element(source)) => source.snapshot(tree)?.map(|g| {
                let b = g.transform.transform_rect_bbox(g.border_box);
                AnchorRect {
                    x: b.x0,
                    y: b.y0,
                    width: b.width(),
                    height: b.height(),
                }
            }),
            None => None,
        };
        if let Some(b) = bounds {
            anyhow::ensure!(
                b.x.is_finite()
                    && b.y.is_finite()
                    && b.width.is_finite()
                    && b.height.is_finite()
                    && b.width >= 0.
                    && b.height >= 0.,
                "anchor bounds must be finite and nonnegative"
            );
        }
        Ok(bounds)
    }
    pub(crate) fn source(&self) -> StateCell<Option<AnchorRect>> {
        self.0.bounds.clone()
    }
    pub(crate) fn refresh(&self, tree: &LayoutTree) -> anyhow::Result<bool> {
        let bounds = self.snapshot(tree)?;
        let changed = self.0.bounds.get_val() != bounds;
        self.0.bounds.set_if_changed(bounds);
        Ok(changed)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use gfx_ui::{elements::Rect, testing::with_build_context};
    #[test]
    fn virtual_bounds_are_reactive_and_invalid_input_is_an_error() {
        with_build_context(|ctx| {
            let source = StateCell::new(Some(AnchorRect {
                x: 1.,
                y: 2.,
                width: 80.,
                height: 24.,
            }));
            let anchor = ComboboxAnchor::from_rect(&source);
            assert_eq!(anchor.snapshot(ctx.tree).unwrap(), source.get_val());
            source.set(Some(AnchorRect {
                x: 4.,
                y: 5.,
                width: 120.,
                height: 28.,
            }));
            assert_eq!(anchor.source().get_val(), source.get_val());
            source.set(Some(AnchorRect {
                x: f64::NAN,
                y: 0.,
                width: 1.,
                height: 1.,
            }));
            assert!(anchor.snapshot(ctx.tree).is_err());
        });
    }
    #[test]
    fn rejected_foreign_binding_preserves_the_original_virtual_source() {
        with_build_context(|ctx| {
            let _local = Rect::build(ctx).unwrap();
            let source = StateCell::new(Some(AnchorRect {
                x: 1.,
                y: 2.,
                width: 80.,
                height: 24.,
            }));
            let anchor = ComboboxAnchor::from_rect(&source);
            with_build_context(|other| {
                let mut foreign = Rect::build(other).unwrap();
                assert!(anchor.bind(ctx, foreign.as_mut()).is_err());
            });
            assert_eq!(anchor.snapshot(ctx.tree).unwrap(), source.get_val());
        });
    }
    #[test]
    fn rejected_candidate_attachment_does_not_steal_or_disconnect_a_live_virtual_ref() {
        use gfx_ui::{elements::DynChildren, prelude::*};
        with_build_context(|ctx| {
            let mut host = DynChildren::build(ctx).unwrap();
            host.width(px(400.)).height(px(200.));
            let source = StateCell::new(Some(AnchorRect {
                x: 1.,
                y: 2.,
                width: 80.,
                height: 24.,
            }));
            let anchor = ComboboxAnchor::from_rect(&source);
            let next = anchor.clone();
            let (_, ticket) = host
                .handle()
                .push_with::<Rect, _>(move |candidate, ctx| {
                    next.bind(ctx, candidate.as_mut())?;
                    Err(anyhow::anyhow!("rejected anchor candidate").into())
                })
                .unwrap();
            let error = crate::test_frames::idle(host.as_mut(), ctx, (400., 200.)).unwrap_err();
            assert!(error.to_string().contains("rejected anchor candidate"));
            crate::test_frames::idle(host.as_mut(), ctx, (400., 200.)).unwrap();
            assert!(matches!(
                ticket.outcome(),
                gfx_ui::elements::DynMutationOutcome::Rejected { .. }
            ));
            source.set(Some(AnchorRect {
                x: 3.,
                y: 4.,
                width: 120.,
                height: 32.,
            }));
            assert_eq!(anchor.snapshot(ctx.tree).unwrap(), source.get_val());
            assert_eq!(anchor.source().get_val(), source.get_val());
            assert!(
                !anchor
                    .0
                    .requested
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .trigger
                    .is_alive()
            );
        });
    }
}
