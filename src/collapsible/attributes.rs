use crate::data::{Attributes, Provider, SourceElement};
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

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Resting,
    Starting,
    Ending,
}

impl Part {
    fn attributes(self, open: bool, disabled: bool, phase: Phase) -> Attributes {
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
        let attributes = if disabled {
            attributes.with("disabled", "")
        } else {
            attributes
        };
        match phase {
            Phase::Resting => attributes,
            Phase::Starting => attributes.with("starting-style", ""),
            Phase::Ending => attributes.with("ending-style", ""),
        }
    }
}

pub(super) struct StateAttributes {
    provider: Provider,
    part: Part,
    previous: Cell<(bool, bool, Phase)>,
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
        let attributes = State::new(part.attributes(false, false, Phase::Resting));
        provider.bind(ctx, &attributes)?;
        Ok(Self {
            provider,
            part,
            previous: Cell::new((false, false, Phase::Resting)),
            attributes,
        })
    }

    pub(super) fn set_source_element(&self, element: SourceElement) {
        self.provider.set_source_element(Some(element));
    }

    pub(super) fn bind_source_expanded(&self, open: &gfx_ui::var::StateCell<bool>) {
        self.provider.bind_source_expanded(Some(open));
    }

    pub(super) fn publish(&self, open: bool, disabled: bool, phase: Phase) {
        // Panel layout and motion samples can repeat the same logical state every frame.
        if self.previous.replace((open, disabled, phase)) != (open, disabled, phase) {
            self.attributes
                .set(self.part.attributes(open, disabled, phase));
        }
    }
}
