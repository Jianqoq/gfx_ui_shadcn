//! Keyboard hints on one native root, with caller-owned children and source ancestry rules.
mod skin;
#[cfg(test)]
mod tests;
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider, source::SourceTag},
    input_group_context,
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Svg, SvgDocument, Text},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    text::TextStyle,
    var::State,
};
use skin::Skin;

#[derive(Clone, Copy, Default)]
pub struct KbdProps<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
}

/// Optional convenience icon/text share the actual root with arbitrary static or dynamic content.
#[component(hierarchy:root {icon label},initialize:initialize,prepare:prepare)]
pub struct Kbd {
    #[child]
    pub root: DynChildren,
    #[child]
    pub icon: Svg,
    #[child]
    pub label: Text,
    #[default(None)]
    skin: Option<Skin>,
}
impl Kbd {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin = Some(Skin::new(ctx, self.root.as_mut())?);
        self.icon.visible(false);
        self.label.visible(false);
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.skin.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self, theme: &Theme, props: KbdProps<'_>) -> gfx_ui::errors::Result<()> {
        // Validate assets before changing any live binding or caller-owned content.
        let document = props
            .icon
            .map(|s| SvgDocument::parse(s, Color::BLACK))
            .transpose()?;
        self.skin.as_ref().unwrap().configure(theme)?;
        let label = crate::source_whitespace::collapse_inline_literal(props.label);
        self.label
            .visible(!label.is_empty())
            .semantic_role(SemanticRole::Label)
            .accessible_name(label.as_str())
            .text(label);
        self.icon.visible(document.is_some());
        if let Some(document) = document {
            self.icon.document(document);
        }
        Ok(())
    }
}

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct KbdGroup {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    _slot: Option<Provider>,
    #[default(None)]
    addon: Option<input_group_context::Part>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    direction: Option<LayoutDirectionReading>,
}
impl KbdGroup {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let slot = Provider::new(ctx, self.root.as_ref())?;
        slot.set_source_tag(Some(SourceTag::Kbd));
        slot.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "kbd-group")),
        )?;
        self._slot = Some(slot);
        self.bindings.attach(ctx, self.id())?;
        let addon = input_group_context::Part::new(
            ctx,
            self.root.as_ref(),
            input_group_context::Kind::Kbd,
        )?;
        let corners = addon.facts();
        self.root.surface_mut().border_radius(
            &self.bindings.cell([corners.dependency()], move || {
                BorderRadius::all(corners.get_val().key_radius.unwrap_or(0.0))
            }),
        );
        self.addon = Some(addon);
        let direction = use_layout_direction(ctx, self.root.as_ref())?;
        let flow = direction.source();
        self.root
            .layout_direction(&self.bindings.cell([flow.dependency()], move || {
                flow.get_val().unwrap_or_default()
            }));
        self.direction = Some(direction);
        // KbdGroup renders kbd too: preserve the pinned preflight's UI mono fallback stack.
        // Nested Kbd overrides it with font-sans, while caller Text declarations still win.
        ctx.provide_default_text_style(
            self.id(),
            TextStyle {
                family: Some(crate::theme::ui_monospace_family(ctx.font_system)),
                ..Default::default()
            },
        )?;
        self.configure();
        Ok(())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.addon.as_ref().unwrap().prepare(ctx)?;
        self.direction.as_ref().unwrap().prepare(ctx)
    }
    pub fn configure(&mut self) {
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(4.0));
    }
}
