//! Matching an injected form value can require the authored option text from a closed list.
use super::*;

pub(super) struct Request {
    value: String,
    token: (u64, u64),
    query: u64,
    selection: u64,
}

#[derive(Clone, Copy)]
pub(in crate::combobox) enum Rows {
    Unrequested,
    Pending,
    Settled,
}

impl<T: Clone + PartialEq + 'static> ComboboxContext<T> {
    /// Apply a form fill value supplied by the native host.
    ///
    /// Single-select matching is deferred until committed layout inputs are available.
    /// The ordinary value and input callbacks own the result, including cancellation.
    pub fn apply_autofill(&self, ctx: &BuildContext, value: &str) -> anyhow::Result<()> {
        let model = self.model()?;
        model.prepare(ctx)?;
        let state = model.config()?.state;
        if !model.can_autofill(&state) {
            return Ok(());
        }
        let value: String = value
            .chars()
            .filter(|c| !matches!(c, '\r' | '\n'))
            .collect();
        model.0.pending_autofill.replace(Some(Request {
            value: value.to_lowercase(),
            token: model.begin(),
            query: state.input_value.revision(),
            selection: state.value.revision(),
        }));
        model.invalidate();
        Ok(())
    }
}

impl<T: Clone + PartialEq + 'static> Model<T> {
    fn can_autofill(&self, state: &ComboboxState<T>) -> bool {
        state.available() && !state.multiple() && !self.0.fieldset.source().get_val()
    }

    fn owns_fill(&self, request: &Request, state: &ComboboxState<T>) -> bool {
        self.current(request.token)
            && request.query == state.input_value.revision()
            && request.selection == state.value.revision()
            && self.can_autofill(state)
    }

    pub(in crate::combobox) fn flush_autofill(
        &self,
        ctx: &BuildContext,
        rows: Rows,
    ) -> anyhow::Result<bool> {
        let Some(request) = self.0.pending_autofill.take() else {
            return Ok(false);
        };
        self.prepare(ctx)?;
        let config = self.config()?;
        let state = &config.state;
        if !self.owns_fill(&request, state) {
            return Ok(false);
        }
        let revision = config.items.as_ref().map(State::revision);
        let catalog = self.0.filtered.get_ref().clone();
        let wire_match = catalog.iter().find(|item| {
            (state.wire)(item).to_lowercase() == request.value
                || (state.label)(item).to_lowercase() == request.value
        });
        if !self.owns_fill(&request, state)
            || config.items.as_ref().map(State::revision) != revision
        {
            return Ok(false);
        }

        // Start with the serialized catalog. A failed lookup forces the source list
        // to mount, but never opens it or makes hidden rows visible.
        if wire_match.is_none() && !matches!(rows, Rows::Settled) {
            if self.0.pending_autofill.borrow().is_none() {
                self.0.pending_autofill.replace(Some(request));
            }
            self.0.materialize.set(true);
            return Ok(matches!(rows, Rows::Unrequested));
        }

        let fallback = || {
            self.members()
                .iter()
                .position(|node| node.matches_text(&request.value))
                .and_then(|index| catalog.get(index))
        };
        let Some(item) = wire_match.or_else(fallback) else {
            return Ok(false);
        };
        if !self.owns_fill(&request, state) {
            return Ok(false);
        }
        self.value(
            ComboboxSelection::Single(Some(item.clone())),
            ComboboxChangeReason::None,
            None,
            request.token,
        )
    }
}

#[cfg(test)]
mod tests;
