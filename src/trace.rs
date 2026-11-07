//! Native composition of the pinned Base Trace parts.
mod action;
mod detail;
mod family;
mod line;
mod title;

pub use action::{TraceAction, TraceActionKind, TraceActionProps, TraceCollapsibleTrigger};
pub use detail::{TraceCollapsible, TraceCollapsibleContent};
pub use line::{TraceDescription, TraceIcon, TraceLine, TraceLineProps};
pub use title::TraceTitle;

use crate::{
    direction::{DirectionReading, use_direction},
    theme::Theme,
};
use family::{Kind, TracePart, stack};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    macros::component,
};

/// Idle corresponds to the absence of a source status attribute.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TraceStatus {
    #[default]
    Idle,
    Running,
    Error,
    Pending,
}
impl TraceStatus {
    fn data(self) -> Option<&'static str> {
        match self {
            Self::Idle => None,
            Self::Running => Some("running"),
            Self::Error => Some("error"),
            Self::Pending => Some("pending"),
        }
    }
}

/// A column of composed lines. Put focusable lines in a TraceAction or TraceCollapsibleTrigger.
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Trace {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    part: Option<TracePart>,
    #[default(None)]
    direction: Option<DirectionReading>,
}
impl Trace {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_mut();
        let part = TracePart::new(ctx, root, Kind::Root, "trace")?;
        let direction = use_direction(ctx, root)?;
        stack(root, &part.bindings, &direction, 8.0);
        self.part = Some(part);
        self.direction = Some(direction);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.as_ref().unwrap().prepare(ctx)?;
        self.part.as_ref().unwrap().prepare(ctx)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.part.as_ref().unwrap().validate(ctx)?;
        theme.provide_text_style(ctx, self.root.id())
    }
}

#[cfg(test)]
mod tests;
