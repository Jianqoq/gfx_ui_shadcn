use super::{CarouselApi, CarouselOrientation};
use crate::{bindings::Bindings, data};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentage},
    },
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::{State, StateCell},
};

#[derive(Clone, Debug)]
pub struct CarouselItemProps {
    pub basis: Dimension,
    pub spacing: f32,
    pub accessible_name: Option<String>,
}
impl Default for CarouselItemProps {
    fn default() -> Self {
        Self {
            basis: Dimension::percent(1.),
            spacing: 16.,
            accessible_name: None,
        }
    }
}

#[component(hierarchy:root,initialize:initialize)]
pub struct CarouselItem {
    #[child]
    #[view_transform]
    pub root: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<data::Provider>,
}
impl CarouselItem {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())?;
        self.data = Some(data::Provider::new(ctx, self.root.as_ref())?);
        Ok(())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        api: &CarouselApi,
        props: CarouselItemProps,
    ) -> gfx_ui::errors::Result<()> {
        super::content::require_spacing(props.spacing)?;
        let model = api.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        let transform = StateCell::new(Affine::IDENTITY);
        model.register_item(ctx, self.id(), transform.clone(), &self.bindings)?;
        let orientation = model.0.orientation.clone();
        let space = props.spacing;
        self.root
            .min_width(px(0.))
            .flex_shrink(0.)
            .flex_grow(0.)
            .flex_basis(props.basis)
            .flex_direction(flex_column())
            .pad_left(&self.bindings.cell([orientation.dependency()], {
                let orientation = orientation.clone();
                move || {
                    LengthPercentage::length(
                        if orientation.get_val() == CarouselOrientation::Horizontal {
                            space
                        } else {
                            0.
                        },
                    )
                }
            }))
            .pad_top(&self.bindings.cell([orientation.dependency()], move || {
                LengthPercentage::length(
                    if orientation.get_val() == CarouselOrientation::Vertical {
                        space
                    } else {
                        0.
                    },
                )
            }))
            .surface_mut()
            .translate(&transform)
            .semantic_role(SemanticRole::Group)
            .semantic_role_description("slide")
            .accessible_name(props.accessible_name.unwrap_or_default());
        self.data.as_ref().unwrap().bind(
            ctx,
            &State::new(data::Attributes::default().with("slot", "carousel-item")),
        )?;
        Ok(())
    }
}
