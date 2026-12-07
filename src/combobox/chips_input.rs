//! Bare multiselect editor: the outer Chips supplies chrome, while native Input owns editing.
use super::ComboboxContext;
use crate::{
    bindings::Bindings,
    input::{Input, InputProps},
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    layout::StyleExt,
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
};
#[derive(WidgetTrace)]
pub struct ComboboxChipsInput<T: Clone + PartialEq + 'static = String> {
    #[widget_trace]
    inner: Box<Input>,
    source: crate::data::Provider,
    owner: Owner,
    bindings: Bindings,
    chips: super::chips::reading::Reading<T>,
    context: Option<ComboboxContext<T>>,
    published: bool,
    visible: bool,
}
impl<T: Clone + PartialEq + 'static> ComboboxChipsInput<T> {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Input::build(ctx)?;
        let source = crate::data::Provider::new(ctx, inner.as_ref())?;
        let owner = Owner::new(ctx, inner.as_ref(), "Combobox ChipsInput")?;
        let chips = super::chips::reading::Reading::new(ctx, inner.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            source,
            owner,
            bindings,
            chips,
            context: None,
            published: false,
            visible: true,
        }))
    }
    pub fn editor_mut(&mut self) -> &mut Input {
        &mut self.inner
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
        props: InputProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate_part(ctx, self.inner.as_ref())?;
        self.bindings.clear();
        self.inner.root.unstyled = true;
        super::editor::configure(
            ctx,
            &mut self.inner,
            theme,
            context,
            super::editor::EditorProps {
                input: props,
                disabled: None,
            },
            &self.bindings,
            &self.chips,
        )?;
        self.source.bind_source_expanded(Some(&model.0.view.open));
        // Source's bare input is flex:1, min-width:4rem, with no control-height/padding.
        self.inner
            .width(px(0.0))
            .min_width(px(64.0))
            .flex_basis(pct(0.0))
            .flex_grow(1.0)
            .height(px(20.0));
        self.context = Some(context.clone());
        self.published = false;
        Ok(())
    }
    fn prepare_input(
        &mut self,
        ctx: &mut BuildContext,
        visible: bool,
    ) -> gfx_ui::errors::Result<bool> {
        if let Some(context) = &self.context
            && let Ok(model) = context.model()
        {
            model.validate(ctx)?;
            self.chips.prepare(ctx, context)?;
            if !self.published {
                super::editor::register(ctx, context, self.inner.as_ref(), None, &self.bindings)?;
                self.published = true;
            }
            model.prepare(ctx)?;
        }
        self.visible = self.inner.before_compute_layout(ctx, visible)?;
        Ok(self.visible)
    }
    fn measured(&mut self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        super::editor::measure(
            ctx,
            self.context.as_ref(),
            self.inner.as_ref(),
            self.visible,
        );
        Ok(false)
    }
    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        p: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, p, clip)
    }
}
crate::native_alias::native_alias!([<T:Clone+PartialEq+'static>]ComboboxChipsInput<T> => Input,build:Self::construct,before:Self::prepare_input,hit:Self::hit,after:Self::measured);

#[cfg(test)]
mod tests;
