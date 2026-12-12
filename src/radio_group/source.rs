//! Native data slots and state for the installed Base Radio Group recipe.
use super::model::Flags;
use crate::{
    bindings::Bindings,
    data::{Attributes, Presence, Provider, SourceElement},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Rect,
    var::StateCell,
};

pub(super) fn availability(
    slot: &str,
    disabled: bool,
    readonly: bool,
    required: bool,
) -> Attributes {
    let mut attributes = Attributes::default().with("slot", slot);
    for (name, present) in [
        ("disabled", disabled),
        ("readonly", readonly),
        ("required", required),
    ] {
        if present {
            attributes = attributes.with(name, "");
        }
    }
    attributes
}

pub(super) struct ItemSource {
    root: Provider,
    indicator: Provider,
    _presence: Presence,
    _assembly: [Provider; 3],
}

impl ItemSource {
    pub(super) fn new(
        ctx: &mut BuildContext,
        root: &Rect,
        indicator: &Rect,
        surface: &Rect,
        ring: &Rect,
        hit: &impl Widget,
        checked: &StateCell<bool>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            root: Provider::slot(ctx, root, "radio-group-item")?,
            indicator: Provider::slot(ctx, indicator, "radio-group-indicator")?,
            _presence: Presence::new(ctx, indicator, checked)?,
            _assembly: [
                Provider::children_host(ctx, surface)?,
                Provider::children_host(ctx, ring)?,
                Provider::children_host(ctx, hit)?,
            ],
        })
    }

    pub(super) fn bind(
        &self,
        ctx: &BuildContext,
        bindings: &Bindings,
        flags: &StateCell<Flags>,
        checked: &StateCell<bool>,
        native_button: bool,
    ) -> anyhow::Result<()> {
        self.root.set_source_element(Some(if native_button {
            SourceElement::Button
        } else {
            SourceElement::Other
        }));
        for (provider, slot, item) in [
            (&self.root, "radio-group-item", true),
            (&self.indicator, "radio-group-indicator", false),
        ] {
            let flags = flags.clone();
            let checked = checked.clone();
            let attributes =
                bindings.value([flags.dependency(), checked.dependency()], move || {
                    let flags = flags.get_val();
                    let checked = checked.get_val();
                    let attributes =
                        availability(slot, flags.disabled, flags.read_only, flags.required)
                            .with(if checked { "checked" } else { "unchecked" }, "");
                    if item && checked {
                        attributes.with("composite-item-active", "")
                    } else {
                        attributes
                    }
                });
            provider.bind(ctx, attributes.as_state())?;
        }
        Ok(())
    }
}
