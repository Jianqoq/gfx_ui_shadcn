//! An authored page anchor uses the same state and recipe on the caller's root.
use super::{LinkState, PaginationDestination};
use crate::{
    bindings::Bindings,
    button::{
        ButtonContentSurface, ButtonEvents, ButtonProps, ButtonRender, ButtonRenderProps,
        ButtonSize,
    },
    data::{Attributes, Provider},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    macros::component,
    var::{State, StateCell},
};

#[derive(Clone, Copy)]
pub struct PaginationLinkRenderProps<'a> {
    pub destination: PaginationDestination<'a>,
    pub is_active: Option<&'a StateCell<bool>>,
    /// Override the accessible current-page state independently from the selected recipe.
    pub current_page: Option<&'a StateCell<bool>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub size: ButtonSize,
    pub accessible_name: Option<&'a str>,
    pub attributes: Option<&'a State<Attributes>>,
}
impl Default for PaginationLinkRenderProps<'_> {
    fn default() -> Self {
        Self {
            destination: PaginationDestination::Application,
            is_active: None,
            current_page: None,
            disabled: None,
            size: ButtonSize::Icon,
            accessible_name: None,
            attributes: None,
        }
    }
}

/// Apply the PaginationLink recipe directly to an authored root with native children.
#[component(hierarchy:root,initialize:initialize)]
pub struct PaginationLinkRender<W: ButtonContentSurface = DynChildren> {
    #[child]
    pub root: ButtonRender<W>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    source: Option<Provider>,
}

impl<W: ButtonContentSurface> PaginationLinkRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.source = Some(Provider::link(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: PaginationLinkRenderProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        let state = LinkState::new(props.is_active);
        self.root.configure(
            ctx,
            theme,
            ButtonRenderProps {
                button: ButtonProps {
                    variant_source: Some(&state.variant),
                    disabled: props.disabled,
                    size: props.size,
                    accessible_name: props.accessible_name,
                    activation_keys: props.destination.activation_keys(),
                    native_button: false,
                    ..Default::default()
                },
                link: props.destination.link(),
                ..Default::default()
            },
            events,
        )?;
        self.bindings.clear();
        state.bind(
            ctx,
            &self.bindings,
            self.source.as_ref().unwrap(),
            props.attributes,
        )?;
        self.root
            .root
            .semantic_current_page(props.current_page.unwrap_or(&state.active));
        Ok(())
    }
}
