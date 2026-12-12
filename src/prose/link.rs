//! Text anchors use native activation; navigation belongs to the host application.
mod skin;
use super::{
    ProseContext,
    context::{Descendants, LinkRecipe, PreparationKey},
};
use crate::{
    bindings::Bindings, data::Provider, focus_outline::FocusOutline, interaction::Control,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetEventBindings, WidgetEventWriter},
    elements::{GeometryHandle, Rect, Text},
    input::CursorIcon,
    interaction::component_event::Activated,
    layout::LayoutTreeScope,
    macros::component,
    scene::event_ctx::EventCtx,
    semantics::SemanticRole,
    var::StateCell,
};
use std::rc::Rc;

#[derive(Clone, Copy, Default)]
pub struct TextLinkProps<'a> {
    pub label: &'a str,
    /// None is a non-navigable anchor placeholder; Some("") is still a real destination.
    pub href: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
}
pub type TextLinkHandler = Rc<dyn Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()>>;
#[derive(Clone, Default)]
pub struct TextLinkEvents {
    pub on_activate: Option<TextLinkHandler>,
}
impl TextLinkEvents {
    /// The host decides how absolute, relative and fragment destinations navigate.
    pub fn new(
        handler: impl Fn(&str, &mut EventCtx<Activated>) -> anyhow::Result<()> + 'static,
    ) -> Self {
        Self {
            on_activate: Some(Rc::new(handler)),
        }
    }
}

/// A native text link, or anchor placeholder. Text typography remains inherited; StyleExt edits
/// its layout/focus host and `label` exposes explicit text declarations. It does not launch a URL.
#[component(hierarchy:root {label ring},initialize:initialize,prepare:prepare)]
pub struct TextLink {
    #[child]
    pub root: Rect,
    #[child]
    pub label: Text,
    #[child]
    #[overlay]
    ring: FocusOutline,
    #[default(None)]
    geometry: Option<GeometryHandle>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(WidgetEventBindings::default())]
    events: WidgetEventBindings,
    #[default(Control::default())]
    control: Control,
    #[default(StateCell::new(false))]
    external_outline: StateCell<bool>,
    #[default(None)]
    window: Option<LayoutTreeScope>,
    #[default(None)]
    context: Option<ProseContext>,
    #[default(Descendants::default())]
    descendants: Descendants,
    #[default(StateCell::new(None))]
    recipe: StateCell<Option<LinkRecipe>>,
    #[default(None)]
    prepared: Option<PreparationKey>,
    #[default(None)]
    _source_element: Option<Provider>,
}
impl TextLink {
    pub(crate) fn use_external_outline(&self, external: bool) {
        self.external_outline.set_if_changed(external);
    }

    pub(crate) fn interaction_state(&self) -> StateCell<crate::style::Interaction> {
        self.control.state.clone()
    }
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.window = Some(ctx.tree.scope().clone());
        self.descendants = Descendants::new(ctx, self.root.as_ref());
        self._source_element = Some(Provider::link(ctx, self.root.as_ref())?);
        self.initialize_skin();
        self.geometry = Some(self.root.geometry_handle(ctx)?);
        self.bindings.attach(ctx, self.id())
    }
    fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.window.as_ref() == Some(ctx.tree.scope()),
            "TextLink belongs to another window"
        );
        anyhow::ensure!(ctx.tree.has_node(self.id()), "TextLink has retired");
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: Option<&ProseContext>,
        props: TextLinkProps<'_>,
        events: TextLinkEvents,
    ) -> gfx_ui::errors::Result<()> {
        if props.href.is_some() != events.on_activate.is_some() {
            return Err(anyhow::anyhow!(
                "TextLink needs both a destination and navigation handler, or neither"
            )
            .into());
        }
        let mut registration =
            self.configure_anchor(ctx, theme, context, props, &StateCell::new(false))?;
        if let (Some(href), Some(navigate)) = (props.href, events.on_activate) {
            let href = href.to_owned();
            registration.set_activation_default(move |event| navigate(&href, event));
        }
        Ok(())
    }

    // A composed popup owns a component action, whereas a standalone link owns navigation.
    // Replace only the anchor's bindings so the caller's handlers can veto either phase.
    pub(crate) fn configure_anchor<'a>(
        &mut self,
        ctx: &'a mut BuildContext,
        theme: &Theme,
        context: Option<&ProseContext>,
        props: TextLinkProps<'_>,
        disabled: &StateCell<bool>,
    ) -> gfx_ui::errors::Result<WidgetEventWriter<'a>> {
        self.validate(ctx)?;
        if let Some(context) = context {
            context.validate(ctx)?;
        }
        ctx.validate_widget_owner(self.root.as_ref())?;
        self.bindings.clear();
        self.context = context.cloned();
        self.prepared = None;
        self.label.text(props.label.to_owned());
        let actionable = props.href.is_some();
        self.bind_skin(ctx, theme, actionable)?;
        // A raw native Text is drawing content, not a browser text node. Publish the control's
        // default name explicitly so its visible label is never an unnamed native Link.
        self.root
            .accessible_name(props.accessible_name.unwrap_or(props.label));
        if let Some(href) = props.href {
            self.root
                .semantic_role(SemanticRole::Link)
                .semantic_url(href)
                .cursor_icon(CursorIcon::Pointer);
        } else {
            self.root.semantic_role(SemanticRole::Label);
            self.root.semantics_handle().clear_url();
            self.root.clear_cursor_icon();
        }
        ctx.provide_text_selection_host(
            self.id(),
            actionable.then_some(gfx_ui::elements::TextSelectionHost::Link),
        )?;
        let mut registration =
            ctx.replace_widget_event_bindings(self.root.as_ref(), &mut self.events)?;
        self.control.install_link(
            self.root.as_mut(),
            &mut registration,
            &self.bindings,
            disabled,
        );
        // Focus handlers and a former configuration can install capabilities. Reset both policies
        // explicitly so a placeholder still hovers but has no stale Tab/native/default action.
        self.root
            .interaction_handle()
            .set_activation_target(actionable);
        self.root.interaction_handle().set_focus_target(actionable);
        Ok(registration)
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.validate(ctx)?;
        let explicit = self.context.as_ref();
        let key = self.descendants.key(ctx, explicit);
        if self.prepared == Some(key) {
            return Ok(());
        }
        let recipe = self.descendants.link_recipe(ctx, self.id(), explicit)?;
        self.recipe.set_if_changed(recipe);
        self.prepared = Some(key);
        Ok(())
    }
}
#[cfg(test)]
mod tests;
