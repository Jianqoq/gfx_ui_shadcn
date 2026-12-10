//! Standalone textual Field parts; custom content remains caller-owned.
use super::{
    FieldContext, FieldTextProps,
    typography::{SMALL_LEADING, Typography},
};
use crate::{bindings::Bindings, data, prose::ProseScope, style::Style, theme::Theme};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    ids::ElementId,
    layout::StyleExt,
    lib::taffy::{Display, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextAlign, TextColorReading, TextColorScope, TextLineHeight, TextStyle, TextWeight},
    var::{State, StateCell},
};
use std::{cell::Cell, rc::Rc};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LegendVariant {
    #[default]
    Legend,
    Label,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DescriptionPosition {
    /// Resolve the source's margin from surrounding elements.
    #[default]
    Auto,
    /// Use a zero top margin, independent of surrounding elements.
    Normal,
    /// Use the penultimate-child margin explicitly.
    BeforeFinalSibling,
    /// Use the adjacent-legend margin explicitly.
    AfterLegend,
}
#[derive(Default)]
struct CaptionTypography {
    recipe: Typography,
    inherited: Option<TextColorReading>,
}

impl CaptionTypography {
    fn attach(
        &mut self,
        ctx: &mut BuildContext,
        owner: gfx_ui::ids::ElementId,
    ) -> gfx_ui::errors::Result<()> {
        self.recipe.attach(ctx, owner)?;
        self.inherited = Some(ctx.text_color_reader(owner, TextColorScope::Ancestors)?);
        Ok(())
    }

    fn prepare(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<()> {
        self.inherited.as_ref().unwrap().prepare(ctx)?;
        Ok(())
    }

    fn bind(&self, bindings: &Bindings, theme: &Theme, size: f32, leading: TextLineHeight) {
        let inherited = self.inherited.as_ref().unwrap().source();
        let tokens = theme.tokens.clone();
        // The browser gets its foreground from the real ancestor. Standalone native
        // callers without a surrounding text theme still get configured theme ink.
        self.recipe.bind(
            bindings,
            [inherited.dependency(), tokens.dependency()],
            move || TextStyle {
                font_size: Some(size),
                line_height: Some(leading),
                weight: Some(TextWeight::MEDIUM),
                color: inherited
                    .get_ref()
                    .is_none()
                    .then(|| Brush::Solid(tokens.get_val().foreground)),
                ..Default::default()
            },
        );
    }
}

#[component(hierarchy:root {text content},initialize:initialize,prepare:prepare)]
pub struct FieldLegend {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(CaptionTypography::default())]
    typography: CaptionTypography,
    #[default(State::default())]
    source_attributes: State<data::Attributes>,
    #[default(StateCell::default())]
    present: StateCell<bool>,
    #[default(None)]
    _source: Option<(data::Provider, data::Presence)>,
}
impl FieldLegend {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.as_ref();
        let slot = data::Provider::new(ctx, root)?;
        slot.bind(ctx, &self.source_attributes)?;
        self._source = Some((slot, data::Presence::new(ctx, root, &self.present)?));
        self.typography.attach(ctx, self.id())?;
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.typography.prepare(ctx)
    }
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        variant: LegendVariant,
    ) {
        let props = props.into();
        let text = props.text;
        self.content.visible(props.custom).display(if props.custom {
            Display::Flex
        } else {
            Display::None
        });
        self.bindings.clear();
        let style = theme.style.clone();
        self.root
            .color(Color::TRANSPARENT)
            .visible(!text.is_empty() || props.custom)
            .default_width(gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_direction(flex_row())
            .semantic_role(SemanticRole::Label)
            .accessible_name(text)
            .margin_bottom(&self.bindings.cell([style.dependency()], move || {
                LengthPercentageAuto::length(if style.get_val() == Style::Nova {
                    6.0
                } else {
                    12.0
                })
            }));
        let (size, leading) = match variant {
            LegendVariant::Legend => (16.0, TextLineHeight::Multiple(1.5)),
            LegendVariant::Label => (14.0, SMALL_LEADING),
        };
        self.typography.bind(&self.bindings, theme, size, leading);
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .display(if text.is_empty() {
                Display::None
            } else {
                Display::Flex
            });
        self.content
            .flex_direction(flex_row())
            .align_items(align_center());
        let name = match variant {
            LegendVariant::Legend => "legend",
            LegendVariant::Label => "label",
        };
        self.source_attributes.set_if_changed(
            data::Attributes::default()
                .with("slot", "field-legend")
                .with("variant", name),
        );
        // The FieldSet allocation is retained, but only an authored legend is a source child.
        self.present.set_if_changed(true);
    }
}
#[component(hierarchy:root {text content},initialize:initialize,prepare:prepare)]
pub struct FieldTitle {
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(CaptionTypography::default())]
    typography: CaptionTypography,
    #[default(StateCell::new(1.0))]
    opacity: StateCell<f32>,
    #[default(StateCell::default())]
    include_content: StateCell<bool>,
    #[default(None)]
    _slot: Option<data::Provider>,
}
impl FieldTitle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self._slot = Some(data::Provider::slot(
            ctx,
            self.root.as_ref(),
            "field-label",
        )?);
        self.typography.attach(ctx, self.id())?;
        self.root.bind_subtree_opacity(Some(&self.opacity))?;
        let content = self.content.id();
        let requested = self.include_content.clone();
        let display = StateCell::new(Display::None);
        self.content.display(&display);
        ctx.on_layout_inputs_prepared(self.id(), move |ctx| {
            // A caller may compose children on the title root itself. The empty convenience
            // host must not add a flex gap. Resolve the host after dynamic mutations commit.
            let next =
                if requested.get_val() && ctx.tree.node(content)?.child_ids().next().is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
            if display.get_val() == next {
                return Ok(false);
            }
            display.set(next);
            Ok(true)
        })?;
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.typography.prepare(ctx)
    }
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        field: &FieldContext,
    ) {
        let props = props.into();
        let text = props.text;
        self.include_content.set_if_changed(props.custom);
        self.content.visible(props.custom);
        self.bindings.clear();
        self.root
            .color(Color::TRANSPARENT)
            .default_width(gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0))
            .semantic_role(SemanticRole::Label)
            .accessible_name(text);
        // Author-supplied hierarchy children share the physical title's opacity group.
        let opacity = self.opacity.clone();
        self.bindings.watch(&field.disabled, move |disabled| {
            opacity.set_if_changed(if disabled { 0.5 } else { 1.0 });
        });
        // The installed text-sm utility wins over leading-snug on FieldTitle.
        self.typography
            .bind(&self.bindings, theme, 14.0, SMALL_LEADING);
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .display(if text.is_empty() {
                Display::None
            } else {
                Display::Flex
            });
        self.content
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
    }
}
#[component(hierarchy:root {text content},initialize:initialize,prepare:prepare)]
pub struct FieldDescription {
    #[default(None)]
    labelable: Option<super::labelable::Member>,
    #[child]
    pub root: Rect,
    #[child]
    pub text: Text,
    #[child]
    pub content: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Typography::default())]
    typography: Typography,
    #[default(None)]
    _source: Option<[data::Provider; 3]>,
    #[default(None)]
    _links: Option<ProseScope>,
    #[default(None)]
    spacing: Option<Rc<DescriptionSpacing>>,
}
impl FieldDescription {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        // The source renders a paragraph with authored children. Native text and the
        // convenience content host must stay out of the direct-child anchor selector.
        self._source = Some([
            data::Provider::slot(ctx, self.root.as_ref(), "field-description")?,
            data::Provider::children_host(ctx, self.text.as_ref())?,
            data::Provider::children_host(ctx, self.content.as_ref())?,
        ]);
        self._links = Some(ProseScope::direct_link_descendants(
            ctx,
            self.root.as_ref(),
        )?);
        self.labelable = Some(super::labelable::Member::attach(
            ctx,
            self.root.as_ref(),
            super::labelable::Role::Message,
            false,
        )?);
        self.spacing = Some(DescriptionSpacing::attach(ctx, self.root.as_ref())?);
        self.typography.attach(ctx, self.id())?;
        self.bindings.attach(ctx, self.id())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.spacing.as_ref().unwrap().refresh(ctx)?;
        Ok(())
    }

    /// Render Base Field.Description and publish it to the nearest Field scope.
    pub fn configure_base<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        position: DescriptionPosition,
    ) {
        self.configure(theme, props, position);
        self.labelable.as_ref().unwrap().set_active(true);
    }
    pub fn configure<'a>(
        &mut self,
        theme: &Theme,
        props: impl Into<FieldTextProps<'a>>,
        position: DescriptionPosition,
    ) {
        let props = props.into();
        self.labelable.as_ref().unwrap().set_active(false);
        let text = props.text;
        self.content.visible(props.custom).display(if props.custom {
            Display::Flex
        } else {
            Display::None
        });
        self.bindings.clear();
        let spacing = self.spacing.as_ref().unwrap();
        spacing.automatic.set(position == DescriptionPosition::Auto);
        self.root
            .color(Color::TRANSPARENT)
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Label)
            .accessible_name(text);
        match position {
            // Mutate the bound value after sibling changes; a later caller setter owns the margin.
            DescriptionPosition::Auto => self.root.margin_top(&spacing.margin),
            DescriptionPosition::Normal => self.root.margin_top(px(0.0)),
            DescriptionPosition::BeforeFinalSibling => self.root.margin_top(px(-4.0)),
            DescriptionPosition::AfterLegend => self.root.margin_top(px(-6.0)),
        };
        self.text
            .text(text.to_owned())
            .visible(!text.is_empty())
            .display(if text.is_empty() {
                Display::None
            } else {
                Display::Flex
            })
            .default_width(pct(100.0))
            .min_width(px(0.0));
        let tokens = theme.tokens.clone();
        self.typography
            .bind(&self.bindings, [tokens.dependency()], move || TextStyle {
                font_size: Some(14.0),
                line_height: Some(TextLineHeight::Multiple(1.5)),
                weight: Some(TextWeight::NORMAL),
                align: Some(TextAlign::Left),
                color: Some(Brush::Solid(tokens.get_val().muted_foreground)),
                ..Default::default()
            });
        self.content
            .flex_direction(flex_row())
            .flex_wrap(gfx_ui::lib::taffy::FlexWrap::Wrap);
    }
}

