//! Stable node-owned source data attributes. Attribute maps are rebuilt only when their facts change.
use super::{ScrollAreaContext, ScrollOrientation, ScrollOverflowState};
use crate::data::{Attributes, Provider};
use gfx_ui::{
    build::{BuildContext, Widget},
    var::State,
};
use std::cell::Cell;

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Root,
    Viewport,
    Bar,
    Thumb,
}
impl Kind {
    fn slot(self) -> &'static str {
        match self {
            Self::Root => "scroll-area",
            Self::Viewport => "scroll-area-viewport",
            Self::Bar => "scroll-area-scrollbar",
            Self::Thumb => "scroll-area-thumb",
        }
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Facts {
    overflow: Option<(bool, bool, ScrollOverflowState)>,
    orientation: Option<ScrollOrientation>,
    hovering: bool,
    scrolling: bool,
}
pub(super) struct Part {
    _provider: Provider,
    source: State<Attributes>,
    kind: Kind,
    facts: Cell<Option<Facts>>,
}
impl Part {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget, kind: Kind) -> anyhow::Result<Self> {
        let provider = Provider::new(ctx, root)?;
        let source = State::new(Attributes::default().with("slot", kind.slot()));
        provider.bind(ctx, &source)?;
        Ok(Self {
            _provider: provider,
            source,
            kind,
            facts: Cell::new(None),
        })
    }
    pub fn refresh(&self, area: &ScrollAreaContext, axis: ScrollOrientation) -> anyhow::Result<()> {
        let s = area.measured_snapshot()?;
        let a = area.activity()?;
        let facts = Facts {
            overflow: if matches!(self.kind, Kind::Thumb) {
                None
            } else {
                let (x, y) = s.source_metrics().has_overflow();
                Some((x, y, area.overflow_state()?))
            },
            orientation: matches!(self.kind, Kind::Bar | Kind::Thumb).then_some(axis),
            hovering: matches!(self.kind, Kind::Bar) && a.hovering,
            scrolling: match self.kind {
                Kind::Root | Kind::Viewport => a.scrolling_x || a.scrolling_y,
                _ if axis == ScrollOrientation::Horizontal => a.scrolling_x,
                _ => a.scrolling_y,
            },
        };
        if self.facts.get() == Some(facts) {
            return Ok(());
        }
        let mut values = Attributes::default().with("slot", self.kind.slot());
        if let Some(axis) = facts.orientation {
            values = values.with(
                "orientation",
                if axis == ScrollOrientation::Horizontal {
                    "horizontal"
                } else {
                    "vertical"
                },
            );
        }
        for (key, present) in [("hovering", facts.hovering), ("scrolling", facts.scrolling)] {
            if present {
                values = values.with(key, "");
            }
        }
        if let Some((x, y, e)) = facts.overflow {
            for (key, present) in [
                ("has-overflow-x", x),
                ("has-overflow-y", y),
                ("overflow-x-start", e.x_start),
                ("overflow-x-end", e.x_end),
                ("overflow-y-start", e.y_start),
                ("overflow-y-end", e.y_end),
            ] {
                if present {
                    values = values.with(key, "");
                }
            }
        }
        self.facts.set(Some(facts));
        self.source.set(values);
        Ok(())
    }
}
