//! An authored Panel with the same native slot and lifecycle as the default surface.
use super::{
    CollapsibleContentContext, CollapsibleContentProps, CollapsibleContext,
    model::{Axis, Panel, SizeRecipe},
};
use crate::{
    data::{Attributes, Provider},
    native_alias::native_alias,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::DynSlot,
    hit_test::result::BoxHitTestResult,
    interaction::spatial_index::ClipRegion,
    layout::StyleExt,
    lib::taffy::Dimension,
    macros::WidgetTrace,
    motion::{Ease, MotionPolicy},
    var::{State, StateCell, VarCellArg},
};
use std::time::Duration;

/// A native widget whose actual root hosts the Panel's managed body.
///
/// Declare a `DynSlot` as the widget's root. The lifecycle owns the slot's child; place Panel
/// content in the body factory so that closed and retained panels can hide it together.
pub trait CollapsiblePanelSurface: Widget + StyleExt + WidgetTraceNode + 'static {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot;
}

impl CollapsiblePanelSurface for DynSlot {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot {
        self
    }
}

#[derive(Clone, Copy, Default)]
pub struct CollapsibleContentRenderProps<'a> {
    pub panel: CollapsibleContentProps<'a>,
    /// Author declarations take precedence over the generated data attributes.
    pub attributes: Option<&'a State<Attributes>>,
}

/// Uses the authored widget as the actual painted and semantic Panel root.
#[derive(WidgetTrace)]
pub struct CollapsibleContentRender<W: CollapsiblePanelSurface = DynSlot> {
    #[widget_trace]
    inner: Box<W>,
    pub(super) panel: Panel,
    attributes: Provider,
}

impl<W: CollapsiblePanelSurface> CollapsibleContentRender<W> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        ctx.construct(|ctx| {
            let mut inner = W::build(ctx)?;
            let id = inner.id();
            let slot = inner.collapsible_slot_mut();
            ctx.validate_widget_owner(slot)?;
            if slot.id() != id {
                return Err(anyhow::anyhow!(
                    "CollapsibleContentRender requires a DynSlot on the authored root"
                )
                .into());
            }
            let panel = Panel::new(ctx, slot)?;
            let attributes = Provider::new(ctx, inner.as_ref())?;
            Ok(Box::new(Self {
                inner,
                panel,
                attributes,
            }))
        })
    }

    pub fn content(&self) -> &W {
        self.inner.as_ref()
    }

    pub fn content_mut(&mut self) -> &mut W {
        self.inner.as_mut()
    }

    pub fn context(&self) -> CollapsibleContentContext {
        self.panel.context()
    }

    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleContentRenderProps<'_>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.configure_factory(ctx, root, props, factory, false)
    }

    pub(super) fn configure_factory<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleContentRenderProps<'_>,
        factory: F,
        staged: bool,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.attributes.validate(ctx)?;
        self.panel
            .configure_factory::<C, F>(ctx, root, props.panel, factory, staged)?;
        let empty = State::new(Attributes::default());
        self.attributes
            .bind(ctx, props.attributes.unwrap_or(&empty))?;
        Ok(())
    }

    pub fn configure_height_transition(
        &mut self,
        ctx: &mut BuildContext,
        policy: &StateCell<MotionPolicy>,
        duration: Duration,
        easing: Ease,
    ) -> gfx_ui::errors::Result<()> {
        self.panel.configure_transition(
            ctx,
            self.inner.collapsible_slot_mut(),
            policy,
            SizeRecipe {
                axis: Axis::Height,
                expanded: Dimension::auto().into(),
                duration,
                easing,
            },
        )
    }

    pub fn configure_width_transition<'a>(
        &mut self,
        ctx: &mut BuildContext,
        expanded: impl Into<VarCellArg<'a, Dimension>>,
        policy: &StateCell<MotionPolicy>,
        duration: Duration,
        easing: Ease,
    ) -> gfx_ui::errors::Result<()> {
        self.panel.configure_transition(
            ctx,
            self.inner.collapsible_slot_mut(),
            policy,
            SizeRecipe {
                axis: Axis::Width,
                expanded: expanded.into(),
                duration,
                easing,
            },
        )
    }

    fn before_scope(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.panel.prepare(ctx)?;
        // The controller hides the subtree through inherited visibility. Binding the authored
        // style's visible property here would discard the caller's value or let it escape close.
        self.inner
            .before_compute_layout(ctx, visible && self.panel.visibility().get_val())
    }

    fn hit_scope(
        &self,
        result: &mut BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        if self.panel.visibility().get_val() {
            self.inner.hit_test(result, point, clip)
        } else {
            Ok(false)
        }
    }

    fn portal_hit_scope(
        &self,
        result: &mut BoxHitTestResult,
        point: (f32, f32),
    ) -> gfx_ui::errors::Result<bool> {
        if self.panel.visibility().get_val() {
            self.inner.hit_test_portals(result, point)
        } else {
            Ok(false)
        }
    }
}

native_alias!([<W:CollapsiblePanelSurface>] CollapsibleContentRender<W> => W,
    build:Self::construct,before:Self::before_scope,hit:Self::hit_scope,portal_hit:Self::portal_hit_scope);
