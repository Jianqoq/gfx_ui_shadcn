//! Structural popup groups follow physical ancestry and the winning media slot.
use crate::{
    data::{Provider, Reading},
    dialog::Presentation,
    part_index::{Entries, Family as IndexFamily},
};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::StateCell,
};
use std::collections::HashMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Content,
    Header,
    Footer,
    Title,
    Description,
    Media,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Scope {
    pub alert: bool,
    pub small: bool,
    pub wide: bool,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    pub grouped: bool,
    pub small: bool,
    pub wide: bool,
    pub media: bool,
    pub content_media: bool,
}
pub(crate) struct Family;
const MEDIA_SLOT: &str = "alert-dialog-media";

pub(crate) struct Part {
    indexed: crate::part_index::Part<Family>,
    _slot: Option<Provider>,
}
impl std::ops::Deref for Part {
    type Target = crate::part_index::Part<Family>;
    fn deref(&self) -> &Self::Target {
        &self.indexed
    }
}
impl Part {
    pub(crate) fn new(
        ctx: &mut BuildContext,
        root: &impl Widget,
        kind: Kind,
    ) -> gfx_ui::errors::Result<Self> {
        let mut indexed = crate::part_index::Part::<Family>::new(ctx, root, kind)?;
        // A descendant can publish its slot after the parent has prepared this pass.
        if matches!(kind, Kind::Header | Kind::Title) {
            indexed.verify_layout_inputs(ctx)?;
        }
        let name = match kind {
            Kind::Content => None, // Configured by DialogContent for the selected recipe.
            Kind::Header => Some("alert-dialog-header"),
            Kind::Footer => Some("alert-dialog-footer"),
            Kind::Title => Some("alert-dialog-title"),
            Kind::Description => Some("alert-dialog-description"),
            Kind::Media => Some(MEDIA_SLOT),
        };
        let slot = name.map(|s| Provider::slot(ctx, root, s)).transpose()?;
        Ok(Self {
            indexed,
            _slot: slot,
        })
    }
}
impl IndexFamily for Family {
    const NAME: &'static str = "Popup";
    const SLOT_SELECTORS: bool = true;
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        data: &Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        // :has() matches arbitrary authored elements and explicit removals. Looking only
        // for typed Media parts missed both cases and leaked through physical portals.
        if live
            .values()
            .any(|p| p.kind == Kind::Header || p.scope.get().is_some_and(|s| s.alert))
        {
            for (id, _) in data.matching_values(ctx, "slot", &[MEDIA_SLOT]) {
                for ancestor in data.source_ancestors(ctx, id)?.skip(1) {
                    let Some(parent) = live.get(&ancestor) else {
                        continue;
                    };
                    match parent.kind {
                        Kind::Header => facts.get_mut(&ancestor).unwrap().media = true,
                        Kind::Content => {
                            facts.get_mut(&ancestor).unwrap().content_media = true;
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }
        for (&id, entry) in live {
            if entry.kind == Kind::Content {
                continue;
            }
            let group = data
                .source_ancestors(ctx, id)?
                .skip(1)
                .filter_map(|ancestor| live.get(&ancestor))
                .find(|p| p.kind == Kind::Content)
                .and_then(|p| {
                    p.scope
                        .get()
                        .filter(|s| s.alert)
                        .map(|s| (s, facts[&p.id].content_media))
                });
            let own = entry.scope.get();
            let fact = facts.get_mut(&id).unwrap();
            fact.wide = group.map_or_else(|| own.is_some_and(|s| s.wide), |(s, _)| s.wide);
            fact.grouped = group.is_some();
            fact.small = group.is_some_and(|(s, _)| s.small);
            fact.content_media = group.is_some_and(|(_, has)| has);
        }
        Ok(facts)
    }
}
pub(crate) fn bind_content(
    part: &Part,
    presentation: &StateCell<Presentation>,
    viewport: &StateCell<(f32, f32)>,
) {
    let (p, v) = (presentation.clone(), viewport.clone());
    let source = part
        .bindings
        .cell([p.dependency(), v.dependency()], move || Scope {
            alert: p.get_val().is_alert(),
            small: matches!(p.get_val(), Presentation::Alert { small: true }),
            wide: v.get_val().0 >= 640.0,
        });
    part.bind_scope_source(source.as_state());
}
pub(crate) fn bind_part(part: &Part, viewport: &StateCell<f32>) {
    let v = viewport.clone();
    let source = part.bindings.cell([v.dependency()], move || Scope {
        alert: false,
        small: false,
        wide: v.get_val() >= 640.0,
    });
    part.bind_scope_source(source.as_state());
}
pub(crate) fn viewport(root: &mut impl Widget, ctx: &mut BuildContext) -> StateCell<f32> {
    let width = StateCell::new(960.0);
    let value = width.clone();
    root.on_mounted(ctx, move |e| {
        value.set_if_changed(e.window_size()?.0);
        Ok(())
    });
    let value = width.clone();
    root.on_viewport_resize_before_layout(ctx, move |e| {
        value.set_if_changed(e.window_size()?.0);
        Ok(())
    });
    width
}

#[cfg(test)]
mod tests;
