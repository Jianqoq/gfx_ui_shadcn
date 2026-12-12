//! A row has one physical root across the three menu recipes. Its slot and
//! value markers must follow the owning menu even when the row is rebound.
use super::{DropdownMenuItem, DropdownMenuItemProps, DropdownMenuItemVariant, Kind};
use crate::{data::Attributes, dropdown_menu::model::MenuRecipe};
use gfx_ui::{build::BuildContext, var::StateCell};

impl DropdownMenuItem {
    pub(super) fn bind_attributes(
        &self,
        ctx: &BuildContext,
        recipe: MenuRecipe,
        kind: &Kind,
        props: &DropdownMenuItemProps<'_>,
        disabled: &StateCell<bool>,
        expanded: &StateCell<bool>,
    ) -> anyhow::Result<()> {
        let part = match kind {
            Kind::Item => "item",
            Kind::Checkbox(_) => "checkbox-item",
            Kind::Radio(_) => "radio-item",
            Kind::Submenu { .. } => "sub-trigger",
        };
        let mut base = Attributes::default().with("slot", recipe.slot(part));
        if matches!(kind, Kind::Item) {
            base = base.with(
                "variant",
                match props.variant {
                    DropdownMenuItemVariant::Default => "default",
                    DropdownMenuItemVariant::Destructive => "destructive",
                },
            );
        }
        if props.inset {
            base = base.with("inset", "true");
        }
        let source = self.source.as_ref().unwrap();
        let expanded = matches!(kind, Kind::Submenu { .. }).then_some(expanded.clone());
        source.bind_source_expanded(expanded.as_ref());
        let checked = kind.checked().cloned();
        let disabled = disabled.clone();
        let focused = self.focused.clone();
        let inputs = [focused.dependency(), disabled.dependency()]
            .into_iter()
            .chain(checked.as_ref().map(StateCell::dependency))
            .chain(expanded.as_ref().map(StateCell::dependency));
        let state = self.bindings.value(inputs, move || {
            let mut attrs = base.clone();
            if disabled.get_val() {
                attrs = attrs.with("disabled", "");
            }
            if focused.get_val() {
                attrs = attrs.with("highlighted", "");
            }
            if let Some(value) = &checked {
                attrs = attrs.with(
                    if value.get_val() {
                        "checked"
                    } else {
                        "unchecked"
                    },
                    "",
                );
            }
            if expanded.as_ref().is_some_and(StateCell::get_val) {
                attrs = attrs.with("popup-open", "");
            }
            attrs
        });
        source.bind(ctx, state.as_state())
    }
}
