//! Source render-null presence is separate from CSS-like visibility. It suppresses an entire logical subtree.
use super::Provider;
use gfx_ui::{
    build::{BuildContext, Widget},
    var::StateCell,
};
use std::rc::Rc;
pub(crate) struct Presence {
    _provider: Provider,
}
impl Presence {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        source: &StateCell<bool>,
    ) -> anyhow::Result<Self> {
        let provider = Provider::new(ctx, root)?;
        let entry = &provider.0;
        entry.present.set(Some(source.get_val()));
        if let Some(index) = entry.index.upgrade() {
            index.presence_changed();
        }
        let weak = Rc::downgrade(entry);
        let watch = source.watch(move |present| {
            if let Some(entry) = weak.upgrade()
                && entry.alive.get()
                && entry.present.replace(Some(present)) != Some(present)
                && let Some(index) = entry.index.upgrade()
            {
                index.presence_changed();
            }
        });
        entry.bindings.on_retire(move || drop(watch));
        Ok(Self {
            _provider: provider,
        })
    }
}
