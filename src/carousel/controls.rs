use super::{CarouselApi, CarouselOrientation};
use crate::{
    bindings::Bindings,
    button::{
        Button, ButtonEvents, ButtonLayout, ButtonProps, ButtonSize, ButtonStyle, ButtonVariant,
    },
    data,
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::Rect,
    interaction::PointerEvents,
    layout::StyleExt,
    lib::{
        peniko::kurbo::{Affine, Point},
        taffy::LengthPercentageAuto,
    },
    macros::component,
    prelude::*,
    var::{State, StateCell},
};

const PREVIOUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const NEXT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;
const OUTSET: f32 = 48.;

#[derive(Clone, Copy)]
pub struct CarouselButtonProps<'a> {
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub disabled: Option<&'a StateCell<bool>>,
    pub accessible_name: Option<&'a str>,
}
impl Default for CarouselButtonProps<'_> {
    fn default() -> Self {
        Self {
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconSm,
            disabled: None,
            accessible_name: None,
        }
    }
}

struct Round;
impl ButtonStyle for Round {
    fn metrics(&self, _size: ButtonSize, base: ButtonLayout) -> ButtonLayout {
        ButtonLayout {
            radius: 9999.,
            ..base
        }
    }
}

macro_rules! control {
    ($part:ident, $next:expr, $slot:literal, $name:literal, $icon:ident) => {
        #[component(hierarchy:root {button},initialize:initialize)]
        pub struct $part {
            #[child]
            pub root: Rect,
            #[child]
            pub button: Button,
            #[default(Bindings::default())]
            bindings: Bindings,
            #[default(None)]
            data: Option<data::Provider>,
        }
        impl $part {
            fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
                self.bindings.attach(ctx, self.id())?;
                self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
                Ok(())
            }

            pub fn configure(
                &mut self,
                ctx: &mut BuildContext,
                theme: &Theme,
                api: &CarouselApi,
                props: CarouselButtonProps<'_>,
                events: ButtonEvents,
            ) -> gfx_ui::errors::Result<()> {
                let model = api.model()?;
                model.validate(ctx)?;
                let b = &self.bindings;
                b.clear();
                self.data.as_ref().unwrap().bind(
                    ctx,
                    &State::new(data::Attributes::default().with("slot", $slot)),
                )?;
                place(self.root.as_mut(), b, &model.0.orientation, $next);
                let available = model.0.available.clone();
                let disabled = b.cell([available.dependency()], move || {
                    let (previous, next) = available.get_val();
                    if $next { !next } else { !previous }
                });
                let nav = api.clone();
                let events = if events.on_activate.is_some() {
                    events
                } else {
                    ButtonEvents::new(move |_| {
                        if let Ok(model) = nav.model() {
                            model.step($next, false)?;
                        }
                        Ok(())
                    })
                };
                self.button.configure_with_style(
                    ctx,
                    theme,
                    ButtonProps {
                        variant: props.variant,
                        size: props.size,
                        leading_icon: Some($icon),
                        accessible_name: Some(props.accessible_name.unwrap_or($name)),
                        disabled: props.disabled.or(Some(disabled.as_state())),
                        ..Default::default()
                    },
                    events,
                    Round,
                )?;
                self.button.root.set_pointer_events(PointerEvents::Auto);
                self.button.root.automation_id($slot);
                let style = theme.style.clone();
                let orientation = model.0.orientation.clone();
                let size = props.size;
                self.button.leading.translate(&b.cell(
                    [style.dependency(), orientation.dependency()],
                    move || {
                        let half = f64::from(style.get_val().button(size, 0.).icon) * 0.5;
                        // The default source retains the authored physical chevrons.
                        // The optional web RTL transform is separate from Embla direction.
                        if orientation.get_val() == CarouselOrientation::Vertical {
                            Affine::rotate_about(
                                std::f64::consts::FRAC_PI_2,
                                Point::new(half, half),
                            )
                        } else {
                            Affine::IDENTITY
                        }
                    },
                ));
                Ok(())
            }
        }
    };
}
control!(
    CarouselPrevious,
    false,
    "carousel-previous",
    "Previous slide",
    PREVIOUS
);
control!(CarouselNext, true, "carousel-next", "Next slide", NEXT);

fn place(root: &mut Rect, b: &Bindings, orientation: &StateCell<CarouselOrientation>, next: bool) {
    let inset = |horizontal, vertical| {
        let orientation = orientation.clone();
        b.cell([orientation.dependency()], move || {
            if orientation.get_val() == CarouselOrientation::Horizontal {
                horizontal
            } else {
                vertical
            }
        })
    };
    let absent = LengthPercentageAuto::auto();
    let zero = LengthPercentageAuto::length(0.);
    let outset = LengthPercentageAuto::length(-OUTSET);
    root.position(absolute())
        .flex_direction(flex_column())
        .align_items(align_center())
        .justify_content(justify_center())
        .inset_top(&inset(zero, if next { absent } else { outset }))
        .inset_bottom(&inset(zero, if next { outset } else { absent }))
        .inset_left(&inset(if next { absent } else { outset }, zero))
        .inset_right(&inset(if next { outset } else { absent }, zero))
        .color(Color::TRANSPARENT);
    root.set_pointer_events(PointerEvents::None);
}
