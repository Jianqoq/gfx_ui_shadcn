//! Item-owned part leases and fresh readings across Root/Item configuration replacement.
use super::*;
use gfx_ui::interaction::component_event::ActivationSource;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::accordion) struct ItemReading {
    pub open: bool,
    pub disabled: bool,
    pub panel: Option<ElementId>,
    pub trigger: Option<ElementId>,
    pub keep_mounted: bool,
    pub hidden_until_found: bool,
}
impl AccordionItemContext {
    pub(in crate::accordion) fn changes(&self) -> anyhow::Result<StateCell<u64>> {
        Ok(self.model()?.0.changed.clone())
    }
    pub(in crate::accordion) fn reading(&self) -> anyhow::Result<ItemReading> {
        let model = self.model()?;
        let (root, value, disabled) = {
            let config = model.0.config.borrow();
            (
                config.root.clone().ok_or_else(|| {
                    anyhow::anyhow!("AccordionItem requires its Accordion context")
                })?,
                config.value.clone(),
                config.disabled.get_val(),
            )
        };
        let state = root.state()?;
        Ok(ItemReading {
            open: state.value.get_ref().contains(&value),
            disabled: disabled || state.disabled.get_val(),
            panel: model.0.parts.get()[1].map(|part| part.0),
            trigger: model.0.parts.get()[0].map(|part| part.0),
            keep_mounted: state.keep_mounted.get_val(),
            hidden_until_found: state.hidden_until_found.get_val(),
        })
    }
    pub(in crate::accordion) fn register_part(
        &self,
        trigger: bool,
        id: ElementId,
        scope: &Bindings,
    ) -> anyhow::Result<()> {
        let model = self.model()?;
        let index = usize::from(!trigger);
        let serial = model.0.serial.get().wrapping_add(1);
        model.0.serial.set(serial);
        let mut parts = model.0.parts.get();
        parts[index] = Some((id, serial));
        model.0.parts.set(parts);
        let weak = Rc::downgrade(&model.0);
        let cleanup = weak.clone();
        scope.on_retire(move || {
            if let Some(inner) = cleanup.upgrade().filter(|i| i.alive.get()) {
                let mut parts = inner.parts.get();
                if parts[index] == Some((id, serial)) {
                    parts[index] = None;
                    inner.parts.set(parts);
                    ItemModel::notify(&Rc::downgrade(&inner), inner.generation.get());
                }
            }
        });
        ItemModel::notify(&weak, model.0.generation.get());
        Ok(())
    }
    pub(in crate::accordion) fn activate(
        &self,
        trigger: ElementId,
        source: ActivationSource,
        input_is_current: impl Fn() -> bool,
    ) -> anyhow::Result<bool> {
        let reading = self.reading()?;
        if reading.disabled || !input_is_current() {
            return Ok(false);
        }
        self.model()?.request_guarded(
            !reading.open,
            &mut AccordionChangeEvent::new(
                AccordionChangeReason::TriggerPress,
                Some(trigger),
                Some(source),
            ),
            input_is_current,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accordion::{
        Accordion, AccordionEvents, AccordionItem, AccordionItemEvents, AccordionItemProps,
        AccordionState,
    };
    use crate::theme::Theme;
    use gfx_ui::{build::Widget, testing::with_build_context};
    #[test]
    fn obsolete_part_cleanup_cannot_remove_a_replacement_with_the_same_id() {
        with_build_context(|ctx| {
            let mut root = Accordion::build(ctx).unwrap();
            root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
                .unwrap();
            let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
            item.configure(
                ctx,
                &Theme::default(),
                &root.context(),
                AccordionItemProps::default(),
                AccordionItemEvents::default(),
            )
            .unwrap();
            let context = item.context();
            let id = ElementId::new(100);
            let old = Bindings::default();
            let replacement = Bindings::default();
            context.register_part(false, id, &old).unwrap();
            context.register_part(false, id, &replacement).unwrap();
            old.clear();
            assert_eq!(context.reading().unwrap().panel, Some(id));
            replacement.clear();
            assert_eq!(context.reading().unwrap().panel, None);
        });
    }
    #[test]
    fn retiring_a_trigger_during_its_item_callback_rejects_the_older_input_transaction() {
        with_build_context(|ctx| {
            let mut root = Accordion::build(ctx).unwrap();
            let state = AccordionState::default();
            root.configure(ctx, &state, AccordionEvents::default())
                .unwrap();
            let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
            let lease = Rc::new(Cell::new(true));
            let current = lease.clone();
            item.configure(
                ctx,
                &Theme::default(),
                &root.context(),
                AccordionItemProps::default(),
                AccordionItemEvents::new(move |_, _| {
                    current.set(false);
                    Ok(())
                }),
            )
            .unwrap();
            assert!(
                !item
                    .context()
                    .activate(ElementId::new(100), ActivationSource::Keyboard, || lease
                        .get())
                    .unwrap()
            );
            assert!(state.value.get_ref().is_empty());
        });
    }
}
