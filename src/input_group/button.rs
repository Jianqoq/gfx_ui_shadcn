//! Input Group buttons retain ordinary Button activation and its native focus/availability policy.
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonFormProps, ButtonProps, ButtonSize, ButtonVariant},
    data::{Attributes, Provider},
    owner::Owner,
    style::Style,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    macros::component,
    prelude::*,
    props::BorderRadius,
    var::{State, StateCell},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputGroupButtonSize {
    #[default]
    Xs,
    Sm,
    IconXs,
    IconSm,
}
impl InputGroupButtonSize {
    fn wire(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::IconXs => "icon-xs",
            Self::IconSm => "icon-sm",
        }
    }
    fn square(self) -> bool {
        matches!(self, Self::IconXs | Self::IconSm)
    }
}
#[derive(Clone, Copy)]
pub struct InputGroupButtonProps<'a> {
    pub label: &'a str,
    pub size: InputGroupButtonSize,
    pub variant: ButtonVariant,
    pub variant_source: Option<&'a StateCell<ButtonVariant>>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub invalid: Option<&'a StateCell<bool>>,
    pub expanded: Option<&'a StateCell<bool>>,
    pub leading_icon: Option<&'a str>,
    pub trailing_icon: Option<&'a str>,
    pub accessible_name: Option<&'a str>,
    pub has_popup: bool,
    /// Forwards the source button's type and form attributes to the native Button.
    pub form: ButtonFormProps<'a>,
}
impl Default for InputGroupButtonProps<'_> {
    fn default() -> Self {
        Self {
            label: "",
            size: InputGroupButtonSize::Xs,
            variant: ButtonVariant::Ghost,
            variant_source: None,
            disabled: None,
            invalid: None,
            expanded: None,
            leading_icon: None,
            trailing_icon: None,
            accessible_name: None,
            has_popup: false,
            form: ButtonFormProps::default(),
        }
    }
}
#[component(hierarchy:root,initialize:initialize)]
pub struct InputGroupButton {
    #[child]
    pub root: Button,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<Owner>,
    #[default(None)]
    data: Option<Provider>,
}
impl InputGroupButton {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.owner = Some(Owner::new(ctx, self.root.as_ref(), "InputGroupButton")?);
        self.data = Some(Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: InputGroupButtonProps<'_>,
        events: ButtonEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        // The source consumes its own size prop instead of forwarding it to Button. In particular,
        // `sm` retains Button's default height; Button's `sm` recipe would make it too short.
        self.root.configure(
            ctx,
            theme,
            ButtonProps {
                label: props.label,
                size: ButtonSize::Default,
                variant: props.variant,
                variant_source: props.variant_source,
                disabled: props.disabled,
                invalid: props.invalid,
                expanded: props.expanded,
                leading_icon: props.leading_icon,
                trailing_icon: props.trailing_icon,
                accessible_name: props.accessible_name,
                has_popup: props.has_popup,
                form: props.form,
                ..Default::default()
            },
            events,
        )?;
        self.bindings.clear();
        self.data.as_ref().unwrap().bind(
            ctx,
            // The official wrapper adds data-size and retains Button's data-slot.
            &State::new(Attributes::default().with("size", props.size.wire())),
        )?;
        let size = props.size;
        let style = theme.style.clone();
        let height = self.bindings.cell([style.dependency()], move || {
            gfx_ui::lib::taffy::Dimension::length(match size {
                InputGroupButtonSize::Xs | InputGroupButtonSize::IconXs => 24.,
                InputGroupButtonSize::IconSm => 32.,
                InputGroupButtonSize::Sm => {
                    if style.get_val() == Style::Nova {
                        32.
                    } else {
                        36.
                    }
                }
            })
        });
        self.root.height(&height);
        if size.square() {
            self.root.width(&height);
        } else {
            self.root.width(gfx_ui::lib::taffy::Dimension::auto());
        }
        self.root.surface.clear_shadow();
        self.root
            .surface
            .gap(px(if size == InputGroupButtonSize::Xs {
                4.
            } else {
                8.
            }));
        if size != InputGroupButtonSize::Sm {
            let padding = if size == InputGroupButtonSize::Xs {
                6.
            } else {
                0.
            };
            self.root
                .surface
                .pad_left(px(padding))
                .pad_right(px(padding));
        }
        if size == InputGroupButtonSize::Xs {
            self.root.leading.width(px(14.)).height(px(14.));
            self.root.trailing.width(px(14.)).height(px(14.));
        }
        if matches!(
            size,
            InputGroupButtonSize::Xs | InputGroupButtonSize::IconXs
        ) {
            let tokens = theme.tokens.clone();
            let style = theme.style.clone();
            let radius = self
                .bindings
                .cell([tokens.dependency(), style.dependency()], move || {
                    BorderRadius::all(
                        (tokens.get_val().radius
                            - if style.get_val() == Style::Nova {
                                3.
                            } else {
                                5.
                            })
                        .max(0.),
                    )
                });
            self.root.root.border_radius(&radius);
            self.root.surface.border_radius(&radius);
            let ring_radius = radius.clone();
            self.root.ring.border_radius(
                &self.bindings.cell([ring_radius.dependency()], move || {
                    crate::button_group::ring_radius(ring_radius.get_val())
                }),
            );
        }
        Ok(())
    }
}
