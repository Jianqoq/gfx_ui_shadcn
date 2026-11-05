//! Portal Tab order follows the Trigger without reparenting layout or trapping focus.
use super::super::model::Model;
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    scene::event_ctx::{
        DismissScopeOptions, FocusScopeInitialFocus, FocusScopeOptions, FocusScopeReturnFocus,
    },
};
#[derive(Default)]
pub(super) struct Lifecycle {
    had_open: bool,
    focus: Option<FocusScopeOptions>,
    dismiss: Option<DismissScopeOptions>,
    peers: Option<(Option<ElementId>, Option<ElementId>)>,
}
impl Lifecycle {
    pub fn reset(&mut self, ctx: &mut BuildContext, popup: ElementId) {
        if self.dismiss.take().is_some() {
            ctx.deactivate_dismiss_scope(popup);
        }
        if self.focus.take().is_some() {
            ctx.deactivate_focus_scope(popup);
        }
        self.peers = None;
        self.had_open = false;
    }
    pub fn sync<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        popup: ElementId,
        model: &Model<T>,
    ) -> anyhow::Result<()> {
        let open = model.0.view.open.get_val();
        if open {
            let trigger = model.0.trigger.get();
            let modal = model.config()?.state.modal.get_val();
            if model.0.input_inside_popup.get_val() {
                let options = FocusScopeOptions {
                    trap_focus: false,
                    restrict_focus_requests: false,
                    block_background_pointer: modal,
                    pointer_passthrough: trigger,
                    isolate_semantics: false,
                    initial_focus: FocusScopeInitialFocus::Preserve,
                    tab_anchor: trigger,
                    return_focus: FocusScopeReturnFocus::None,
                    dismiss_on_escape: true,
                    dismiss_on_focus_out: true,
                };
                if self.focus != Some(options)
                    && ctx.activate_focus_scope_with_options(popup, options)
                {
                    self.focus = Some(options);
                }
            } else if self.focus.take().is_some() {
                ctx.deactivate_focus_scope(popup);
            }
            let options = DismissScopeOptions {
                consume_outside_pointer: modal,
                restore_focus: false,
                ..Default::default()
            };
            if self.dismiss != Some(options) && ctx.activate_dismiss_scope(popup, options) {
                self.dismiss = Some(options);
                self.peers = None;
            }
            let peers = (model.0.input.get(), trigger);
            if self.dismiss.is_some() && self.peers != Some(peers) {
                ctx.set_dismiss_scope_pointer_targets(popup, peers.0.into_iter().chain(peers.1));
                self.peers = Some(peers);
            }
        } else {
            if self.dismiss.take().is_some() {
                ctx.deactivate_dismiss_scope(popup);
            }
            if self.focus.take().is_some() {
                ctx.deactivate_focus_scope(popup);
            }
            self.peers = None;
            if self.had_open {
                model.complete_close()?;
            }
        }
        self.had_open = open;
        Ok(())
    }
}
