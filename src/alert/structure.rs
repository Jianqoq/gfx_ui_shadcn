use crate::{
    data,
    part_index::{Entries, Family},
};
use gfx_ui::{build::BuildContext, ids::ElementId};
use std::collections::HashMap;

pub(super) const ACTION_SLOT: &str = "alert-action";
pub(super) const DESCRIPTION_SLOT: &str = "alert-description";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct IconGroup(pub bool);

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Root { convenience_icon: ElementId },
    Description,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Facts {
    pub authored_icon: bool,
    pub action: bool,
    pub direct_description: bool,
}

pub(super) struct Alerts;

impl Family for Alerts {
    const NAME: &'static str = "Alert";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Option<ElementId>;
    type Facts = Facts;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts = HashMap::with_capacity(live.len());
        for (&id, entry) in live {
            let mut part = Facts::default();
            match entry.kind {
                Kind::Root { convenience_icon } => {
                    part.authored_icon = ctx.tree.node(id)?.child_ids().any(|child| {
                        // The convenience SVG always has a native node, even when AlertProps omits it.
                        child != convenience_icon
                            && ctx.tree.is_svg(child)
                            && data.is_mounted(ctx, child)
                    });
                }
                Kind::Description => {
                    // Factories configure before attachment. The CSS tint follows the current
                    // source parent and slot, including an authored replacement or removal.
                    let owner = entry.scope.get().flatten();
                    part.direct_description = owner.is_some()
                        && data.source_parent(ctx, id)? == owner
                        && data.matches(ctx, id, "slot", DESCRIPTION_SLOT);
                }
            }
            facts.insert(id, part);
        }
        // The official :has() matches a descendant marker regardless of its host or display.
        // Scan the attribute index once and visit only the matching nodes' ancestors.
        for (action, _) in data.matching_values(ctx, "slot", &[ACTION_SLOT]) {
            for id in data.source_ancestors(ctx, action)?.skip(1) {
                if live
                    .get(&id)
                    .is_some_and(|entry| matches!(entry.kind, Kind::Root { .. }))
                {
                    facts.get_mut(&id).unwrap().action = true;
                }
            }
        }
        Ok(facts)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        alert::{Alert, AlertProps, AlertState},
        data::{Attributes, DataAttributes, source::Portal},
        theme::Theme,
    };
    use gfx_ui::{
        build::Widget,
        elements::Rect,
        testing::{settled_semantic_snapshot, with_build_context},
        var::State,
    };

    #[test]
    fn alert_action_selector_stops_at_the_physical_portal_boundary() {
        with_build_context(|ctx| {
            let mut alert = Alert::build(ctx).unwrap();
            alert
                .configure(
                    &Theme::default(),
                    &AlertState::default(),
                    AlertProps::default(),
                )
                .unwrap();
            let owner = Rect::build(ctx).unwrap();
            let surface = Rect::build(ctx).unwrap();
            let action = DataAttributes::<Rect>::build(ctx).unwrap();
            action
                .configure(
                    ctx,
                    &State::new(Attributes::default().with("slot", super::ACTION_SLOT)),
                )
                .unwrap();
            for (parent, child) in [
                (alert.id(), owner.id()),
                (owner.id(), surface.id()),
                (surface.id(), action.id()),
            ] {
                ctx.tree.add_child(parent, child).unwrap();
            }

            let scope = alert.context().clone();
            settled_semantic_snapshot(alert.as_mut(), ctx, (360.0, 220.0)).unwrap();
            assert!(scope.has_action());
            // A native portal retains logical ownership, but its source surface is
            // physically outside the Alert and cannot satisfy CSS :has().
            let portal = Portal::new(ctx, owner.as_ref(), surface.as_ref()).unwrap();
            settled_semantic_snapshot(alert.as_mut(), ctx, (360.0, 220.0)).unwrap();
            assert!(!scope.has_action());
            drop(portal);
            settled_semantic_snapshot(alert.as_mut(), ctx, (360.0, 220.0)).unwrap();
            assert!(scope.has_action());
        });
    }
}
