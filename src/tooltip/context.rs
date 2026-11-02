//! Public weak handle; it never keeps a retired native root alive.
use super::{TooltipState, TooltipStatus, participation::Participation};
use crate::{dialog::DialogContext, theme::Theme};
use gfx_ui::{ids::ElementId, var::StateCell};
use std::rc::{Rc, Weak};
#[derive(Clone)]
pub struct TooltipContext<P: Clone + 'static = ()> {
    pub(crate) base: DialogContext<P>,
    pub(super) participation: Weak<Participation<P>>,
}
impl<P: Clone + 'static> TooltipContext<P> {
    fn participant(&self) -> anyhow::Result<Rc<Participation<P>>> {
        self.base.state()?;
        self.participation
            .upgrade()
            .ok_or_else(|| anyhow::anyhow!("Tooltip root has retired"))
    }
    pub fn state(&self) -> anyhow::Result<TooltipState<P>> {
        Ok(self.participant()?.state.borrow().clone())
    }
    pub fn theme(&self) -> anyhow::Result<Theme> {
        self.base.theme()
    }
    pub fn is_open(&self) -> bool {
        self.base.is_open()
    }
    pub fn status(&self) -> TooltipStatus {
        self.base.status()
    }
    pub fn popup_id(&self) -> Option<ElementId> {
        self.base.popup_id()
    }
    pub fn open(&self, trigger: Option<ElementId>) -> anyhow::Result<bool> {
        self.base.open(trigger)
    }
    pub fn open_with_payload(&self, payload: P) -> anyhow::Result<bool> {
        self.base.open_with_payload(payload)
    }
    pub fn close(&self) -> anyhow::Result<bool> {
        self.base.close()
    }
    pub fn unmount(&self) -> anyhow::Result<()> {
        self.base.unmount()
    }
    pub(crate) fn disabled(&self) -> anyhow::Result<StateCell<bool>> {
        Ok(self.participant()?.disabled.clone())
    }
    pub(crate) fn delays(&self) -> anyhow::Result<StateCell<Option<super::TooltipProviderProps>>> {
        Ok(self.participant()?.delays.clone())
    }
}
