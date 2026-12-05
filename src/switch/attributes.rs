//! The retained authored root publishes the installed recipe's live data attributes.
use super::{SwitchRenderProps, SwitchSize};
use crate::{
    bindings::Bindings,
    checkable::CheckableState,
    data::{Attributes, Provider, SourceElement},
};
use gfx_ui::build::BuildContext;

pub(super) fn bind(
    ctx: &BuildContext,
    attributes: &Provider,
    bindings: &Bindings,
    props: SwitchRenderProps<'_>,
    state: &CheckableState,
) -> anyhow::Result<()> {
    attributes.set_source_element(Some(if props.link.is_some() {
        SourceElement::Link
    } else if props.native_button {
        SourceElement::Button
    } else {
        SourceElement::Other
    }));
    let authored = props.attributes.cloned().unwrap_or_default();
    let data_checked = state.checked.clone();
    let data_disabled = state.disabled.clone();
    let data_read_only = state.read_only.clone();
    let data_required = state.required.clone();
    let data_invalid = state.invalid.clone();
    let size = props.switch.size;
    let data = bindings.value(
        [
            authored.dependency(),
            data_checked.dependency(),
            data_disabled.dependency(),
            data_read_only.dependency(),
            data_required.dependency(),
            data_invalid.dependency(),
        ],
        move || {
            let mut data = Attributes::default()
                .with("slot", "switch")
                .with(
                    "size",
                    match size {
                        SwitchSize::Default => "default",
                        SwitchSize::Sm => "sm",
                    },
                )
                .with(
                    if data_checked.get_val() {
                        "checked"
                    } else {
                        "unchecked"
                    },
                    "",
                );
            for (name, enabled) in [
                ("disabled", &data_disabled),
                ("readonly", &data_read_only),
                ("required", &data_required),
                ("invalid", &data_invalid),
            ] {
                if enabled.get_val() {
                    data = data.with(name, "");
                }
            }
            data.overlay(&authored.get_ref());
            data
        },
    );
    attributes.bind(ctx, data.as_state())
}
