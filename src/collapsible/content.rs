//! Unstyled Panel with a retained actual root and independently mounted caller content.
mod model;
mod presence;
mod render;
mod scope;
use super::CollapsibleContext;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynSlot, Rect},
    layout::StyleExt,
    lib::taffy::{Dimension, Display},
    macros::component,
    motion::{Ease, MotionPolicy},
    var::{StateCell, VarCellArg},
};
pub use model::CollapsibleContentContext;
pub use model::CollapsiblePanelKeyframes;
use model::{Axis, Panel, SizeRecipe};
pub use presence::CollapsibleContentPresence;
pub use render::{
    CollapsibleContentRender, CollapsibleContentRenderProps, CollapsiblePanelSurface,
};
use std::time::Duration;
#[derive(Clone, Copy, Default)]
pub struct CollapsibleContentProps<'a> {
    pub keep_mounted: bool,
    pub hidden_until_found: bool,
    pub keep_mounted_source: Option<&'a StateCell<bool>>,
    pub hidden_until_found_source: Option<&'a StateCell<bool>>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollapsibleContentStatus {
    #[default]
    Unmounted,
    Pending,
    Open,
    Exiting,
    Retained,
    Removing,
    Failed,
}
/// The panel's measured scroll dimensions in logical pixels, excluding its borders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollapsibleContentDimensions {
    pub width: f32,
    pub height: f32,
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct CollapsibleContent {
    #[child]
    root: DynSlot,
    #[default(None)]
    panel: Option<Panel>,
}
impl CollapsibleContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root.display(Display::Block);
        let panel = Panel::new(ctx, &self.root)?;
        self.root.visible(panel.visibility());
        self.panel = Some(panel);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.panel.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }
    pub fn context(&self) -> CollapsibleContentContext {
        self.panel.as_ref().unwrap().context()
    }
    /// The actual painted Panel root. Its child slot remains lifecycle-owned.
    pub fn surface(&self) -> &Rect {
        self.root.surface()
    }
    pub fn surface_mut(&mut self) -> &mut Rect {
        self.root.surface_mut()
    }
    /// Opt into an overflow-clipped height transition. The panel owns its height while this
    /// transition runs, resolves auto height after entry, and honors reduced motion.
    pub fn configure_height_transition(
        &mut self,
        ctx: &mut BuildContext,
        policy: &StateCell<MotionPolicy>,
        duration: Duration,
        easing: Ease,
    ) -> gfx_ui::errors::Result<()> {
        self.panel.as_ref().unwrap().configure_transition(
            ctx,
            &mut self.root,
            policy,
            SizeRecipe {
                axis: Axis::Height,
                expanded: Dimension::auto().into(),
                duration,
                easing,
            },
        )
    }
    /// Opt into an overflow-clipped width transition. Specify the normal open width as a
    /// dimension or reactive source. Once settled the panel uses that width for normal layout.
    pub fn configure_width_transition<'a>(
        &mut self,
        ctx: &mut BuildContext,
        expanded: impl Into<VarCellArg<'a, Dimension>>,
        policy: &StateCell<MotionPolicy>,
        duration: Duration,
        easing: Ease,
    ) -> gfx_ui::errors::Result<()> {
        self.panel.as_ref().unwrap().configure_transition(
            ctx,
            &mut self.root,
            policy,
            SizeRecipe {
                axis: Axis::Width,
                expanded: expanded.into(),
                duration,
                easing,
            },
        )
    }
    /// The factory configures a fresh typed body per logical mount. Retained panels keep its state.
    pub fn configure<C, F>(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleContentProps<'_>,
        factory: F,
    ) -> gfx_ui::errors::Result<()>
    where
        C: Widget + StyleExt + WidgetTraceNode + 'static,
        F: Fn(&mut Box<C>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
    {
        self.panel
            .as_ref()
            .unwrap()
            .configure::<C, F>(ctx, root, props, factory)?;
        Ok(())
    }
}
