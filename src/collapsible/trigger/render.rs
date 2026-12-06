//! Collapsible behavior attached directly to the caller's native widget.
use super::{CollapsibleContext, Source, TriggerRoot, TriggerView};
use crate::{
    data::{Attributes, Provider},
    form::ButtonFormProps,
    native_alias::native_alias,
};
use gfx_ui::{
    build::{BuildContext, Widget, WidgetTraceNode},
    layout::StyleExt,
    macros::WidgetTrace,
    var::{State, StateCell},
};

pub use crate::authored_link::AuthoredLink as CollapsibleTriggerRenderLink;

#[derive(Clone, Copy)]
pub struct CollapsibleTriggerRenderProps<'a> {
    /// Apply native button focus, label, fieldset and form behavior to the authored root.
    pub native_button: bool,
    /// None inherits Root; Some(false) overrides a disabled Root.
    pub disabled: Option<bool>,
    pub disabled_source: Option<&'a StateCell<bool>>,
    /// These declarations take precedence over the built-in data attributes.
    pub attributes: Option<&'a State<Attributes>>,
    pub form: ButtonFormProps<'a>,
    /// Give the nonnative root anchor keyboard behavior and a navigation default.
    pub link: Option<&'a CollapsibleTriggerRenderLink<'a>>,
}

impl Default for CollapsibleTriggerRenderProps<'_> {
    fn default() -> Self {
        Self {
            native_button: true,
            disabled: None,
            disabled_source: None,
            attributes: None,
            form: ButtonFormProps::default(),
            link: None,
        }
    }
}

/// The caller's widget is the semantic, focus, hit-test and layout root of the Trigger.
#[derive(WidgetTrace)]
pub struct CollapsibleTriggerRender<W: Widget + StyleExt + WidgetTraceNode + 'static> {
    #[widget_trace]
    inner: Box<TriggerView<W>>,
    attributes: Provider,
}

impl<W: Widget + StyleExt + WidgetTraceNode + 'static> CollapsibleTriggerRender<W> {
    pub fn content(&self) -> &W {
        &self.inner.root
    }

    /// Configure authored layout, paint, accessibility names and input handlers on the root.
    pub fn content_mut(&mut self) -> &mut W {
        &mut self.inner.root
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        root: &CollapsibleContext,
        props: CollapsibleTriggerRenderProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.attributes.validate(ctx)?;
        let source = match (props.link, props.native_button) {
            (Some(link), _) => Source::Link(link),
            (None, true) => Source::Button(props.form),
            (None, false) => Source::Other,
        };
        self.inner.configure(
            ctx,
            root,
            props
                .disabled_source
                .cloned()
                .or_else(|| props.disabled.map(StateCell::new)),
            source,
            TriggerRoot::Authored,
        )?;
        let authored = self.inner.root.as_mut();
        authored
            .interaction_handle()
            .set_descendant_click_activation(true);
        if let Some(link) = props.link {
            authored.semantic_url(link.href);
            let semantics = authored.semantics_handle();
            self.inner.bindings.on_retire(move || semantics.clear_url());
        }
        let default_attributes = State::new(Attributes::default());
        self.attributes
            .bind(ctx, props.attributes.unwrap_or(&default_attributes))?;
        Ok(())
    }

    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = TriggerView::<W>::build(ctx)?;
        let attributes = Provider::new(ctx, inner.root.as_ref())?;
        Ok(Box::new(Self { inner, attributes }))
    }

    fn before_scope(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.before_compute_layout(ctx, visible)
    }

    fn hit_scope(
        &self,
        result: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.trigger_hit(result, point, clip)
    }
}

native_alias!([<W:Widget+StyleExt+WidgetTraceNode+'static>] CollapsibleTriggerRender<W> => TriggerView<W>,build:Self::construct,before:Self::before_scope,hit:Self::hit_scope);
