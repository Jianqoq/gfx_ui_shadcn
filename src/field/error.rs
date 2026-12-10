//! Reactive validation feedback with the upstream children/deduplication/list semantics.
use super::typography::{SMALL_LEADING, Typography};
use crate::{
    bindings::Bindings,
    data,
    layout_direction::{LayoutDirection, LayoutDirectionReading, use_layout_direction},
    retained_collection::RetainedCollection,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, Rect, Text},
    layout::StyleExt,
    lib::taffy::LengthPercentageAuto,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::{TextColorReading, TextColorScope, TextStyle, TextWeight},
    var::{Derived, State, StateCell},
};
use std::{collections::HashSet, rc::Rc};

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
    List(Vec<ErrorItem>),
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ErrorItem {
    index: usize,
    text: String,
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
        // The browser keys rows by their deduplicated index before it skips absent or empty
        // messages. Visible rows keep that identity when the text changes or a gap opens.
        Content::List(
            unique
                .into_iter()
                .enumerate()
                .filter_map(|(index, message)| {
                    let text = message.as_ref().filter(|text| !text.is_empty())?;
                    Some(ErrorItem {
                        index,
                        text: text.clone(),
                    })
                })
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
    fn configure(
        &mut self,
        item: State<ErrorItem>,
        marker: &StateCell<bool>,
        color: &State<Option<Brush>>,
        direction: &StateCell<Option<LayoutDirection>>,
    ) {
        let text = self
            .bindings
            .value([item.dependency()], move || item.get_ref().text.clone());
        let ink = color.clone();
        let color = self.bindings.value([ink.dependency()], move || {
            ink.get_ref()
                .clone()
                .unwrap_or(Brush::Solid(Color::TRANSPARENT))
        });
        let gutter = |side| {
            let direction = direction.clone();
            self.bindings.cell([direction.dependency()], move || {
                if direction.get_val().unwrap_or_default() == side {
                    LengthPercentageAuto::length(-16.0)
                } else {
                    LengthPercentageAuto::auto()
                }
            })
        };
        self.root
            .color(Color::TRANSPARENT)
            .width(pct(100.0))
            .min_width(px(0.0))
            .semantic_role(SemanticRole::ListItem)
            .accessible_name(&text);
        self.bullet
            .visible(marker)
            .color(&color)
            .width(px(5.0))
            .height(px(5.0))
            .position(absolute())
            // The outside disc follows inline start. The list's ml-4 remains physical.
            .inset_left(&gutter(LayoutDirection::Ltr))
            .inset_right(&gutter(LayoutDirection::Rtl))
            .inset_top(px(8.0))
            .border_radius(BorderRadius::all(2.5));
        self.bullet.exclude_from_semantics();
        self.message
            .text(&text)
            .width(pct(100.0))
            .min_width(px(0.0));
    }
}
#[component(hierarchy:root {text list custom},initialize:initialize,prepare:prepare)]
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
    #[default(Derived::new(Vec::new()))]
    messages: Derived<Vec<ErrorItem>>,
    #[default(Typography::default())]
    typography: Typography,
    #[default(None)]
    marker_ink: Option<TextColorReading>,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
    #[default(StateCell::default())]
    has_markers: StateCell<bool>,
    #[default(None)]
    collection: Option<RetainedCollection<ErrorItem>>,
    #[default(None)]
    labelable: Option<super::labelable::Member>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(StateCell::default())]
    present: StateCell<bool>,
    #[default(None)]
    _source: Option<(data::Provider, data::Presence)>,
}
impl FieldError {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_ref();
        self._source = Some((
            data::Provider::slot(ctx, root, "field-error")?,
            data::Presence::new(ctx, root, &self.present)?,
        ));
        self.root.visible(&self.present);
        self.labelable = Some(super::labelable::Member::attach(
            ctx,
            self.root.as_ref(),
            super::labelable::Role::Message,
            false,
        )?);
        self.typography.attach(ctx, self.id())?;
        let read_ink = ctx.text_color_reader(self.id(), TextColorScope::SelfAndAncestors)?;
        let ink = read_ink.source();
        self.marker_ink = Some(read_ink);
        let reading = use_layout_direction(ctx, self.root.as_ref())?;
        let direction = reading.source();
        self.direction = Some(reading);
        let markers = self.has_markers.clone();
        self.collection = Some(RetainedCollection::mount::<ErrorLine>(
            ctx,
            &mut self.list,
            self.messages.as_state().clone(),
            Rc::new(|left, right| left.index == right.index),
            move |line, _, item| {
                line.configure(item.value, &markers, &ink, &direction);
                Ok(())
            },
        )?);
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.marker_ink.as_ref().unwrap().prepare(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }

    pub fn configure(
        &mut self,
        _ctx: &mut BuildContext,
        theme: &Theme,
        state: &FieldErrorState,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_list(theme, state, ListPresentation::Recipe)
    }

    pub(crate) fn configure_messages(
        &mut self,
        _ctx: &mut BuildContext,
        theme: &Theme,
        state: &FieldErrorState,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_list(theme, state, ListPresentation::Authored)
    }

