use super::{ToastEntry, ToastHandle, ToastId, ToastManager, store::Store};
use gfx_ui::{build::BuildContext, elements::DynChildren, macros::component};
use std::{
    rc::{Rc, Weak},
    time::Duration,
};

#[derive(Clone, Copy)]
pub struct ToastProviderProps<'a> {
    pub manager: Option<&'a ToastManager>,
    pub timeout: Duration,
    pub limit: usize,
}
impl Default for ToastProviderProps<'_> {
    fn default() -> Self {
        Self {
            manager: None,
            timeout: Duration::from_secs(5),
            limit: 3,
        }
    }
}

#[derive(Clone)]
pub struct ToastContext(pub(super) Weak<Store>);
impl ToastContext {
    pub(super) fn store(&self) -> anyhow::Result<Rc<Store>> {
        self.0
            .upgrade()
            .filter(|store| store.live())
            .ok_or_else(|| anyhow::anyhow!("ToastProvider has retired"))
    }
    pub fn entries(&self) -> anyhow::Result<Vec<ToastEntry>> {
        Ok(self
            .store()?
            .entries()
            .iter()
            .map(|record| record.entry.get_ref().clone())
            .collect())
    }
    pub fn entry(&self, id: &ToastId) -> anyhow::Result<Option<ToastHandle>> {
        Ok(self
            .store()?
            .record(id)
            .map(|record| ToastHandle::new(self.clone(), &record)))
    }
}

pub fn use_toast_manager(provider: &ToastContext) -> anyhow::Result<ToastManager> {
    Ok(provider.store()?.manager.clone())
}

#[component(hierarchy:root,initialize:initialize)]
pub struct ToastProvider {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    store: Option<Rc<Store>>,
}
impl ToastProvider {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.store = Some(Store::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &BuildContext,
        props: ToastProviderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        let store = self.store.as_ref().unwrap();
        store.owner.validate(ctx)?;
        store.configure(props.timeout, props.limit, props.manager);
        Ok(())
    }
    pub fn context(&self) -> ToastContext {
        ToastContext(Rc::downgrade(self.store.as_ref().unwrap()))
    }
}
