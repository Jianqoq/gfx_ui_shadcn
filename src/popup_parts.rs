//! Structural popup groups: content size/breakpoint and real Media descendants, not fixture flags.
use crate::{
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
pub(crate) type Part = crate::part_index::Part<Family>;
impl IndexFamily for Family {
    const NAME: &'static str = "Popup";
    type Kind = Kind;
    type Scope = Scope;
    type Facts = Facts;
    fn compute(
        ctx: &BuildContext,
        live: &Entries<Self>,
        _data: &crate::data::Reading,
    ) -> gfx_ui::errors::Result<HashMap<ElementId, Facts>> {
        let mut facts: HashMap<_, _> = live.keys().map(|&id| (id, Facts::default())).collect();
        for (&id, entry) in live {
            let mut group = None;
            if entry.kind == Kind::Content {
                continue;
            }
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                let Some(parent) = live.get(&ancestor.id()) else {
                    continue;
                };
                if entry.kind == Kind::Media {
                    if parent.kind == Kind::Header {
                        facts.get_mut(&parent.id).unwrap().media = true;
                    }
                    if parent.kind == Kind::Content {
                        facts.get_mut(&parent.id).unwrap().content_media = true;
                    }
                }
                if parent.kind == Kind::Content {
                    group = parent
                        .scope
                        .get()
                        .filter(|s| s.alert)
                        .map(|scope| (parent.id, scope));
                    break; // Each popup is a separate physical portal, even if logically nested.
                }
            }
            let own = entry.scope.get();
            let fact = facts.get_mut(&id).unwrap();
            fact.wide = group.map_or_else(|| own.is_some_and(|s| s.wide), |(_, s)| s.wide);
            fact.grouped = group.is_some();
            fact.small = group.is_some_and(|(_, s)| s.small);
        }
        // Content-wide :has(media) applies even when the media is nested below another wrapper.
        for (&id, entry) in live {
            if entry.kind == Kind::Content {
                continue;
            }
            for ancestor in ctx.tree.node(id)?.ancestors().skip(1) {
                if let Some(parent) = live.get(&ancestor.id())
                    && parent.kind == Kind::Content
                {
                    if parent.scope.get().is_some_and(|s| s.alert) {
                        let has = facts[&parent.id].content_media;
                        facts.get_mut(&entry.id).unwrap().content_media = has;
                    }
                    break;
                }
            }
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
