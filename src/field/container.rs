//! Structural parts retain arbitrary children and react to the actual container width.
use super::{
    ControlKind, FieldContext, FieldGroupContext, FieldLegend, FieldProps, FieldSetContext,
    FieldState, GroupKind, Orientation,
    children::{CONTENT_SLOT, ChildLayout},
    typography::{SNUG_LEADING, Typography},
};
use crate::{
    bindings::Bindings, data, scoped, style::Style, text_field::TextControl, theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect},
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentage, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::TextStyle,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};
fn gap(
    scope: &Bindings,
    theme: &Theme,
    nova: f32,
    vega: f32,
) -> gfx_ui::var::DerivedCell<LengthPercentage> {
    let style = theme.style.clone();
    scope.cell([style.dependency()], move || {
        LengthPercentage::length(if style.get_val() == Style::Nova {
            nova
        } else {
            vega
        })
    })
}
#[component(hierarchy:root {legend content},initialize:initialize,prepare:prepare)]
pub struct FieldSet {
    #[child]
    pub root: Rect,
    /// The first legend stays operable while the remaining fieldset is disabled.
    #[child]
    pub legend: FieldLegend,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(FieldSetContext::default())]
    context: FieldSetContext,
    #[default(None)]
    availability: Option<crate::fieldset::Scope>,
    #[default(None)]
    _source: Option<[data::Provider; 2]>,
}
impl FieldSet {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self._source = Some([
            data::Provider::slot(ctx, self.root.as_ref(), "field-set")?,
            data::Provider::children_host(ctx, self.content.as_ref())?,
        ]);
        self.legend.visible(false);
        self.bindings.attach(ctx, self.id())?;
        self.availability = Some(crate::fieldset::Scope::new(
            ctx,
            self.root.as_ref(),
            self.content.as_ref(),
        )?);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> &FieldSetContext {
        &self.context
    }
    pub fn configure(
        &mut self,
        theme: &Theme,
        disabled: Option<&StateCell<bool>>,
        kind: GroupKind,
    ) {
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Group)
            .semantic_labelled_by([self.legend.id()]);
        // Browser fieldset lays its first legend outside the anonymous flex content box.
        // Applying its gap between legend and content would add an incorrect extra 16/24px.
        self.content
            .flex_direction(flex_column())
            .width(pct(100.0))
            .gap(&gap(
                &self.bindings,
                theme,
                if kind == GroupKind::Default {
                    16.0
                } else {
                    12.0
                },
                if kind == GroupKind::Default {
                    24.0
                } else {
                    12.0
                },
            ));
        let disabled = disabled.cloned().unwrap_or_default();
        let inherited = self.availability.as_ref().unwrap().inherited();
        let combined = self
            .bindings
            .cell([disabled.dependency(), inherited.dependency()], move || {
                disabled.get_val() || inherited.get_val()
            });
        let output = self.context.disabled.clone();
        let descendants = self.availability.as_ref().unwrap().descendants();
        let current = combined.as_state().clone();
        self.availability
            .as_ref()
            .unwrap()
            .publish_disabled(&self.bindings, &current);
        let source = current.clone();
        let active = Rc::new(Cell::new(true));
        let live = active.clone();
        self.bindings.on_retire(move || live.set(false));
        self.bindings.watch(&source, move |value| {
            // Descendant signals can reverse/rebind this fieldset while propagation is running.
            // Publish only the still-current value, after input state, with no later stale writes.
            // HTML FieldSet disables native controls, not arbitrary span/div descendants.
            // Native readers resolve this scope; actual portals establish their own boundary.
            descendants.set_if_changed(crate::fieldset::Disabled(value));
            if active.get() && current.get_val() == value {
                output.set_if_changed(value);
            }
        });
    }
}
const RESPONSIVE_ROW_WIDTH: f32 = 448.0;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct ResponsiveRow(bool);

