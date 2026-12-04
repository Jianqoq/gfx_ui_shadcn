//! An owned native child placed by the paragraph's prepared inline geometry.
use gfx_ui::{
    build::{
        BuildContext, FrameWidget, Recording, RenderCtx, Widget, WidgetTrace as Trace,
        WidgetTraceField, WidgetTraceMutVisitor, WidgetTraceStructure, WidgetTraceTarget,
    },
    elements::{Rect, Text},
    errors::{Result, TeardownErrors},
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    lib::peniko::kurbo::Affine,
    prelude::{absolute, px},
    scene::scene_ctx::SceneCtx,
    text::{TextInlineObject, TextInlinePlacement},
};

type Setup = Box<dyn for<'ctx> FnOnce(&mut BuildContext<'ctx>) -> Result<OwnedChild>>;
type Baseline<W> = for<'a> fn(&'a W) -> Option<&'a Text>;

/// A real native control assigned to a matching InlineNode::Widget key.
pub struct InlineWidget {
    pub(super) key: String,
    setup: Setup,
}

impl InlineWidget {
    /// Build a native widget with the default bottom-edge baseline for an atomic box.
    pub fn new<W, F>(key: impl Into<String>, setup: F) -> Self
    where
        W: FrameWidget + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> Result<()> + 'static,
    {
        Self::with_text_baseline(key, setup, |_| None)
    }

    /// Export the first prepared row of a descendant Text as the widget's baseline.
    pub fn with_text_baseline<W, F>(key: impl Into<String>, setup: F, baseline: Baseline<W>) -> Self
    where
        W: FrameWidget + 'static,
        F: for<'a> FnOnce(&mut Box<W>, &mut BuildContext<'a>) -> Result<()> + 'static,
    {
        Self {
            key: key.into(),
            setup: Box::new(move |ctx| {
                let mut widget = W::build(ctx)?;
                setup(&mut widget, ctx)?;
                Ok(OwnedChild(Box::new(NativeChild { widget, baseline })))
            }),
        }
    }
}

pub(super) struct WidgetHost {
    root: Box<Rect>,
    child: OwnedChild,
    metadata: usize,
    metrics: Option<TextInlineObject>,
    placed: bool,
}

impl WidgetTraceField for WidgetHost {
    fn collect_widget_trace_field(&self, traces: &mut Vec<Trace>, parent: &str) {
        self.root.collect_widget_trace_field(traces, parent);
        self.child
            .collect_widget_trace_field(traces, &format!("{parent}.control"));
    }

    fn collect_widget_trace_structure(&self, structure: &mut WidgetTraceStructure) {
        self.root.collect_widget_trace_structure(structure);
        self.child.collect_widget_trace_structure(structure);
    }

    fn visit_widget_trace_field_mut<V: WidgetTraceMutVisitor>(&mut self, visitor: &mut V) {
        self.root.visit_widget_trace_field_mut(visitor);
        if !visitor.is_complete() {
            self.child.visit_widget_trace_field_mut(visitor);
        }
    }
}

impl WidgetHost {
    pub(super) fn mount(
        ctx: &mut BuildContext,
        parent: gfx_ui::ids::ElementId,
        metadata: usize,
        widget: InlineWidget,
    ) -> Result<Self> {
        let mut root = Rect::build(ctx)?;
        root.position(absolute())
            .inset_left(px(0.))
            .inset_top(px(0.));
        let child = (widget.setup)(ctx)?;
        ctx.add_child(root.id(), child.0.id())?;
        ctx.add_child(parent, root.id())?;
        Ok(Self {
            root,
            child,
            metadata,
            metrics: None,
            placed: true,
        })
    }

    pub(super) fn metadata(&self) -> usize {
        self.metadata
    }

    pub(super) fn metrics(&self) -> Option<TextInlineObject> {
        self.metrics
    }

