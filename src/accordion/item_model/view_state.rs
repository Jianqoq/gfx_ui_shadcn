//! Source Item render state; opening-frame status is independent of the 200ms Panel keyframe.
use super::*;
use crate::accordion::AccordionOrientation;
use gfx_ui::build::FrameCallbackTrigger;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccordionTransitionStatus {
    Starting,
    Idle,
    Ending,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccordionItemState {
    pub index: isize,
    pub open: bool,
    pub hidden: bool,
    pub disabled: bool,
    pub orientation: AccordionOrientation,
    pub transition_status: Option<AccordionTransitionStatus>,
}
impl Default for AccordionItemState {
    fn default() -> Self {
        Self {
            index: -1,
            open: false,
            hidden: true,
            disabled: false,
            orientation: AccordionOrientation::Vertical,
            transition_status: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccordionItemSnapshot {
    pub state: AccordionItemState,
    pub value: Vec<String>,
}
#[derive(Default)]
pub(super) struct ViewState {
    pub state: StateCell<AccordionItemState>,
    observed: Cell<bool>,
    mounted: Cell<bool>,
    phase: Cell<Option<AccordionTransitionStatus>>,
    clock: RefCell<Option<FrameCallbackTrigger>>,
}
impl ItemModel {
    pub fn init_state_clock(&self, ctx: &mut BuildContext) -> anyhow::Result<()> {
        let weak = Rc::downgrade(&self.0);
        let clock = ctx.frame_callback(self.0.id, move || {
            if let Some(inner) = weak.upgrade().filter(|inner| inner.alive.get()) {
                let model = ItemModel(inner.clone());
                if let Ok(open) = model.context().is_open() {
                    inner.view.phase.set(if open {
                        Some(AccordionTransitionStatus::Idle)
                    } else if inner.view.mounted.get() {
                        Some(AccordionTransitionStatus::Ending)
                    } else {
                        None
                    });
                    ItemModel::notify(&Rc::downgrade(&inner), inner.generation.get());
                } else {
                    model.retire_view();
                }
            }
            Ok(())
        })?;
        self.0.view.clock.replace(Some(clock));
        Ok(())
    }
    pub(super) fn update_view(&self) -> anyhow::Result<()> {
        let (root, value, own_disabled) = {
            let config = self.0.config.borrow();
            (
                config.root.clone().ok_or_else(|| {
                    anyhow::anyhow!("AccordionItem requires its Accordion context")
                })?,
                config.value.clone(),
                config.disabled.get_val(),
            )
        };
        let root = root.state()?;
        let open = root.value.get_ref().contains(&value);
        let view = &self.0.view;
        let old = view.state.get_val();
        if !view.observed.replace(true) {
            view.mounted.set(open);
            view.phase
                .set(open.then_some(AccordionTransitionStatus::Idle));
        } else if old.open != open {
            if open {
                view.mounted.set(true);
                view.phase.set(Some(AccordionTransitionStatus::Starting));
            }
            // Base defers Ending to its next RAF and restores Idle after the opening frame.
            // This is frame metadata, not a zero-duration animation (which the renderer rejects).
            // Replacing the reservation also invalidates one copied by the current delivery.
            if let Some(clock) = view.clock.borrow().as_ref() {
                clock.cancel();
                clock.request();
            }
        }
        view.state.set_if_changed(AccordionItemState {
            index: self.0.index.get_val(),
            open,
            hidden: !open && !view.mounted.get(),
            disabled: own_disabled || root.disabled.get_val(),
            orientation: root.orientation.get_val(),
            transition_status: view.phase.get(),
        });
        Ok(())
    }
    pub(super) fn retire_view(&self) {
        if let Some(clock) = self.0.view.clock.borrow().as_ref() {
            clock.cancel();
        }
        self.0.view.observed.set(false);
        self.0.view.mounted.set(false);
        self.0.view.phase.set(None);
        self.0
            .view
            .state
            .set_if_changed(AccordionItemState::default());
    }
}
impl AccordionItemContext {
    /// Reactive render flags. Use a derived native value for conditional styling; do not mutate
    /// this component-owned source. Root values are available in the explicit full snapshot.
    pub fn view_state(&self) -> anyhow::Result<StateCell<AccordionItemState>> {
        let model = self.model()?;
        let root = model
            .0
            .config
            .borrow()
            .root
            .clone()
            .ok_or_else(|| anyhow::anyhow!("AccordionItem requires its Accordion context"))?;
        root.state()?;
        Ok(model.0.view.state.clone())
    }
    pub fn snapshot(&self) -> anyhow::Result<AccordionItemSnapshot> {
        let model = self.model()?;
        let root = model
            .0
            .config
            .borrow()
            .root
            .clone()
            .ok_or_else(|| anyhow::anyhow!("AccordionItem requires its Accordion context"))?;
        let value = root.state()?.value.get_ref().clone();
        Ok(AccordionItemSnapshot {
            state: model.0.view.state.get_val(),
            value,
        })
    }
    pub(in crate::accordion) fn panel_finished_closing(
        &self,
        owner: ElementId,
    ) -> anyhow::Result<()> {
        let model = self.model()?;
        if model.0.parts.get()[1].is_some_and(|part| part.0 == owner) && !self.is_open()? {
            model.0.view.mounted.set(false);
            model.0.view.phase.set(None);
            ItemModel::notify(&Rc::downgrade(&model.0), model.0.generation.get());
        }
        Ok(())
    }
}