struct DescriptionSpacing {
    owner: ElementId,
    source: data::Reading,
    automatic: Cell<bool>,
    margin: StateCell<LengthPercentageAuto>,
    prepared: Cell<Option<(u64, u64)>>,
}

impl DescriptionSpacing {
    fn attach(ctx: &mut BuildContext, root: &impl Widget) -> gfx_ui::errors::Result<Rc<Self>> {
        let spacing = Rc::new(Self {
            owner: root.id(),
            source: data::Reading::new(ctx, Rc::downgrade(&root.get_base().get_redraw_signal())),
            automatic: Cell::new(false),
            margin: StateCell::new(LengthPercentageAuto::length(0.0)),
            prepared: Cell::new(None),
        });
        let live = Rc::downgrade(&spacing);
        // A dynamic sibling can commit after this part prepares. Recheck before layout so
        // selectors and the measured spacing use the same committed source tree.
        ctx.on_layout_inputs_prepared(root.id(), move |ctx| {
            live.upgrade().map_or(Ok(false), |spacing| {
                spacing.refresh(ctx).map_err(Into::into)
            })
        })?;
        Ok(spacing)
    }

    fn refresh(&self, ctx: &BuildContext) -> gfx_ui::errors::Result<bool> {
        if !self.automatic.get() {
            return Ok(false);
        }
        let key = (ctx.tree.structure_generation(), self.source.revision());
        if self.prepared.get() == Some(key) {
            return Ok(false);
        }
        let next = LengthPercentageAuto::length(description_margin(ctx, &self.source, self.owner)?);
        self.prepared.set(Some(key));
        if self.margin.get_val() == next {
            return Ok(false);
        }
        self.margin.set(next);
        Ok(true)
    }
}

fn description_margin(
    ctx: &BuildContext,
    source: &data::Reading,
    id: ElementId,
) -> gfx_ui::errors::Result<f32> {
    let Some(parent) = source.source_parent(ctx, id)? else {
        return Ok(0.0);
    };
    let mut previous = None;
    let mut found = false;
    let mut following = 0;
    source.visit_source_children(ctx, parent, |sibling| {
        if found {
            following += 1;
        } else if sibling == id {
            found = true;
        } else {
            previous = Some(sibling);
        }
    })?;
    if !found {
        return Ok(0.0);
    }
    // The measured adjacent-legend selector outranks :nth-last-child(2) and :last-child.
    Ok(
        if previous.is_some_and(|sibling| source.matches(ctx, sibling, "variant", "legend")) {
            -6.0
        } else if following == 1 {
            -4.0
        } else {
            0.0
        },
    )
}