    pub(super) fn prepare(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<()> {
        let visible = self
            .root
            .before_compute_layout(ctx, visible && self.placed)?;
        self.child.0.prepare(ctx, visible)
    }

    pub(super) fn place(
        &mut self,
        ctx: &mut SceneCtx,
        placement: Option<TextInlinePlacement>,
        content_to_window: Affine,
    ) -> Result<bool> {
        let visible = self.metrics.is_none() || placement.is_some();
        let changed_visibility = self.placed != visible;
        self.placed = visible;
        let origin = ctx.tree.node(self.root.id())?.location_in_parent();
        let (x, y) = placement.map_or((0.0, 0.0), |value| (value.bounds.0, value.bounds.1));
        let projection = content_to_window
            * Affine::translate((f64::from(x - origin.x), f64::from(y - origin.y)));
        let mut projected = ctx.projected_child_ctx(projection);
        let info = self.root.after_compute_layout(&mut projected)?;
        let mut child_ctx = projected.layout_child_ctx(self.child.0.id(), (info.x, info.y));
        let baseline = self.child.0.layout(&mut child_ctx)?;
        if !self.root.is_visible() {
            return Ok(changed_visibility);
        }
        let (width, height) = self.root.get_size();
        let baseline = baseline.map_or(height, |y| y - info.y).clamp(0.0, height);
        let metrics = TextInlineObject::new(self.metadata, width, height, baseline)?;
        let changed = self.metrics != Some(metrics);
        self.metrics = Some(metrics);
        Ok(changed || changed_visibility)
    }

    pub(super) fn render(&mut self, ctx: &mut RenderCtx) -> Recording {
        if self.placed {
            self.child.0.render(ctx)?;
        }
        Recording::Continue(())
    }

    pub(super) fn render_portals(&mut self, ctx: &mut RenderCtx) -> Recording {
        if self.placed {
            self.child.0.render_portals(ctx)?;
        }
        Recording::Continue(())
    }

    pub(super) fn hit_test(
        &self,
        result: &mut BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> Result<bool> {
        if self.placed {
            self.child.0.hit_test(result, point, clip)
        } else {
            Ok(false)
        }
    }

    pub(super) fn hit_test_portals(
        &self,
        result: &mut BoxHitTestResult,
        point: (f32, f32),
    ) -> Result<bool> {
        if self.placed {
            self.child.0.hit_test_portals(result, point)
        } else {
            Ok(false)
        }
    }

    pub(super) fn retire(&mut self, ctx: &mut BuildContext, phase: Retirement) -> Result<()> {
        let mut errors = TeardownErrors::default();
        errors.record(self.child.0.retire(ctx, phase));
        errors.record(phase.run(self.root.as_mut(), ctx));
        errors.finish()
    }
}

#[derive(Clone, Copy)]
pub(super) enum Retirement {
    Widget,
    Events,
    Animations,
}

impl Retirement {
    fn run(self, widget: &mut impl Widget, ctx: &mut BuildContext) -> Result<()> {
        match self {
            Self::Widget => widget.drop_widget(ctx),
            Self::Events => widget.drop_events(ctx),
            Self::Animations => widget.drop_animations(ctx),
        }
    }
}

struct NativeChild<W> {
    widget: Box<W>,
    baseline: Baseline<W>,
}

trait Child {
    fn id(&self) -> gfx_ui::ids::ElementId;
    fn prepare(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<()>;
    fn layout(&mut self, ctx: &mut SceneCtx) -> Result<Option<f32>>;
    fn render(&mut self, ctx: &mut RenderCtx) -> Recording;
    fn render_portals(&mut self, ctx: &mut RenderCtx) -> Recording;
    fn hit_test(
        &self,
        r: &mut BoxHitTestResult,
        p: (f32, f32),
        c: Option<&ClipRegion>,
    ) -> Result<bool>;
    fn hit_test_portals(&self, r: &mut BoxHitTestResult, p: (f32, f32)) -> Result<bool>;
    fn retire(&mut self, ctx: &mut BuildContext, phase: Retirement) -> Result<()>;
    fn trace(&self, traces: &mut Vec<Trace>, parent: &str);
    fn structure(&self, structure: &mut WidgetTraceStructure);
    fn visit(&mut self, visitor: &mut dyn TraceSink);
}

impl<W: FrameWidget> Child for NativeChild<W> {
    fn id(&self) -> gfx_ui::ids::ElementId {
        self.widget.id()
    }

    fn prepare(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<()> {
        self.widget.before_compute_layout(ctx, visible).map(|_| ())
    }

    fn layout(&mut self, ctx: &mut SceneCtx) -> Result<Option<f32>> {
        self.widget.after_compute_layout(ctx)?;
        let Some(label) = (self.baseline)(self.widget.as_ref()) else {
            return Ok(None);
        };
        let Some(baseline) = label
            .with_prepared_layout(|layout| layout.runs().next().map(|row| row.line_y))
            .flatten()
        else {
            return Ok(None);
        };
        let taffy = ctx.tree.layout(label.id())?;
        Ok(Some(
            label.get_base().get_child_origin().1 + taffy.padding.top + taffy.border.top + baseline,
        ))
    }

    fn render(&mut self, ctx: &mut RenderCtx) -> Recording {
        ctx.render_widget(self.widget.as_mut())
    }

    fn render_portals(&mut self, ctx: &mut RenderCtx) -> Recording {
        if W::HAS_PORTALS {
            ctx.render_widget_portals(self.widget.as_mut())?;
        }
        Recording::Continue(())
    }

    fn hit_test(
        &self,
        r: &mut BoxHitTestResult,
        p: (f32, f32),
        c: Option<&ClipRegion>,
    ) -> Result<bool> {
        self.widget.hit_test(r, p, c)
    }

    fn hit_test_portals(&self, r: &mut BoxHitTestResult, p: (f32, f32)) -> Result<bool> {
        if W::HAS_PORTALS {
            self.widget.hit_test_portals(r, p)
        } else {
            Ok(false)
        }
    }

    fn retire(&mut self, ctx: &mut BuildContext, phase: Retirement) -> Result<()> {
        phase.run(self.widget.as_mut(), ctx)
    }

    fn trace(&self, traces: &mut Vec<Trace>, parent: &str) {
        self.widget.collect_widget_trace_into(traces, parent);
    }

    fn structure(&self, structure: &mut WidgetTraceStructure) {
        structure.record_widget(self.widget.id());
        self.widget.collect_widget_trace_structure(structure);
    }

    fn visit(&mut self, visitor: &mut dyn TraceSink) {
        self.widget
            .visit_widget_trace_mut(&mut TraceBridge(visitor));
    }
}

struct OwnedChild(Box<dyn Child>);

impl WidgetTraceField for OwnedChild {
    fn collect_widget_trace_field(&self, traces: &mut Vec<Trace>, parent: &str) {
        self.0.trace(traces, parent);
    }

    fn collect_widget_trace_structure(&self, structure: &mut WidgetTraceStructure) {
        self.0.structure(structure);
    }

    fn visit_widget_trace_field_mut<V: WidgetTraceMutVisitor>(&mut self, visitor: &mut V) {
        self.0.visit(&mut TraceBridge(visitor));
    }
}

trait TraceSink {
    fn visit(&mut self, widget: &mut dyn WidgetTraceTarget) -> bool;
    fn complete(&self) -> bool;
}

struct TraceBridge<'a, T: ?Sized>(&'a mut T);

impl<T: WidgetTraceMutVisitor> TraceSink for TraceBridge<'_, T> {
    fn visit(&mut self, widget: &mut dyn WidgetTraceTarget) -> bool {
        self.0.visit_erased(widget)
    }

    fn complete(&self) -> bool {
        self.0.is_complete()
    }
}

impl WidgetTraceMutVisitor for TraceBridge<'_, dyn TraceSink + '_> {
    fn visit<W: Widget>(&mut self, widget: &mut W) -> bool {
        self.0.visit(widget)
    }

    fn visit_erased(&mut self, widget: &mut dyn WidgetTraceTarget) -> bool {
        self.0.visit(widget)
    }

    fn is_complete(&self) -> bool {
        self.0.complete()
    }
}
