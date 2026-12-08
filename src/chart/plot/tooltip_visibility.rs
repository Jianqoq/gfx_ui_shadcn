use crate::bindings::Bindings;
use gfx_ui::{
    lib::peniko::kurbo::Point,
    var::{DerivedCell, StateCell},
};

/// Escape closes the popup at its current coordinate; selection still drives the cursor.
#[derive(Clone, Default)]
pub(super) struct TooltipVisibility(StateCell<Presentation>);

#[derive(Clone, Copy, Default, PartialEq)]
struct Presentation {
    anchor: Option<Point>,
    dismissed_at: Option<Point>,
}

impl TooltipVisibility {
    pub fn update(&self, anchor: Option<Point>) {
        let prior = self.0.get_val();
        let dismissed_at = prior
            .dismissed_at
            .filter(|&old| anchor.is_none_or(|point| point == old));
        self.0.set_if_changed(Presentation {
            anchor,
            dismissed_at,
        });
    }

    pub fn dismiss(&self) {
        let presentation = self.0.get_val();
        if let Some(anchor) = presentation.anchor {
            self.0.set_if_changed(Presentation {
                dismissed_at: Some(anchor),
                ..presentation
            });
        }
    }

    pub fn reset(&self) {
        self.0.set_if_changed(Presentation::default());
    }

    pub fn bind(&self, bindings: &Bindings) -> DerivedCell<bool> {
        let state = self.0.clone();
        bindings.cell([state.dependency()], move || {
            let presentation = state.get_val();
            presentation.anchor.is_some() && presentation.anchor != presentation.dismissed_at
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_remains_dismissed_at_the_same_anchor_until_the_coordinate_changes() {
        let tooltip = TooltipVisibility::default();
        let bindings = Bindings::default();
        let shown = tooltip.bind(&bindings);
        let first = Some(Point::new(25.0, 70.0));
        let second = Some(Point::new(75.0, 70.0));
        assert!(!shown.get_val());
        tooltip.update(first);
        assert!(shown.get_val());
        tooltip.dismiss();
        tooltip.update(first);
        assert!(!shown.get_val());
        tooltip.update(None);
        tooltip.update(first);
        assert!(!shown.get_val());
        tooltip.update(second);
        assert!(shown.get_val());
        tooltip.update(first);
        assert!(shown.get_val());
        tooltip.dismiss();
        tooltip.reset();
        tooltip.update(first);
        assert!(shown.get_val());
    }
}
