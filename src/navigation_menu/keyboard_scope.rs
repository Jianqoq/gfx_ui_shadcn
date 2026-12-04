use crate::{
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    scoped,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct KeyboardGroup {
    pub owner: ElementId,
    pub direction: Direction,
}

/// Each list and popup content owns its own roving group. A nested provider on
/// an action controls that action's behavior without changing its group.
pub(super) struct KeyboardScope {
    direction: DirectionReading,
    _provider: scoped::Provider<Option<KeyboardGroup>>,
    _bindings: Bindings,
}

impl KeyboardScope {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let provider = scoped::Provider::new(ctx, owner)?;
        let direction = use_direction(ctx, owner)?;
        let bindings = Bindings::default();
        bindings.attach(ctx, owner.id())?;
        let id = owner.id();
        let value = provider.value();
        bindings.watch(&direction.source(), move |direction| {
            value.set_if_changed(Some(KeyboardGroup {
                owner: id,
                direction,
            }));
        });
        Ok(Self {
            direction,
            _provider: provider,
            _bindings: bindings,
        })
    }

    pub fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.direction.prepare(ctx)
    }
}
