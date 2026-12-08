use super::{CarouselApi, CarouselEvents, CarouselProps, CarouselState, model::Model};
use crate::{bindings::Bindings, data, theme::Theme};
use gfx_ui::{
    Command, Shortcut,
    build::{BuildContext, Widget},
    elements::DynChildren,
    input::{Key, NamedKey},
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::State,
};

#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct Carousel {
    #[child]
    pub root: DynChildren,
    #[default(None)]
    model: Option<Model>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<data::Provider>,
}
impl Carousel {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let model = Model::new(ctx, self.root.as_ref())?;
        self.bindings.attach(ctx, self.id())?;
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        for (next, key, id, label) in [
            (
                false,
                NamedKey::ArrowLeft,
                "carousel.previous",
                "Previous slide",
            ),
            (true, NamedKey::ArrowRight, "carousel.next", "Next slide"),
        ] {
            let api = model.api();
            let command = Command::new(id, label, move |_| {
                if let Ok(model) = api.model() {
                    model.step(next, false)?;
                }
                Ok(())
            })
            .shortcut(Shortcut::new(Key::Named(key)));
            ctx.register_command(self.id(), &command)?;
        }
        self.model = Some(model);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.model
            .as_ref()
            .unwrap()
            .prepare(ctx)
            .map_err(Into::into)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CarouselState,
        props: CarouselProps,
        events: CarouselEvents,
    ) -> gfx_ui::errors::Result<()> {
        let name = props.accessible_name.clone();
        self.model
            .as_ref()
            .unwrap()
            .configure(ctx, state, theme, props, events, &self.bindings)?;
        self.root
            .position(relative())
            .flex_direction(flex_column())
            .min_width(px(0.))
            .semantic_role(SemanticRole::Region)
            .semantic_role_description("carousel")
            .accessible_name(name.unwrap_or_default());
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "carousel")),
        )?;
        Ok(())
    }

    pub fn api(&self) -> CarouselApi {
        self.model.as_ref().unwrap().api()
    }
}

pub fn use_carousel(carousel: &Carousel) -> CarouselApi {
    carousel.api()
}
