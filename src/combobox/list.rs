//! The source hides its scrollbars but preserves wheel, keyboard and accessibility scrolling.
use super::{ComboboxContext, content::ListSpace};
use crate::{
    bindings::Bindings,
    scoped::Reading,
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
};
#[component(hierarchy:root,initialize:initialize,prepare:prepare)]
pub struct ComboboxList<
    T: Clone + PartialEq + 'static = String,
    W: Widget + StyleExt + 'static = DynChildren,
> {
    #[child]
    pub root: ScrollArea<W>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    owner: Option<crate::owner::Owner>,
    #[default(None)]
    space: Option<Reading<ListSpace>>,
    #[default(None)]
    context: Option<ComboboxContext<T>>,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + 'static> ComboboxList<T, W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(crate::owner::Owner::new(
            ctx,
            self.root.as_ref(),
            "Combobox List",
        )?);
        self.space = Some(Reading::new_source_ancestor(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.space.as_ref().unwrap().prepare(ctx)?;
        if let Some(c) = &self.context {
            let m = c.model()?;
            m.validate(ctx)?;
            let id = self.root.id();
            if m.0.list.replace(Some(id)) != Some(id) {
                m.invalidate();
            }
        }
        Ok(())
    }
    pub fn body_mut(&mut self) -> &mut W {
        self.root.content_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &ComboboxContext<T>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.as_ref().unwrap().validate(ctx)?;
        let m = context.model()?;
        m.validate(ctx)?;
        self.bindings.clear();
        self.root.configure(
            ctx,
            theme,
            ScrollAreaProps {
                accessible_name: "Options",
                ..Default::default()
            },
        )?;
        self.root
            .inner
            .vertical
            .display(gfx_ui::lib::taffy::Display::None);
        self.root
            .inner
            .horizontal
            .display(gfx_ui::lib::taffy::Display::None);
        self.root
            .inner
            .viewport
            .ring(0., gfx_ui::Color::TRANSPARENT);
        self.root
            .inner
            .viewport
            .interaction_handle()
            .set_focus_target(false);
        self.root
            .inner
            .viewport
            .interaction_handle()
            .set_tab_stop(false);
        self.root.inner.root.semantic_role(SemanticRole::ListBox);
        let semantics = self.root.inner.root.semantics_handle();
        self.bindings.watch(&m.0.view.multiple, move |v| {
            semantics.set_multiselectable(v)
        });
        self.root
            .inner
            .content
            .width(pct(100.))
            .flex_direction(flex_column())
            .flex_shrink(0.);
        let empty = m.0.view.empty.clone();
        self.root
            .inner
            .content
            .pad(&self.bindings.cell([empty.dependency()], move || {
                gfx_ui::lib::taffy::LengthPercentage::length(if empty.get_val() { 0. } else { 4. })
            }));
        let space = self.space.as_ref().unwrap().value();
        // The actual scrollport participates in intrinsic layout. A previous-frame height
        // would let the positioner cap an empty or stale box before measuring this list.
        self.root.width(pct(100.));
        self.root
            .inner
            .viewport
            .height(Dimension::auto())
            .max_height(&self.bindings.cell([space.dependency()], move || {
                space
                    .get_val()
                    .0
                    .map_or_else(LengthPercentageAuto::auto, |h| {
                        LengthPercentageAuto::length((h - 36.0).clamp(0.0, 252.0))
                    })
            }));
        self.context = Some(context.clone());
        Ok(())
    }
}
