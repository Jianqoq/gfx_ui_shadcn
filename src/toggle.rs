//! Native two-state button, translated from the pinned Base Toggle.
mod content;
mod geometry;
#[cfg(test)]
mod motion_tests;
mod paint;
mod skin;
mod state;
pub mod style;
use crate::{
    bindings::Bindings,
    interaction::{ButtonAvailability, Control},
    layout_direction::{LayoutDirectionReading, use_layout_direction},
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    macros::component,
    var::{StateCell, batch},
};
pub use state::{ToggleEvents, ToggleState};
pub use style::{ToggleMetrics, ToggleSize, ToggleVariant, ToggleVisualState};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToggleIconPosition {
    #[default]
    Default,
    InlineStart,
    InlineEnd,
}
#[derive(Clone, Copy)]
pub struct ToggleProps<'a> {
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub variant: ToggleVariant,
    pub size: ToggleSize,
    pub icon: Option<&'a str>,
    /// Corresponds to an SVG's optional inline-start / inline-end data marker.
    pub icon_position: ToggleIconPosition,
    /// Render authored content. A child click can activate the Toggle unless the child stops
    /// propagation or owns independent focus/activation.
    pub custom: bool,
    /// A custom nonnative root exposes aria-disabled and does not inherit HTML FieldSet disability.
    pub native_button: bool,
}
impl Default for ToggleProps<'_> {
    fn default() -> Self {
        Self {
            label: "",
            accessible_name: None,
            variant: ToggleVariant::default(),
            size: ToggleSize::default(),
            icon: None,
            icon_position: ToggleIconPosition::default(),
            custom: false,
            native_button: true,
        }
    }
}

#[component(hierarchy:root {surface {leading label trailing content}},initialize:initialize,prepare:prepare,after_prepare:prepare_layout_motion)]
pub struct Toggle {
    #[child]
    pub root: Rect,
    #[child]
    #[opacity]
    pub surface: Rect,
    #[child]
    pub leading: Svg,
    #[child]
    pub label: Text,
    #[child]
    pub trailing: Svg,
    #[child]
    pub content: DynChildren,
    #[default(None)]
    pub(crate) group: Option<crate::toggle_group::Member>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(Bindings::default())]
    skin_bindings: Bindings,
    #[default(None)]
    skin_inputs: Option<StateCell<skin::Inputs>>,
    #[default(Control::default())]
    control: Control,
    #[default(StateCell::default())]
    foreground: StateCell<Color>,
    #[default(StateCell::default())]
    layout_mounted: StateCell<bool>,
    #[default(None)]
    availability: Option<crate::fieldset::Reading>,
    #[default(None)]
    layout_direction: Option<LayoutDirectionReading>,
    #[default(None)]
    source_element: Option<crate::data::Provider>,
    #[default(None)]
    content_style: Option<content::ContentStyle>,
}
impl Toggle {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability = Some(crate::fieldset::Reading::new(ctx, self.root.as_ref())?);
        self.layout_direction = Some(use_layout_direction(ctx, self.root.as_ref())?);
        self.content_style = Some(content::ContentStyle::new(
            ctx,
            self.root.as_ref(),
            self.content.as_ref(),
        )?);
        self.source_element = Some(crate::data::Provider::button(ctx, self.root.as_ref())?);
        self.control
            .observe_space_cancellation(ctx, self.root.id())?;
        self.bindings.attach(ctx, self.id())?;
        self.skin_bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.availability.as_ref().unwrap().prepare(ctx)?;
        self.layout_direction.as_ref().unwrap().prepare(ctx)?;
        let owner = self.root.id();
        self.content_style.as_mut().unwrap().prepare(ctx, owner)
    }
    fn prepare_layout_motion(&mut self, _: &BuildContext) -> gfx_ui::errors::Result<()> {
        // Group order and cap targets settle during first attachment. The initial box
        // is styled using the committed group geometry before it can start transitions.
        self.layout_mounted.set_if_changed(true);
        Ok(())
    }
    /// Stable foreground for caller-authored native SVG/text children.
    pub fn foreground(&self) -> StateCell<Color> {
        self.foreground.clone()
    }
    pub fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ToggleState,
        props: ToggleProps<'_>,
        events: ToggleEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_with_owner(
            ctx,
            theme,
            state,
            props,
            events,
            state::PressedOwner::Toggle,
        )
    }

    /// Bind a pressed value owned by the application. Each eligible activation calls
    /// on_pressed_change with a proposal; publish to state.pressed to apply it.
    /// A ToggleGroup still owns the pressed value of its members.
    pub fn configure_controlled(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ToggleState,
        props: ToggleProps<'_>,
        events: ToggleEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.configure_with_owner(
            ctx,
            theme,
            state,
            props,
            events,
            state::PressedOwner::Application,
        )
    }

    fn configure_with_owner(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &ToggleState,
        props: ToggleProps<'_>,
        events: ToggleEvents,
        pressed_owner: state::PressedOwner,
    ) -> gfx_ui::errors::Result<()> {
        // Parse first so malformed replacements preserve the previous live model and handlers.
        let document = props
            .icon
            .map(|icon| SvgDocument::parse(icon, theme.tokens.get_val().foreground))
            .transpose()?;
        self.availability.as_ref().unwrap().validate(ctx)?;
        // Replace root event handlers and input subscriptions. Retained descendants and
        // CSS property tracks belong to the widget lifetime.
        self.root.drop_events(ctx)?;
        self.bindings.clear();
        batch(|| {
            let state = match self.group.clone() {
                Some(member) => {
                    let scope = self.bindings.clone();
                    member.bind(&scope, self, ctx, state)?
                }
                None => state.clone(),
            };
            let availability = ButtonAvailability::new(
                &self.bindings,
                self.availability.as_ref().unwrap(),
                &state.disabled,
                props.native_button,
                false,
            );
            self.availability
                .as_ref()
                .unwrap()
                .publish_disabled(&self.bindings, &availability.native_disabled);
            let state = ToggleState {
                disabled: availability.disabled.clone(),
                ..state
            };
            self.control.install_button(
                self.root.as_mut(),
                ctx,
                &self.bindings,
                &availability,
                gfx_ui::interaction::ActivationKeys::EnterAndSpace,
                self.group.is_some(),
            );
            let interaction = self.root.interaction_handle();
            interaction.set_enter_activation_repeats(true);
            interaction.set_descendant_click_activation(props.custom);
            self.configure_skin(
                ctx,
                theme,
                &state,
                &availability.native_disabled,
                props,
                document,
            )?;
            let authored_name = props.accessible_name.filter(|name| !name.trim().is_empty());
            self.source_element
                .as_ref()
                .unwrap()
                .set_source_element(Some(if props.native_button {
                    crate::data::SourceElement::Button
                } else {
                    crate::data::SourceElement::Other
                }));
            crate::label::LabelLink::use_native_reference(
                ctx,
                self.root.as_mut(),
                props.native_button,
                authored_name.is_some(),
            )?;
            self.root
                .semantics_handle()
                .set_name_from_descendant_text(props.custom);
            let name = authored_name.unwrap_or(props.label);
            if name.trim().is_empty() {
                self.root.semantics_handle().clear_name();
            } else {
                self.root.accessible_name(name);
            }
            state::install(
                self.root.as_mut(),
                ctx,
                &self.bindings,
                pressed_owner,
                &state,
                self.group.clone(),
                events,
            );
            availability.install(self.root.as_mut(), &self.bindings);
            Ok(())
        })
    }
}
