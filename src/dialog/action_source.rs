//! Attributes on the one rendered action root, shared by triggers and close controls.
use super::{DialogChangeReason, model::Model};
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    var::{State, StateCell},
};

// Triggers may bind before a body factory exists. Writing the initial sheet edge
// here made the first configure look like a rebind and skipped creating its tracks.
#[derive(Clone, Copy, Default)]
pub(crate) enum ActionFamily {
    #[default]
    Dialog,
    AlertDialog,
    Sheet,
}

impl ActionFamily {
    fn trigger_slot(self) -> &'static str {
        match self {
            Self::AlertDialog => "alert-dialog-trigger",
            Self::Sheet => "sheet-trigger",
            Self::Dialog => "dialog-trigger",
        }
    }

    pub(super) fn close_slot(self) -> &'static str {
        match self {
            Self::AlertDialog => "alert-dialog-cancel",
            Self::Sheet => "sheet-close",
            Self::Dialog => "dialog-close",
        }
    }
}

/// Wrappers own both the slot name and the presence rules for data-pressed.
/// In particular a DropdownMenuTrigger uses Popover positioning but Menu state.
#[derive(Clone, Copy)]
pub(crate) enum ActionPart {
    DrawerTrigger,
    DrawerClose,
    PopoverTrigger,
    DropdownMenuTrigger,
}

impl ActionPart {
    fn slot(self) -> &'static str {
        match self {
            Self::DrawerTrigger => "drawer-trigger",
            Self::DrawerClose => "drawer-close",
            Self::PopoverTrigger => "popover-trigger",
            Self::DropdownMenuTrigger => "dropdown-menu-trigger",
        }
    }
}

pub(super) struct ActionSource {
    provider: Provider,
    part: Option<ActionPart>,
}

impl ActionSource {
    pub(super) fn new(ctx: &mut BuildContext, root: &impl Widget) -> anyhow::Result<Self> {
        Ok(Self {
            provider: Provider::new(ctx, root)?,
            part: None,
        })
    }

    // Use the same provider so a second wrapper cannot mask explicit render attributes.
    pub(super) fn set_part(&mut self, ctx: &BuildContext, part: ActionPart) -> anyhow::Result<()> {
        self.part = Some(part);
        self.provider.bind(
            ctx,
            &State::new(Attributes::default().with("slot", part.slot())),
        )
    }

    pub(super) fn bind<P: Clone + 'static>(
        &self,
        ctx: &BuildContext,
        bindings: &Bindings,
        model: &Model<P>,
        disabled: &StateCell<bool>,
        expanded: Option<&StateCell<bool>>,
        authored: Option<State<Attributes>>,
    ) -> anyhow::Result<()> {
        let family = model.0.action_family.get();
        let slot = self.part.map(ActionPart::slot).unwrap_or_else(|| {
            if expanded.is_some() {
                family.trigger_slot()
            } else {
                family.close_slot()
            }
        });
        let menu = matches!(self.part, Some(ActionPart::DropdownMenuTrigger));
        let reason = matches!(self.part, Some(ActionPart::PopoverTrigger))
            .then(|| model.0.lifecycle.reason.clone());
        self.provider.bind_source_expanded(expanded);
        let disabled = disabled.clone();
        let expanded = expanded.cloned();
        let inputs = [
            Some(disabled.dependency()),
            expanded.as_ref().map(StateCell::dependency),
            reason.as_ref().map(StateCell::dependency),
            authored.as_ref().map(State::dependency),
        ];
        let attributes = bindings.value(inputs.into_iter().flatten(), move || {
            let mut attrs = Attributes::default().with("slot", slot);
            if disabled.get_val() {
                attrs = attrs.with("disabled", "");
            }
            if expanded.as_ref().is_some_and(StateCell::get_val) {
                attrs = attrs.with("popup-open", "");
                if menu
                    || reason
                        .as_ref()
                        .is_some_and(|r| r.get_val() == DialogChangeReason::TriggerPress)
                {
                    attrs = attrs.with("pressed", "");
                }
            }
            // Base merges the authored render element last, including explicit removals.
            if let Some(authored) = &authored {
                attrs.overlay(&authored.get_ref());
            }
            attrs
        });
        self.provider.bind(ctx, attributes.as_state())
    }
}
