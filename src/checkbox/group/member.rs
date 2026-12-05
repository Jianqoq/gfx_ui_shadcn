use super::{CheckboxGroupContext, model::Model};
use crate::{
    bindings::Bindings,
    checkable::{ChangeDecision, CheckableContext, CheckableEvents, CheckableState},
};
use gfx_ui::{
    build::BuildContext,
    ids::ElementId,
    var::{State, StateCell},
};

/// Explicit membership connects a Checkbox to its logical group, regardless of its authored root.
#[derive(Clone, Copy)]
pub enum CheckboxGroupMember<'a> {
    Item(&'a CheckboxGroupContext),
    Parent(&'a CheckboxGroupContext),
}

impl CheckboxGroupMember<'_> {
    pub(in crate::checkbox) fn resolve(self, ctx: &BuildContext) -> anyhow::Result<(Model, bool)> {
        let (context, parent) = match self {
            Self::Item(context) => (context, false),
            Self::Parent(context) => (context, true),
        };
        let model = context
            .model()
            .ok_or_else(|| anyhow::anyhow!("CheckboxGroup has retired"))?;
        model.validate(ctx)?;
        Ok((model, parent))
    }
}

pub(in crate::checkbox) struct Projection {
    pub state: CheckableState,
    pub checked: StateCell<bool>,
    pub mixed: StateCell<bool>,
    pub events: CheckableEvents,
}

impl Projection {
    pub fn new(
        group: &Model,
        parent: bool,
        bindings: &Bindings,
        (owner, input): (ElementId, CheckableContext),
        authored: &CheckableState,
        mixed: &StateCell<bool>,
        events: CheckableEvents,
    ) -> Self {
        let member = group.register(bindings, owner, &authored.value, &authored.disabled, parent);
        member.bind_input(input);
        let snapshot = group.snapshot().clone();
        let source = snapshot.clone();
        let key = authored.value.clone();
        let local = authored.checked.clone();
        let checked = bindings.cell(
            [source.dependency(), local.dependency(), key.dependency()],
            move || {
                let current = source.get_ref();
                if parent {
                    current
                        .all
                        .as_ref()
                        .map_or_else(|| local.get_val(), |all| current.values.len() == all.len())
                } else if key.get_ref().is_empty() {
                    local.get_val()
                } else {
                    current.selected.contains(key.get_ref().as_str())
                }
            },
        );
        let source = snapshot.clone();
        let raw_checked = checked.as_state().clone();
        let key = authored.value.clone();
        let controlled = authored.controlled;
        let shown = bindings.cell(
            [
                source.dependency(),
                raw_checked.dependency(),
                key.dependency(),
            ],
            move || {
                // Inside a parent-aware group an unkeyed uncontrolled child has no groupChecked
                // prop. Its hidden input still follows its own local state.
                raw_checked.get_val()
                    && (parent
                        || controlled
                        || source.get_ref().all.is_none()
                        || !key.get_ref().is_empty())
            },
        );
        let source = snapshot.clone();
        let authored_mixed = mixed.clone();
        let mixed = bindings.cell(
            [source.dependency(), authored_mixed.dependency()],
            move || {
                let current = source.get_ref();
                authored_mixed.get_val()
                    || parent
                        && current.all.as_ref().is_some_and(|all| {
                            !current.values.is_empty() && current.values.len() != all.len()
                        })
            },
        );
        let group_disabled = group.disabled().clone();
        let local_disabled = authored.disabled.clone();
        let disabled = bindings.cell(
            [group_disabled.dependency(), local_disabled.dependency()],
            move || local_disabled.get_val() || group_disabled.get_val(),
        );
        let key = authored.value.clone();
        let raw_checked = checked.as_state().clone();
        let value = bindings.value([key.dependency(), raw_checked.dependency()], move || {
            if raw_checked.get_val() {
                key.get_ref().clone()
            } else {
                String::new()
            }
        });
        let field_invalid = group.field().invalid().clone();
        let local_invalid = authored.invalid.clone();
        let availability = disabled.as_state().clone();
        let invalid = bindings.cell(
            [
                field_invalid.dependency(),
                local_invalid.dependency(),
                availability.dependency(),
            ],
            move || local_invalid.get_val() || (!availability.get_val() && field_invalid.get_val()),
        );
        let mut state = authored.clone();
        state.invalid = invalid.as_state().clone();
        state.checked = checked.as_state().clone();
        state.disabled = disabled.as_state().clone();
        state.value = value.as_state().clone();
        state.unchecked_value = State::default();
        state.controlled = true;

        let context = group.context();
        let local = authored.checked.clone();
        let events = CheckableEvents::new(move |next, event| {
            let Some(group) = context.model() else {
                return Ok(ChangeDecision::Cancel);
            };
            let generation = group.generation();
            if let Some(handler) = &events.on_checked_change
                && handler(next, event)? == ChangeDecision::Cancel
            {
                return Ok(ChangeDecision::Cancel);
            }
            group.request(event, &member, generation, next, || {
                if !controlled {
                    local.set_if_changed(next);
                }
            })
        });
        Self {
            state,
            checked: shown.as_state().clone(),
            mixed: mixed.as_state().clone(),
            events,
        }
    }
}