#[component(hierarchy:root,initialize:initialize)]
pub struct FieldGroup {
    #[child]
    pub root: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(FieldGroupContext::default())]
    context: FieldGroupContext,
    #[default(None)]
    row: Option<scoped::Provider<ResponsiveRow>>,
    #[default(None)]
    _slot: Option<data::Provider>,
}
impl FieldGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self._slot = Some(data::Provider::slot(
            ctx,
            self.root.as_ref(),
            "field-group",
        )?);
        self.row = Some(scoped::Provider::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    pub fn context(&self) -> &FieldGroupContext {
        &self.context
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        kind: GroupKind,
        nested: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        let (nova, vega) = if kind == GroupKind::Checkbox {
            (12.0, 12.0)
        } else if nested {
            (16.0, 16.0)
        } else {
            (20.0, 28.0)
        };
        self.root
            .color(Color::TRANSPARENT)
            .default_width(pct(100.0))
            .contain_inline_size(true)
            .flex_direction(flex_column())
            .gap(&gap(&self.bindings, theme, nova, vega));
        let width = self.context.inline_size.clone();
        let row = self.row.as_ref().unwrap().value();
        let id = self.id();
        self.root.on_layout_update(ctx, move |e| {
            let size = e.taffy_layout(id)?.content_box_width();
            width.set_if_changed(size);
            row.set_if_changed(ResponsiveRow(size >= RESPONSIVE_ROW_WIDTH));
            Ok(())
        });
        Ok(())
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct FieldContent {
    #[child]
    pub root: Rect,
    #[default(None)]
    _slot: Option<data::Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl FieldContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self._slot = Some(data::Provider::slot(ctx, self.root.as_ref(), CONTENT_SLOT)?);
        ctx.provide_default_text_style(
            self.id(),
            TextStyle {
                line_height: Some(SNUG_LEADING),
                ..Default::default()
            },
        )?;
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(&mut self, theme: &Theme) {
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_column())
            .flex(1.0)
            .min_width(px(0.0))
            .gap(&gap(&self.bindings, theme, 2.0, 4.0));
    }
}
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Field {
    #[child]
    pub root: Rect,
    #[default(None)]
    _data: Option<crate::data::Provider>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(FieldContext::default())]
    context: FieldContext,
    #[default(StateCell::default())]
    orientation: StateCell<Option<Orientation>>,
    #[default(Typography::default())]
    typography: Typography,
    #[default(None)]
    children: Option<ChildLayout>,
    #[default(None)]
    nearest_row: Option<scoped::Reading<ResponsiveRow>>,
}
impl Field {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_ref();
        let provider = data::Provider::new(ctx, root)?;
        provider.set_named_group(data::source::NamedGroup::Field);
        let source_bindings = Bindings::default();
        source_bindings.attach(ctx, root.id())?;
        let orientation = self.orientation.clone();
        let disabled = self.context.disabled.clone();
        let invalid = self.context.invalid.clone();
        let attributes = source_bindings.value(
            [
                orientation.dependency(),
                disabled.dependency(),
                invalid.dependency(),
            ],
            move || {
                let orientation = match orientation.get_val().unwrap_or_default() {
                    Orientation::Vertical => "vertical",
                    Orientation::Horizontal => "horizontal",
                    Orientation::Responsive => "responsive",
                };
                let mut attributes = data::Attributes::default()
                    .with("slot", "field")
                    .with("orientation", orientation);
                if disabled.get_val() {
                    attributes = attributes.with("disabled", "true");
                }
                if invalid.get_val() {
                    attributes = attributes.with("invalid", "true");
                }
                attributes
            },
        );
        provider.bind(ctx, attributes.as_state())?;
        self._data = Some(provider);
        self.nearest_row = Some(scoped::Reading::new_source_ancestor(ctx, root)?);

