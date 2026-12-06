//! Reactive validation feedback with the upstream children/deduplication/list semantics.
use crate::{
    bindings::Bindings,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::TextWeight,
    var::{State, StateCell},
};
use std::collections::HashSet;

/// `None` represents a missing error/message, as in the official optional error records.
/// A nonempty textual child or caller-owned custom content takes precedence over `errors`.
#[derive(Clone, Default)]
pub struct FieldErrorState {
    pub errors: State<Vec<Option<String>>>,
    pub children: State<Option<String>>,
    pub has_custom_content: StateCell<bool>,
}
impl FieldErrorState {
    pub fn new(errors: Vec<Option<String>>) -> Self {
        Self {
            errors: State::new(errors),
            ..Default::default()
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
enum Content {
    Hidden,
    Text(String),
    List(Vec<String>),
    Custom,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum ListPresentation {
    Recipe,
    Authored,
}

fn resolve(
    errors: &[Option<String>],
    children: Option<&str>,
    custom: bool,
    list: ListPresentation,
) -> Content {
    if custom {
        return Content::Custom;
    }
    if let Some(text) = children.filter(|s| !s.is_empty()) {
        return Content::Text(text.to_owned());
    }
    let unique: Vec<_> = if list == ListPresentation::Authored {
        errors.iter().collect()
    } else {
        let mut seen = HashSet::new();
        errors.iter().filter(|m| seen.insert(*m)).collect()
    };
    if unique.len() <= 1 {
        unique
            .first()
            .and_then(|m| m.as_deref())
            .filter(|s| !s.is_empty())
            .map_or(Content::Hidden, |text| Content::Text(text.to_owned()))
    } else {
        // Undefined/empty messages are distinct deduplication keys, but never produce list items.
        // The official list can therefore contain one (or zero) visible messages after deduplication.
        Content::List(
            unique
                .into_iter()
                .filter_map(|m| m.as_deref())
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect(),
        )
    }
}
#[component(hierarchy:root {bullet message},initialize:initialize)]
struct ErrorLine {
    #[child]
    root: Rect,
    #[child]
    bullet: Rect,
    #[child]
    message: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl ErrorLine {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    fn configure(&mut self, theme: &Theme, message: &str, list: ListPresentation) {
        self.bindings.clear();
        let t = theme.tokens.clone();
        let color = self.bindings.value([t.dependency()], move || {
            Brush::Solid(t.get_val().destructive)
        });
        self.root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .semantic_role(SemanticRole::ListItem)
            .accessible_name(message);
        self.bullet
            .visible(list == ListPresentation::Recipe)
            .color(&color)
            .width(px(4.0))
            .height(px(4.0))
            .position(absolute())
            // CSS list-style-position:outside places the marker before the list's 16px indent.
            .inset_left(px(-16.0))
            .inset_top(px(8.0))
            .border_radius(BorderRadius::all(2.0));
        self.bullet.exclude_from_semantics();
        self.message
            .text(message.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL)
            .width(pct(100.0))
            .min_width(px(0.0))
            .color(&color);
    }
}
#[component(hierarchy:root {text list custom},initialize:initialize)]
pub struct FieldError {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    /// Model-owned error rows; use `custom` for caller-owned content.
    #[child]
    pub list: DynChildren,
    /// Retained caller-owned content, shown when `has_custom_content` is true.
    #[child]
    pub custom: DynSlot,
    #[default(None)]
    labelable: Option<super::labelable::Member>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl FieldError {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.labelable = Some(super::labelable::Member::attach(
            ctx,
            self.root.as_ref(),
            super::labelable::Role::Message,
            false,
        )?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &FieldErrorState,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_list(ctx, theme, state, ListPresentation::Recipe)
    }

    pub(crate) fn configure_messages(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &FieldErrorState,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_list(ctx, theme, state, ListPresentation::Authored)
    }

    fn configure_list(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &FieldErrorState,
        list: ListPresentation,
    ) -> gfx_ui::errors::Result<()> {
        self.bindings.clear();
        let errors = state.errors.clone();
        let children = state.children.clone();
        let custom = state.has_custom_content.clone();
        let content = self.bindings.value(
            [
                errors.dependency(),
                children.dependency(),
                custom.dependency(),
            ],
            move || {
                resolve(
                    &errors.get_ref(),
                    children.get_ref().as_deref(),
                    custom.get_val(),
                    list,
                )
            },
        );
        let content = content.as_state().clone();
        let source = content.clone();
        let visible = self.bindings.cell([source.dependency()], move || {
            !matches!(&*source.get_ref(), Content::Hidden)
        });
        let labelable = self.labelable.as_ref().unwrap();
        if list == ListPresentation::Authored {
            labelable.bind_active(&self.bindings, visible.as_state());
        } else {
            labelable.set_active(false);
        }
        self.root
            .color(Color::TRANSPARENT)
            .default_width(pct(100.0))
            .min_width(px(0.0))
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Alert)
            .visible(&visible);
        let source = content.clone();
        let text = self.bindings.value([source.dependency()], move || {
            if let Content::Text(text) = &*source.get_ref() {
                text.clone()
            } else {
                String::new()
            }
        });
        let source = content.clone();
        self.text
            .visible(&self.bindings.cell([source.dependency()], move || {
                matches!(&*source.get_ref(), Content::Text(_))
            }))
            .text(&text)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL)
            .semantic_role(SemanticRole::Label)
            .accessible_name(&text)
            .width(pct(100.0))
            .min_width(px(0.0));
        let t = theme.tokens.clone();
        self.text
            .color(self.bindings.value([t.dependency()], move || {
                Brush::Solid(t.get_val().destructive)
            }));
        let source = content.clone();
        self.list
            .visible(&self.bindings.cell([source.dependency()], move || {
                matches!(&*source.get_ref(), Content::List(_))
            }))
            .flex_direction(flex_column())
            .gap(px(if list == ListPresentation::Recipe {
                4.0
            } else {
                0.0
            }))
            .margin_left(px(if list == ListPresentation::Recipe {
                16.0
            } else {
                0.0
            }))
            .min_width(px(0.0))
            .semantic_role(SemanticRole::List);
        let source = content.clone();
        self.custom
            .visible(&self.bindings.cell([source.dependency()], move || {
                matches!(&*source.get_ref(), Content::Custom)
            }));
        let source = content.clone();
        let messages = self.bindings.value([source.dependency()], move || {
            if let Content::List(messages) = &*source.get_ref() {
                messages.clone()
            } else {
                Vec::new()
            }
        });
        let handle = self.list.handle();
        let theme = theme.clone();
        let source = messages.as_state().clone();
        let apply = move || -> anyhow::Result<()> {
            let mut batch = handle.batch();
            batch.clear()?;
            for message in source.get_ref().iter() {
                let message = message.clone();
                let theme = theme.clone();
                batch.push_with::<ErrorLine, _>(move |line, _| {
                    line.configure(&theme, &message, list);
                    Ok(())
                })?;
            }
            handle.submit(batch)?;
            Ok(())
        };
        apply()?;
        // Text-only and theme updates never rebuild list items. Fallible observer work reaches
        // the renderer's owner-scoped frame channel instead of being discarded.
        let reporter = ctx.error_reporter();
        let watcher = messages.watch(move || match apply() {
            Ok(()) => reporter.clear(),
            Err(error) => reporter.report(error),
        });
        self.bindings.on_retire(move || drop(watcher));
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn resolve(errors: &[Option<String>], children: Option<&str>, custom: bool) -> Content {
        super::resolve(errors, children, custom, ListPresentation::Recipe)
    }

    #[test]
    fn base_field_messages_follow_authored_child_list_order_without_recipe_deduplication() {
        assert_eq!(
            super::resolve(
                &messages(&[Some("A"), Some("A")]),
                None,
                false,
                ListPresentation::Authored
            ),
            Content::List(vec!["A".into(), "A".into()])
        );
    }
    fn messages(values: &[Option<&str>]) -> Vec<Option<String>> {
        values.iter().map(|v| v.map(str::to_owned)).collect()
    }
    #[test]
    fn content_precedence_and_empty_optional_messages_match_the_upstream_memo() {
        assert_eq!(resolve(&[], None, false), Content::Hidden);
        assert_eq!(
            resolve(&messages(&[None, None]), None, false),
            Content::Hidden
        );
        assert_eq!(
            resolve(&messages(&[Some("")]), None, false),
            Content::Hidden
        );
        assert_eq!(
            resolve(&messages(&[Some("A"), Some("A")]), None, false),
            Content::Text("A".into())
        );
        assert_eq!(
            resolve(&messages(&[Some("A"), Some("B"), Some("A")]), None, false),
            Content::List(vec!["A".into(), "B".into()])
        );
        assert_eq!(
            resolve(&messages(&[None, Some("A")]), None, false),
            Content::List(vec!["A".into()])
        );
        assert_eq!(
            resolve(&messages(&[None, Some("")]), None, false),
            Content::List(vec![])
        );
        assert_eq!(
            resolve(&messages(&[Some("A")]), Some(""), false),
            Content::Text("A".into())
        );
        assert_eq!(
            resolve(&messages(&[Some("A")]), Some("  "), false),
            Content::Text("  ".into())
        );
        assert_eq!(
            resolve(&messages(&[Some("A")]), Some("Child"), false),
            Content::Text("Child".into())
        );
        assert_eq!(
            resolve(&messages(&[Some("A")]), Some("Child"), true),
            Content::Custom
        );
    }
    #[test]
    fn list_markers_use_the_browser_outside_marker_gutter() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut line = ErrorLine::build(ctx).unwrap();
            line.configure(&Theme::default(), "An error", ListPresentation::Recipe);
            gfx_ui::testing::semantic_snapshot(&mut *line, ctx, (240.0, 100.0)).unwrap();
            let row = line.root.get_base().world_bounds();
            let marker = line.bullet.get_base().world_bounds();
            assert_eq!(marker.x0, row.x0 - 16.0);
            assert_eq!(marker.y0, row.y0 + 8.0);
            assert_eq!(marker.width(), 4.0);
            assert_eq!(marker.height(), 4.0);
        });
    }
}
