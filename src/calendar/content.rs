//! Installs authored visuals without replacing the native control or its semantics.
use gfx_ui::{
    build::{BuildContext, FrameWidget, Widget},
    elements::{DynSlot, DynSlotHandle},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    var::StateCell,
};
use std::rc::Rc;

type Install<T> = dyn Fn(&DynSlotHandle, &StateCell<T>) -> gfx_ui::errors::Result<()>;

/// An application widget configured once for a retained Calendar part.
/// Its source follows live Calendar state when that part is reused.
#[derive(Clone)]
pub struct CalendarVisual<T: Copy + 'static>(Rc<Install<T>>);

impl<T: Copy + 'static> CalendarVisual<T> {
    pub fn new<W, F>(configure: F) -> Self
    where
        W: FrameWidget + 'static,
        F: Fn(&mut Box<W>, &mut BuildContext, StateCell<T>) -> gfx_ui::errors::Result<()> + 'static,
    {
        let configure = Rc::new(configure);
        Self(Rc::new(move |slot, values| {
            let configure = configure.clone();
            let values = values.clone();
            slot.set_with(move |widget, ctx| configure(widget, ctx, values))
                .map_err(anyhow::Error::new)?;
            Ok(())
        }))
    }

    pub(super) fn install(
        &self,
        slot: &DynSlotHandle,
        values: &StateCell<T>,
    ) -> gfx_ui::errors::Result<()> {
        (self.0)(slot, values)
    }
}

#[component(hierarchy:root, initialize:initialize, prepare:prepare)]
pub(super) struct VisualSlot {
    #[child]
    #[opacity]
    pub root: DynSlot,
    #[default(StateCell::default())]
    pub ready: StateCell<bool>,
    #[default(None)]
    pub allowed: Option<StateCell<bool>>,
}

impl VisualSlot {
    fn initialize(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.root
            .display(Display::None)
            .visible(false)
            .exclude_from_semantics();
        self.root.set_pointer_events(PointerEvents::None);
        self.root.interaction_handle().set_enabled(false);
        Ok(())
    }

    fn prepare(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let mounted = !self.root.is_empty() && self.allowed.as_ref().is_none_or(StateCell::get_val);
        if self.ready.get_val() != mounted {
            self.ready.set_if_changed(mounted);
            self.root
                .display(if mounted {
                    Display::Flex
                } else {
                    Display::None
                })
                .visible(mounted);
        }
        Ok(())
    }
}
