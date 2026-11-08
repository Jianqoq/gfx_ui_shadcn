use super::{ProgressDisplay, context, reading::ProgressStatus};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    lib::taffy::Dimension,
    var::{Derived, StateCell},
};
#[derive(Clone, Copy)]
pub(super) enum Kind {
    Root,
    Label,
    Value,
    Track,
    Indicator,
}
impl Kind {
    pub fn slot(self) -> &'static str {
        match self {
            Self::Root => "progress",
            Self::Label => "progress-label",
            Self::Value => "progress-value",
            Self::Track => "progress-track",
            Self::Indicator => "progress-indicator",
        }
    }
}
pub(super) fn attributes(kind: Kind, status: ProgressStatus) -> Attributes {
    Attributes::default()
        .with("slot", kind.slot())
        .with(status.attribute(), "")
}
pub(super) struct Part {
    pub bindings: Bindings,
    pub defaults: Bindings,
    pub theme: Theme,
    pub reading: context::Reading,
    pub flow: LayoutDirectionReading,
    pub height: StateCell<Dimension>,
    owner: Owner,
    attributes: Provider,
    kind: Kind,
}
impl Part {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        let owner = Owner::new(ctx, root, "Progress part")?;
        let reading = context::Reading::new(ctx, root, matches!(kind, Kind::Label))?;
        let flow = use_layout_direction(ctx, root)?;
        let data = Provider::new(ctx, root)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        let defaults = Bindings::default();
        defaults.attach(ctx, root.id())?;
        let status = reading.status.clone();
        let source = defaults.value([status.dependency()], move || {
            attributes(kind, status.get_val())
        });
        data.bind(ctx, source.as_state())?;
        Ok(Self {
            owner,
            bindings,
            defaults,
            theme: Theme::default(),
            reading,
            flow,
            attributes: data,
            kind,
            height: StateCell::new(Dimension::percent(1.)),
        })
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.owner.validate(ctx)?;
        self.attributes.validate(ctx)?;
        self.reading.validate(ctx)
    }
    pub fn configure(&self, ctx: &BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        self.reading.refresh(ctx)?;
        // Controller replacement changes inputs, never the primitive declarations authored
        // after construction. Defaults use a stable facade and have their own owner lifetime.
        self.bindings.clear();
        let colors = self.theme.tokens.clone();
        self.bindings
            .watch(&theme.tokens, move |v| colors.set_if_changed(v));
        let motion = self.theme.motion.clone();
        self.bindings
            .watch(&theme.motion, move |value| motion.set_if_changed(value));
        let style = self.theme.style.clone();
        self.bindings
            .watch(&theme.style, move |v| style.set_if_changed(v));
        Ok(())
    }
    pub fn prepare(
        &self,
        ctx: &BuildContext,
        id: gfx_ui::ids::ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.flow.prepare(ctx)?;
        self.reading.prepare(ctx)?;
        if matches!(self.kind, Kind::Indicator) {
            let height = if self.reading.display.get_ref().reading.percent.is_some() {
                ctx.tree
                    .parent(id)?
                    .map(|parent| ctx.tree.authored_taffy_style(parent).map(|s| s.size.height))
                    .transpose()?
                    .unwrap_or_else(Dimension::auto)
            } else {
                Dimension::percent(1.)
            };
            // Base uses height:inherit while determinate. A percentage alone is wrong when
            // the parent has padding; keep the declaration native and caller-overridable.
            self.height.set_if_changed(height);
        }
        Ok(())
    }
    pub fn display(&self) -> Derived<ProgressDisplay> {
        let source = self.reading.display.clone();
        Derived::computed_eq([source.dependency()], move || {
            source.get_ref().as_ref().clone()
        })
    }
}
impl Drop for Part {
    fn drop(&mut self) {
        self.bindings.clear();
        self.defaults.clear();
    }
}

#[cfg(test)]
#[path = "part_tests.rs"]
mod tests;
