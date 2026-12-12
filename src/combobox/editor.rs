//! Shared Combobox policy around one native Input editor; no duplicated editing/history route.
use super::{ComboboxChangeReason, ComboboxContext};
use crate::{
    bindings::Bindings,
    input::{Input, InputEvents, InputProps, InputState},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    input::MouseButton,
    semantics::{SemanticPopup, SemanticRole},
};
use std::rc::Rc;
pub(super) struct EditorProps<'a> {
    pub input: InputProps<'a>,
    /// A styled render may override the primitive's native disabled property.
    pub disabled: Option<&'a gfx_ui::var::StateCell<bool>>,
}
pub(super) fn configure<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    input: &mut Box<Input>,
    theme: &Theme,
    context: &ComboboxContext<T>,
    props: EditorProps<'_>,
    bindings: &Bindings,
    chips: &super::chips::reading::Reading<T>,
) -> gfx_ui::errors::Result<()> {
    let model = context.model()?;
    model.validate_part(ctx, input.as_ref())?;
    let state = model.config()?.state;
    let disabled = props
        .disabled
        .cloned()
        .unwrap_or_else(|| state.disabled.clone());
    let retired = model.0.view.retired.clone();
    let disabled = bindings.cell([disabled.dependency(), retired.dependency()], move || {
        disabled.get_val() || retired.get_val()
    });
    let input_state = InputState {
        value: state.input_value.clone(),
        default_value: state.input_value.clone(),
        disabled: disabled.as_state().clone(),
        read_only: state.read_only.clone(),
        required: state.required.clone(),
        invalid: state.invalid.clone(),
        ..Default::default()
    };
    let c = context.clone();
    let key = context.clone();
    let reading = chips.clone();
    input.configure(
        ctx,
        theme,
        &input_state,
        props.input,
        InputEvents {
            on_change: Some(Rc::new(move |event| {
                let Ok(model) = c.model() else {
                    event.cancel();
                    return Ok(());
                };
                if !model.editor_input(event.value)? {
                    event.cancel();
                }
                Ok(())
            })),
            on_key_down: Some(Rc::new(move |ctx, event| {
                let Ok(model) = key.model() else {
                    return Ok(true);
                };
                let generation = model.generation();
                // A second native event may arrive before a frame. Settle current filtering
                // before navigating; otherwise ArrowDown/Enter can choose an old visible row.
                model.prepare_keyboard_targets(ctx)?;
                if !model.valid(generation) || reading.key(&event)? {
                    return Ok(true);
                }
                let handled = model.key(event)?;
                model.dispatch_keyboard_confirmation(ctx);
                Ok(handled)
            })),
            ..Default::default()
        },
    )?;
    input
        .root
        .root
        .semantic_role(SemanticRole::EditableComboBox)
        .semantic_expanded(&model.0.view.open)
        .semantic_controls(model.control_targets())
        .semantic_active_descendant(model.active_descendant());
    let semantics = input.root.root.semantics_handle();
    bindings.watch(&model.0.view.grid, move |grid| {
        semantics.set_has_popup(if grid {
            SemanticPopup::Grid
        } else {
            SemanticPopup::ListBox
        });
    });
    let reading = chips.clone();
    input.root.root.on_keyboard_input(ctx, move |event, _| {
        if event.event.state == gfx_ui::input::ElementState::Pressed
            && let Some(Some(target)) = reading.focus(event.focused_element())?
        {
            event.request_focus(target);
        }
        Ok(())
    });
    let c = context.clone();
    let id = input.id();
    let peers = chips.clone();
    input.root.root.on_blurred(ctx, move |event| {
        let Ok(model) = c.model() else {
            return Ok(());
        };
        if model.0.input.get() != Some(id)
            || model.0.input_inside_popup.get_val()
            || !model.config()?.state.open.get_val()
        {
            return Ok(());
        }
        let Some(next) = event.focused_element() else {
            return Ok(());
        };
        // An outside disclosure handles its press as an editor interaction.
        // Native pointer focus is committed before the deferred editor focus,
        // so ignore that intermediate blur. A Tab to the same button still closes.
        let pointer = event.pointer();
        if model.0.input_disclosure.get() == Some(next)
            && pointer.buttons.contains(&MouseButton::Left)
            && pointer.is_within(next)
        {
            return Ok(());
        }
        let internal = {
            let ctx = event.build_context()?;
            peers.contains(&ctx, next)
                || ctx.tree.node(next).is_ok_and(|node| {
                    node.ancestors().any(|node| {
                        [
                            model.0.input.get(),
                            model.0.trigger.get(),
                            model.0.popup.get(),
                        ]
                        .contains(&Some(node.id()))
                    })
                })
        };
        if !internal {
            model.request_open(false, ComboboxChangeReason::FocusOut, None)?;
        }
        Ok(())
    });
    let c = context.clone();
    input
        .root
        .root
        .on_clicked(ctx, gfx_ui::input::MouseButton::Left, move |_| {
            let model = c.model()?;
            if model.config()?.state.open_on_input_click.get_val() {
                model.request_open(true, ComboboxChangeReason::InputPress, None)?;
            }
            Ok(())
        });
    Ok(())
}

