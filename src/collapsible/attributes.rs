use crate::data::{Attributes, Provider};
use gfx_ui::{
    build::{BuildContext, Widget},
    var::State,
};
use std::cell::Cell;

#[derive(Clone, Copy)]
pub(super) enum Part {
    Root,
    Trigger,
    Panel,
}

impl Part {
    fn attributes(self, open: bool, disabled: bool) -> Attributes {
        let slot = match self {
            Self::Root => "collapsible",
            Self::Trigger => "collapsible-trigger",
            Self::Panel => "collapsible-content",
        };
        let attributes = Attributes::default().with("slot", slot);
        let attributes = match self {
            Self::Trigger if open => attributes.with("panel-open", ""),
            Self::Trigger => attributes,
            _ if open => attributes.with("open", ""),
            _ => attributes.with("closed", ""),
        };
        if disabled {
            attributes.with("disabled", "")
        } else {
            attributes
        }
    }
}

pub(super) struct StateAttributes {
    _provider: Provider,
    part: Part,
    previous: Cell<(bool, bool)>,
    attributes: State<Attributes>,
}

impl StateAttributes {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        part: Part,
    ) -> anyhow::Result<Self> {
        let provider = if matches!(part, Part::Trigger) {
            Provider::button(ctx, root)?
        } else {
            Provider::new(ctx, root)?
        };
        let attributes = State::new(part.attributes(false, false));
        provider.bind(ctx, &attributes)?;
        Ok(Self {
            _provider: provider,
            part,
            previous: Cell::new((false, false)),
            attributes,
        })
    }

    pub(super) fn publish(&self, open: bool, disabled: bool) {
        // Panel layout and motion samples can repeat the same logical state every frame.
        if self.previous.replace((open, disabled)) != (open, disabled) {
            self.attributes.set(self.part.attributes(open, disabled));
        }
    }
}
