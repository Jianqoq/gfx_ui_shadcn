//! Project the source group's logical margins onto its actual element children.
use crate::{
    data,
    layout_direction::{
        LayoutDirection, LayoutDirectionReading, use_layout_direction, use_layout_direction_at,
    },
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    lib::taffy::LengthPercentageAuto,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

#[derive(Default)]
struct Children {
    revision: Option<(u64, u64)>,
    targets: Vec<ElementId>,
}

struct AppliedChild {
    reading: Rc<LayoutDirectionReading>,
    direction: LayoutDirection,
}

struct Projection {
    owner: ElementId,
    source: data::Reading,
    enabled: Cell<bool>,
    children: RefCell<Children>,
    applied: RefCell<HashMap<ElementId, AppliedChild>>,
}

impl Projection {
    fn observe(&self, ctx: &BuildContext) -> anyhow::Result<bool> {
        if !self.enabled.get() {
            return Ok(false);
        }
        let revision = (
            ctx.tree.structure_generation(),
            self.source.presence_revision(),
        );
        let mut children = self.children.borrow_mut();
        if children.revision != Some(revision) {
            let mut targets = Vec::new();
            if self.source.is_mounted(ctx, self.owner) {
                self.source
                    .visit_source_children(ctx, self.owner, |id| targets.push(id))?;
                // The selector excludes the last element, even if it is display:none.
                targets.pop();
            }
            children.targets = targets;
            children.revision = Some(revision);
        }
        let applied = self.applied.borrow();
        Ok(children.targets.len() != applied.len()
            || children.targets.iter().any(|id| {
                applied.get(id).is_none_or(|child| {
                    child.reading.source().get_val().unwrap_or_default() != child.direction
                })
            }))
    }
}

pub(super) struct GroupSpacing {
    projection: Rc<Projection>,
    direction: LayoutDirectionReading,
}

impl GroupSpacing {
    pub fn new(ctx: &mut BuildContext, owner: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let projection = Rc::new(Projection {
            owner: owner.id(),
            source: data::Reading::new(ctx, Rc::downgrade(&owner.get_base().get_redraw_signal())),
            enabled: Cell::new(false),
            children: RefCell::default(),
            applied: RefCell::default(),
        });
        let direction = use_layout_direction(ctx, owner)?;
        let weak = Rc::downgrade(&projection);
        ctx.on_layout_inputs_prepared(owner.id(), move |ctx| {
            // A later child can commit or change direction after the group has prepared.
            // Repeat layout preparation before Taffy sees the preceding rule set.
            weak.upgrade()
                .map_or(Ok(false), |projection| projection.observe(ctx))
        })?;
        Ok(Self {
            projection,
            direction,
        })
    }

    pub fn configure(&self) -> StateCell<Option<LayoutDirection>> {
        self.projection.enabled.set(true);
        self.direction.source()
    }

    pub fn prepare(
        &self,
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        self.direction.prepare(ctx)?;
        let projection = &self.projection;
        if !projection.observe(ctx)? {
            return Ok(());
        }
        let targets = projection.children.borrow().targets.clone();
        let mut next = HashMap::with_capacity(targets.len());
        for id in targets {
            let reading = projection
                .applied
                .borrow()
                .get(&id)
                .map(|child| child.reading.clone());
            let reading = match reading {
                Some(reading) => reading,
                None => Rc::new(use_layout_direction_at(ctx, owner, id)?),
            };
            next.insert(
                id,
                AppliedChild {
                    reading,
                    direction: LayoutDirection::default(),
                },
            );
        }
        // Bind every new child in one context refresh, including large initial groups.
        self.direction.prepare(ctx)?;
        for child in next.values_mut() {
            child.direction = child.reading.source().get_val().unwrap_or_default();
        }
        let start = Some(LengthPercentageAuto::length(0.));
        let end = Some(LengthPercentageAuto::length(-8.));
        ctx.tree.set_owned_child_horizontal_margins(
            owner.id(),
            next.iter().map(|(&id, child)| {
                let margins = match child.direction {
                    LayoutDirection::Ltr => [start, end],
                    LayoutDirection::Rtl => [end, start],
                };
                (id, margins)
            }),
        )?;
        projection.applied.replace(next);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::source::Portal;
    use gfx_ui::{elements::Rect, testing::with_build_context};

    #[test]
    fn source_portal_changes_the_last_margin_target_without_moving_layout_nodes() {
        with_build_context(|ctx| {
            let group = Rect::build(ctx).unwrap();
            let first = Rect::build(ctx).unwrap();
            let owner = Rect::build(ctx).unwrap();
            let surface = Rect::build(ctx).unwrap();
            ctx.tree
                .set_children(group.id(), &[first.id(), owner.id()])
                .unwrap();
            ctx.tree.set_children(owner.id(), &[surface.id()]).unwrap();
            let generation = ctx.tree.structure_generation();
            let spacing = GroupSpacing::new(ctx, group.as_ref()).unwrap();
            spacing.configure();
            let assert_margin = |ctx: &mut BuildContext<'_>, expected| {
                spacing.prepare(ctx, group.as_ref()).unwrap();
                assert_eq!(
                    ctx.tree.taffy_style(first.id()).unwrap().margin.right,
                    LengthPercentageAuto::length(expected)
                );
                assert_eq!(ctx.tree.structure_generation(), generation);
            };
            assert_margin(ctx, -8.);
            let portal = Portal::new(ctx, owner.as_ref(), surface.as_ref()).unwrap();
            assert_margin(ctx, 0.);
            drop(portal);
            assert_margin(ctx, -8.);
        });
    }
}
