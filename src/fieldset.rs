//! Disabled fieldset ancestry belongs to native inputs, not to the div Control's own state.
use crate::{bindings::Bindings, scoped};
use gfx_ui::{
    build::{BuildContext, Widget},
    var::StateCell,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Disabled(pub bool);

pub(crate) struct Reading {
    source: scoped::Reading<Disabled>,
    disabled: StateCell<bool>,
    control: crate::data::NativeDisabledControl,
    _bindings: Bindings,
}
impl Reading {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let source = scoped::Reading::new(ctx, owner)?;
        let disabled = StateCell::new(false);
        let bindings = Bindings::default();
        bindings.attach(ctx, owner.id())?;
        let output = disabled.clone();
        bindings.watch(&source.value(), move |Disabled(value)| {
            output.set_if_changed(value)
        });
        Ok(Self {
            source,
            disabled,
            control: crate::data::NativeDisabledControl::new(ctx, owner),
            _bindings: bindings,
        })
    }
    pub fn source(&self) -> StateCell<bool> {
        self.disabled.clone()
    }
    /// Derive native :disabled without changing the caller's authored disabled property.
    pub fn bind_disabled(&self, bindings: &Bindings, own: &StateCell<bool>) -> StateCell<bool> {
        let own = own.clone();
        let inherited = self.source();
        bindings
            .cell([own.dependency(), inherited.dependency()], move || {
                own.get_val() || inherited.get_val()
            })
            .as_state()
            .clone()
    }
    /// Publish effective native form state separately from a rendered root's ARIA state.
    pub fn publish_disabled(&self, bindings: &Bindings, disabled: &StateCell<bool>) {
        self.control.bind(bindings, disabled);
    }
    pub fn bind_control_disabled(
        &self,
        bindings: &Bindings,
        own: &StateCell<bool>,
    ) -> StateCell<bool> {
        let disabled = self.bind_disabled(bindings, own);
        self.publish_disabled(bindings, &disabled);
        disabled
    }
    pub fn is_disabled(&self) -> bool {
        self.disabled.get_val()
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.source.validate(ctx)
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.source.prepare(ctx)
    }
}

/// The provider covers content only. A first legend inherits the outer fieldset,
/// while its own fieldset's disabled flag applies to the remaining content.
pub(crate) struct Scope {
    inherited: Reading,
    descendants: scoped::Provider<Disabled>,
}
impl Scope {
    pub fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        content: &impl Widget,
    ) -> gfx_ui::errors::Result<Self> {
        Ok(Self {
            inherited: Reading::new(ctx, root)?,
            descendants: scoped::Provider::new(ctx, content)?,
        })
    }
    pub fn inherited(&self) -> StateCell<bool> {
        self.inherited.source()
    }
    pub fn publish_disabled(&self, bindings: &Bindings, disabled: &StateCell<bool>) {
        self.inherited.publish_disabled(bindings, disabled);
    }
    pub fn descendants(&self) -> StateCell<Disabled> {
        self.descendants.value()
    }
    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited.prepare(ctx)?;
        self.descendants.prepare(ctx)
    }
}
