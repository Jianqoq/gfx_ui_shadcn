//! Unstyled Panel with a retained actual root and independently mounted caller content.
mod model;
mod scope;
use super::CollapsibleContext;
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynSlot, Rect},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    var::StateCell,
};
pub use model::CollapsibleContentContext;
use model::Panel;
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
        self.panel = Some(Panel::new(ctx, &mut self.root)?);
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
    pub(crate) fn enable_height_motion(
        &mut self,
        ctx: &mut BuildContext,
        policy: &StateCell<gfx_ui::motion::MotionPolicy>,
        duration: std::time::Duration,
    ) -> gfx_ui::errors::Result<()> {
        self.panel
            .as_ref()
            .unwrap()
            .enable_height_motion(ctx, &mut self.root, policy, duration)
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