/// A ref is attached to the actual native editor lifetime, not just to its first layout.
pub(super) fn register<T: Clone + PartialEq + 'static>(
    ctx: &mut BuildContext,
    context: &ComboboxContext<T>,
    input: &Input,
    disclosure: Option<ElementId>,
    bindings: &Bindings,
) -> anyhow::Result<()> {
    let model = context.model()?;
    model.validate_part(ctx, input)?;
    let id = input.id();
    let inside = ctx
        .tree
        .node(id)?
        .ancestors()
        .any(|n| Some(n.id()) == model.0.popup.get());
    if model.0.input_inside_popup.get_val() != inside {
        model.0.input_inside_popup.set(inside);
        model.invalidate();
    }
    model.0.input.set(Some(id));
    model.0.input_disclosure.set(disclosure);
    model.0.editor.replace(Some((id, input.root.editor_ref())));
    let mounted = context.clone();
    let form_input = model.0.form_owner.mount_implicit_input(
        ctx,
        id,
        Rc::downgrade(&input.get_base().get_redraw_signal()),
        move || {
            mounted.model().is_ok_and(|model| {
                !inside || model.0.input.get() == Some(id) && model.0.input_visible.get()
            })
        },
    )?;
    let context = context.clone();
    bindings.on_retire(move || {
        drop(form_input);
        if let Ok(model) = context.model()
            && model.0.input.get() == Some(id)
        {
            // Root cause: a stored numeric editor ID outlived its native owner. Clearing
            // only this registration also protects a newer editor from older cleanup.
            model.0.input.set(None);
            model.0.input_disclosure.set(None);
            model.0.editor.take();
            model.0.input_anchor.set_if_changed(None);
            model.0.input_visible.set(false);
            model.publish_anchor();
        }
    });
    Ok(())
}
pub(super) fn measure<T: Clone + PartialEq + 'static>(
    ctx: &mut gfx_ui::scene::scene_ctx::SceneCtx,
    context: Option<&ComboboxContext<T>>,
    input: &impl Widget,
    visible: bool,
) {
    if let Some(context) = context
        && let Ok(model) = context.model()
        && model.0.input.get() == Some(input.id())
    {
        let anchor = visible.then(|| {
            let bounds = input.get_base().world_bounds();
            crate::anchored::AnchorRect {
                x: bounds.x0,
                y: bounds.y0,
                width: bounds.width(),
                height: bounds.height(),
            }
        });
        model.0.input_anchor.set_if_changed(anchor);
        model.0.input_visible.set(visible);
        model.publish_anchor();
        model.flush_form_focus(ctx);
    }
}