        self.children = Some(ChildLayout::new(ctx, root, &self.context)?);
        self.typography.attach(ctx, self.id())?;
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if self.orientation.get_val() == Some(Orientation::Responsive) {
            self.nearest_row.as_ref().unwrap().prepare(ctx)?;
        }
        self.children.as_ref().unwrap().prepare(ctx)
    }
    pub fn context(&self) -> &FieldContext {
        &self.context
    }
    pub fn configure(&mut self, theme: &Theme, state: &FieldState, props: FieldProps<'_>) {
        self.bindings.clear();
        let local = state.disabled.clone();
        let parent = props
            .fieldset
            .map(|c| c.disabled.clone())
            .unwrap_or_default();
        let combined = self
            .bindings
            .cell([local.dependency(), parent.dependency()], move || {
                local.get_val() || parent.get_val()
            });
        let output = self.context.disabled.clone();
        // Field is a div with data-disabled styling, not a native disabled container.
        // Only explicitly context-bound controls consume this authored flag; arbitrary
        // descendants keep their own availability and actual FieldSet ancestry.
        self.bindings.watch(combined.as_state(), move |disabled| {
            output.set_if_changed(disabled)
        });
        let output = self.context.invalid.clone();
        self.bindings
            .watch(&state.invalid, move |v| output.set_if_changed(v));
        let orientation = props.orientation;
        self.orientation.set_if_changed(Some(orientation));
        self.children
            .as_ref()
            .unwrap()
            .configure(orientation, props.has_content);
        let horizontal = match orientation {
            Orientation::Horizontal => self.bindings.cell([], || true),
            Orientation::Vertical => self.bindings.cell([], || false),
            Orientation::Responsive => {
                if let Some(group) = props.group {
                    let width = group.inline_size.clone();
                    self.bindings.cell([width.dependency()], move || {
                        width.get_val() >= RESPONSIVE_ROW_WIDTH
                    })
                } else {
                    let nearest = self.nearest_row.as_ref().unwrap().value();
                    self.bindings
                        .cell([nearest.dependency()], move || nearest.get_val().0)
                }
            }
        };
        let output = self.context.horizontal.clone();
        self.bindings
            .watch(horizontal.as_state(), move |v| output.set_if_changed(v));
        let h = self.context.horizontal.clone();
        let direction = self.bindings.cell([h.dependency()], move || {
            if h.get_val() {
                flex_row()
            } else {
                flex_column()
            }
        });
        let h = self.context.horizontal.clone();
        let has_content = self.context.has_content.clone();
        let alignment = self
            .bindings
            .cell([h.dependency(), has_content.dependency()], move || {
                if !h.get_val() {
                    gfx_ui::lib::taffy::AlignItems::STRETCH
                } else if has_content.get_val() {
                    align_start()
                } else {
                    align_center()
                }
            });
        self.root
            .color(Color::TRANSPARENT)
            .default_width(pct(100.0))
            .flex_direction(&direction)
            .align_items(&alignment)
            .gap(&gap(&self.bindings, theme, 8.0, 12.0))
            .semantic_role(SemanticRole::Group)
            .semantic_invalid(&self.context.invalid);
        if props.inside_label {
            self.root.pad(&gap(&self.bindings, theme, 10.0, 12.0));
        } else {
            self.root.pad(px(0.0));
        }
        let t = theme.tokens.clone();
        let invalid = self.context.invalid.clone();
        let ink = self
            .bindings
            .cell([t.dependency(), invalid.dependency()], move || {
                let invalid = invalid.get_val();
                let colors = t.get_val();
                (
                    invalid,
                    if invalid {
                        colors.destructive
                    } else {
                        colors.foreground
                    },
                )
            });
        let output = self.context.foreground.clone();
        self.bindings.watch(ink.as_state(), move |(_, color)| {
            output.set_if_changed(color)
        });
        // Only data-invalid supplies a Field declaration; valid custom content inherits
        // the application's foreground, even when the explicit control context uses theme ink.
        self.typography
            .bind(&self.bindings, [ink.dependency()], move || {
                let (invalid, color) = ink.get_val();
                TextStyle {
                    color: invalid.then_some(Brush::Solid(color)),
                    ..Default::default()
                }
            });
    }
    /// Native equivalent of the Field's direct-control width and checkbox/radio alignment selectors.
    /// Apply caller-specific widths afterwards, just as inline styles override source classes.
    pub fn style_control<W: Widget + StyleExt>(&self, control: &mut W, kind: ControlKind) {
        let checkable = matches!(kind, ControlKind::Checkbox | ControlKind::Radio);
        let h = self.context.horizontal.clone();
        control.default_width(&self.bindings.cell([h.dependency()], move || {
            if !h.get_val() {
                Dimension::percent(1.0)
            } else if checkable {
                Dimension::length(16.0)
            } else {
                Dimension::auto()
            }
        }));
        if checkable {
            let h = self.context.horizontal.clone();
            let content = self.context.has_content.clone();
            control.margin_top(&self.bindings.cell(
                [h.dependency(), content.dependency()],
                move || {
                    LengthPercentageAuto::length(if h.get_val() && content.get_val() {
                        1.0
                    } else {
                        0.0
                    })
                },
            ));
        }
    }
    pub fn style_text_control(&self, control: &mut TextControl) {
        self.style_control(control, ControlKind::Text);
        let color = self.context.foreground.clone();
        let paint = self
            .bindings
            .value([color.dependency()], move || Brush::Solid(color.get_val()));
        control.text.color(&paint);
        control.caret.color(&paint);
    }
}