    fn configure_list(
        &mut self,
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
        // A source render-null alert has no selector membership, including caller data aliases.
        let present = self.present.clone();
        self.bindings.watch(visible.as_state(), move |visible| {
            present.set_if_changed(visible)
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
            .semantic_role(SemanticRole::Alert);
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
            .semantic_role(SemanticRole::Label)
            .accessible_name(&text)
            .width(pct(100.0))
            .min_width(px(0.0));
        let tokens = theme.tokens.clone();
        self.typography
            .bind(&self.bindings, [tokens.dependency()], move || TextStyle {
                font_size: Some(14.0),
                line_height: Some(SMALL_LEADING),
                weight: Some(TextWeight::NORMAL),
                color: Some(Brush::Solid(tokens.get_val().destructive)),
                ..Default::default()
            });
        self.has_markers
            .set_if_changed(list == ListPresentation::Recipe);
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
        // Keep the collection and its committed identities across reconfiguration. Only the
        // model bindings are replaced, while exiting the list branch publishes an empty range.
        let messages = self.messages.clone();
        self.bindings.on_retire(move || messages.clear_bindings());
        self.messages.bind_state(&content, |content| match content {
            Content::List(messages) => messages.clone(),
            _ => Vec::new(),
        });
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
            Content::List(vec![row(0, "A"), row(1, "A")])
        );
    }
    fn row(index: usize, text: &str) -> ErrorItem {
        ErrorItem {
            index,
            text: text.into(),
        }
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
            Content::List(vec![row(0, "A"), row(1, "B")])
        );
        assert_eq!(
            resolve(&messages(&[None, Some("A")]), None, false),
            Content::List(vec![row(1, "A")])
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
    fn field_error_rows_keep_deduplicated_slot_identity_until_the_slot_disappears() {
        use gfx_ui::testing::{settled_semantic_snapshot, with_build_context};

        with_build_context(|ctx| {
            let mut field = FieldError::build(ctx).unwrap();
            let state =
                FieldErrorState::new(messages(&[Some("A"), Some("A"), Some("B"), Some("C")]));
            field.configure(ctx, &Theme::default(), &state).unwrap();
            let list = |ctx: &mut BuildContext, field: &mut FieldError, expected: &[&str]| {
                let snapshot = settled_semantic_snapshot(field, ctx, (240., 128.)).unwrap();
                let names: Vec<_> = snapshot
                    .nodes
                    .iter()
                    .filter(|node| node.role == SemanticRole::ListItem)
                    .map(|node| node.name.as_deref().unwrap())
                    .collect();
                assert_eq!(names, expected);
                field.list.child_ids().collect::<Vec<_>>()
            };

            let original = list(ctx, &mut field, &["A", "B", "C"]);
            state
                .errors
                .set(messages(&[Some("C"), Some("A"), Some("B")]));
            assert_eq!(list(ctx, &mut field, &["C", "A", "B"]), original);

            state.errors.set(messages(&[None, Some("A"), Some("B")]));
            assert_eq!(list(ctx, &mut field, &["A", "B"]), original[1..]);

            state.errors.set(messages(&[Some(""), Some("C"), None]));
            assert_eq!(list(ctx, &mut field, &["C"]), original[1..2]);

            state.errors.set(messages(&[None, Some("")]));
            assert!(list(ctx, &mut field, &[]).is_empty());
            state.errors.set(messages(&[Some("C"), Some("D")]));
            let restored = list(ctx, &mut field, &["C", "D"]);
            assert!(restored.iter().all(|id| !original.contains(id)));

            state.children.set(Some("Custom text".into()));
            assert!(list(ctx, &mut field, &[]).is_empty());
            state.children.set(None);
            let remounted = list(ctx, &mut field, &["C", "D"]);
            assert!(remounted.iter().all(|id| !restored.contains(id)));

            let authored = FieldErrorState::new(messages(&[Some("Authored"), Some("Authored")]));
            field
                .configure_messages(ctx, &Theme::default(), &authored)
                .unwrap();
            assert_eq!(list(ctx, &mut field, &["Authored", "Authored"]), remounted);
            state.errors.set(messages(&[Some("Retired source")]));
            assert_eq!(list(ctx, &mut field, &["Authored", "Authored"]), remounted);
            authored
                .errors
                .set(messages(&[Some("Latest"), Some("Authored")]));
            assert_eq!(list(ctx, &mut field, &["Latest", "Authored"]), remounted);
        });
    }

    #[test]
    fn list_markers_use_the_browser_outside_marker_gutter() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut line = ErrorLine::build(ctx).unwrap();
            let direction = StateCell::new(None);
            line.configure(
                State::new(row(0, "An error")),
                &StateCell::new(true),
                &State::new(Some(Brush::Solid(Color::BLACK))),
                &direction,
            );
            let id = line.bullet.id();
            for flow in [None, Some(LayoutDirection::Rtl), Some(LayoutDirection::Ltr)] {
                direction.set(flow);
                gfx_ui::testing::semantic_snapshot(&mut *line, ctx, (240.0, 100.0)).unwrap();
                let row = line.root.get_base().world_bounds();
                let marker = line.bullet.get_base().world_bounds();
                if flow == Some(LayoutDirection::Rtl) {
                    assert_eq!(marker.x1, row.x1 + 16.0);
                } else {
                    assert_eq!(marker.x0, row.x0 - 16.0);
                }
                assert_eq!(marker.y0, row.y0 + 8.0);
                assert_eq!(marker.width(), 5.0);
                assert_eq!(marker.height(), 5.0);
                assert_eq!(line.bullet.id(), id);
            }
        });
    }
}
