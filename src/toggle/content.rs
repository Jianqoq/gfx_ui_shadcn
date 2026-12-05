use super::ToggleMetrics;
use crate::{
    data,
    part_index::{Entries, Family, Part},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::{SvgDescendantDefaults, SvgDescendantStyle},
    errors::Result,
    ids::ElementId,
    interaction::PointerEvents,
    text::{TextStyleReading, TextStyleScope},
    var::StateCell,
};
use std::collections::HashMap;

#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Markers {
    pub start: bool,
    pub end: bool,
}

struct ContentHosts;
impl Family for ContentHosts {
    const NAME: &'static str = "Toggle content";
    const ATTRIBUTE_SELECTORS: bool = true;
    type Kind = ();
    type Scope = ();
    type Facts = Markers;

    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &data::Reading,
    ) -> Result<HashMap<ElementId, Markers>> {
        let mut facts: HashMap<_, Markers> =
            live.keys().map(|&id| (id, Markers::default())).collect();
        for (id, edge) in data.matching_values(ctx, "icon", &["inline-start", "inline-end"]) {
            for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                if let Some(markers) = facts.get_mut(&ancestor) {
                    markers.start |= edge == "inline-start";
                    markers.end |= edge == "inline-end";
                }
            }
        }
        Ok(facts)
    }
}

pub(super) struct ContentStyle {
    markers: Part<ContentHosts>,
    pub inherited: TextStyleReading,
    pub metrics: Option<StateCell<ToggleMetrics>>,
    applied_icon_size: Option<f32>,
}

impl ContentStyle {
    pub fn new(ctx: &mut BuildContext, root: &impl Widget, content: &impl Widget) -> Result<Self> {
        let owner = root.id();
        ctx.provide_svg_descendant_style(
            owner,
            SvgDescendantStyle {
                inherit_current_color: true,
                ..Default::default()
            },
        )?;
        Ok(Self {
            markers: Part::new(ctx, content, ())?,
            inherited: ctx.text_style_reader(owner, TextStyleScope::Ancestors)?,
            metrics: None,
            applied_icon_size: None,
        })
    }

    pub fn markers(&self) -> StateCell<Markers> {
        self.markers.facts()
    }

    pub fn prepare(&mut self, ctx: &mut BuildContext, owner: ElementId) -> Result<()> {
        self.markers.prepare(ctx)?;
        self.inherited.prepare(ctx)?;
        if let Some(metrics) = &self.metrics {
            let size = metrics.get_val().icon;
            if self.applied_icon_size != Some(size) {
                // CSS applies these defaults to nested SVGs. Publish only when the effective
                // size changes, letting authored dimensions and hit policy retain precedence.
                ctx.provide_svg_descendant_defaults(
                    owner,
                    SvgDescendantDefaults {
                        size: Some([size; 2]),
                        flex_shrink: Some(0.0),
                        pointer_events: Some(PointerEvents::None),
                    },
                )?;
                self.applied_icon_size = Some(size);
            }
        }
        Ok(())
    }
}
