//! One nonvisual provider scope and one native deadline for its instant-open grace phase.
mod group;
use crate::{bindings::Bindings, scoped};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    var::StateCell,
};
pub(crate) use group::{Group, GroupReading, Member};
use std::time::{Duration, Instant};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooltipProviderProps {
    pub delay: Duration,
    pub close_delay: Duration,
    pub timeout: Duration,
}
impl Default for TooltipProviderProps {
    fn default() -> Self {
        Self {
            delay: Duration::ZERO,
            close_delay: Duration::ZERO,
            timeout: Duration::from_millis(400),
        }
    }
}
impl TooltipProviderProps {
    pub fn validate(self) -> anyhow::Result<()> {
        let now = Instant::now();
        anyhow::ensure!(
            [self.delay, self.close_delay, self.timeout]
                .iter()
                .all(|d| now.checked_add(*d).is_some()),
            "Tooltip delay is outside the native clock range"
        );
        Ok(())
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct GroupId(u64);
/// An alias of the authored child root. It adds no layout, pointer or semantic node.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct TooltipProvider<W: Widget + StyleExt + 'static = DynChildren> {
    #[child]
    pub root: W,
    #[default(None)]
    scope: Option<scoped::Provider<GroupId>>,
    #[default(None)]
    group: Option<group::Owner>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: Widget + StyleExt + 'static> TooltipProvider<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        let scope = scoped::Provider::new(ctx, self.root.as_ref())?;
        let group = group::Owner::new(ctx, self.root.as_ref())?;
        scope.value().set(group.id());
        self.scope = Some(scope);
        self.group = Some(group);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.scope.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        props: TooltipProviderProps,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_source(ctx, &StateCell::new(props))
    }
    pub fn configure_source(
        &mut self,
        ctx: &BuildContext,
        source: &StateCell<TooltipProviderProps>,
    ) -> gfx_ui::errors::Result<()> {
        source.get_val().validate()?;
        self.scope.as_ref().unwrap().validate(ctx)?;
        let group = self.group.as_ref().unwrap().group();
        group.validate(ctx)?;
        self.bindings.clear();
        let reporter = ctx.error_reporter();
        self.bindings.watch(source, move |props| {
            if let Err(error) = group.configure(props) {
                reporter.report(error);
            }
        });
        Ok(())
    }
}
