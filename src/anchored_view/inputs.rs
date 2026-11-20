//! Stable root-owned geometry sources survive replacement of the future popup factory.
use crate::{
    anchored::{Position, PositionOffsets},
    bindings::Bindings,
    direction::Direction,
    owner::Owner,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    var::{Derived, State, StateCell},
};

pub(crate) struct AnchoredInputs {
    pub position: StateCell<Position>,
    pub offsets: Derived<PositionOffsets>,
    pub viewport: StateCell<Option<(f32, f32)>>,
    pub layout_direction: StateCell<Direction>,
    bindings: Bindings,
    owner: Owner,
}
impl AnchoredInputs {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let bindings = Bindings::default();
        bindings.attach(ctx, root.id())?;
        Ok(Self {
            position: StateCell::new(Position::default()),
            offsets: Derived::new(PositionOffsets::default()),
            viewport: StateCell::new(None),
            layout_direction: StateCell::new(Direction::Ltr),
            bindings,
            owner: Owner::new(ctx, root, "Anchored root")?,
        })
    }
    pub fn configure(
        &self,
        ctx: &BuildContext,
        position: Position,
        source: Option<&StateCell<Position>>,
        offsets: Option<&State<PositionOffsets>>,
        viewport: Option<&StateCell<(f32, f32)>>,
        layout_direction: Option<&StateCell<Direction>>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let position = source.cloned().unwrap_or_else(|| StateCell::new(position));
        position.get_val().validate()?;
        // Publish the new inputs together. Existing native content keeps these cells and its
        // authored body; replacing only a factory would affect the next mount, not this one.
        gfx_ui::var::batch(|| {
            self.bindings.clear();
            let output = self.position.clone();
            let reporter = ctx.error_reporter();
            self.bindings
                .watch(&position, move |value| match value.validate() {
                    Ok(()) => output.set_if_changed(value),
                    Err(error) => reporter.report(error),
                });
            if let Some(offsets) = offsets {
                let output = self.offsets.clone();
                self.bindings.on_retire(move || {
                    output.clear_bindings();
                    let has_callbacks = !output.get().is_empty();
                    if has_callbacks {
                        output.set(PositionOffsets::default());
                    }
                });
                self.offsets.bind_state(offsets, Clone::clone);
            }
            if let Some(viewport) = viewport {
                let output = self.viewport.clone();
                self.bindings
                    .watch(viewport, move |value| output.set_if_changed(Some(value)));
            } else {
                self.viewport.set_if_changed(None);
            }
            if let Some(direction) = layout_direction {
                let output = self.layout_direction.clone();
                self.bindings
                    .watch(direction, move |value| output.set_if_changed(value));
            } else {
                self.layout_direction.set_if_changed(Direction::Ltr);
            }
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anchored::Side;
    use gfx_ui::{elements::Rect, testing::with_build_context};
    #[test]
    fn replacing_optional_inputs_retires_old_sources_and_restores_native_defaults() {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let inputs = AnchoredInputs::new(ctx, root.as_ref()).unwrap();
            let old = StateCell::new(Position {
                side: Side::Top,
                ..Default::default()
            });
            let viewport = StateCell::new((300.0, 200.0));
            let direction = StateCell::new(Direction::Rtl);
            inputs
                .configure(
                    ctx,
                    Position::default(),
                    Some(&old),
                    None,
                    Some(&viewport),
                    Some(&direction),
                )
                .unwrap();
            assert_eq!(inputs.position.get_val().side, Side::Top);
            assert_eq!(inputs.viewport.get_val(), Some((300.0, 200.0)));
            assert_eq!(inputs.layout_direction.get_val(), Direction::Rtl);
            inputs
                .configure(ctx, Position::default(), None, None, None, None)
                .unwrap();
            old.set(Position {
                side: Side::Left,
                ..Default::default()
            });
            viewport.set((1.0, 1.0));
            direction.set(Direction::Ltr);
            direction.set(Direction::Rtl);
            assert_eq!(inputs.position.get_val(), Position::default());
            assert_eq!(inputs.viewport.get_val(), None);
            assert_eq!(inputs.layout_direction.get_val(), Direction::Ltr);
        });
    }
    #[test]
    fn rejected_root_reconfiguration_preserves_the_previous_live_geometry_sources() {
        with_build_context(|ctx| {
            let root = Rect::build(ctx).unwrap();
            let inputs = AnchoredInputs::new(ctx, root.as_ref()).unwrap();
            let position = StateCell::new(Position::default());
            inputs
                .configure(ctx, Position::default(), Some(&position), None, None, None)
                .unwrap();
            assert!(
                inputs
                    .configure(
                        ctx,
                        Position {
                            side_offset: f64::NAN,
                            ..Default::default()
                        },
                        None,
                        None,
                        None,
                        None,
                    )
                    .is_err()
            );
            with_build_context(|foreign| {
                assert!(
                    inputs
                        .configure(foreign, Position::default(), None, None, None, None)
                        .is_err()
                );
            });
            let next = Position {
                side: Side::Left,
                ..Default::default()
            };
            position.set(next);
            assert_eq!(inputs.position.get_val(), next);
            ctx.remove(root.id()).unwrap();
            position.set(Position::default());
            assert_eq!(inputs.position.get_val(), next);
            assert!(
                inputs
                    .configure(ctx, Position::default(), None, None, None, None)
                    .is_err()
            );
        });
    }
}
