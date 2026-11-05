//! The source hides its scrollbars but preserves wheel, keyboard and accessibility scrolling.
use super::ComboboxContext;
use crate::{
    bindings::Bindings,
    scroll_area::{ScrollArea, ScrollAreaProps},
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    var::StateCell,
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
    context: Option<ComboboxContext<T>>,
    #[default(StateCell::new(0.))]
    height: StateCell<f32>,
}
impl<T: Clone + PartialEq + 'static, W: Widget + StyleExt + 'static> ComboboxList<T, W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.owner = Some(crate::owner::Owner::new(
            ctx,
            self.root.as_ref(),
            "Combobox List",
        )?);
        self.bindings.attach(ctx, self.id())
    }
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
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
        let h = self.height.clone();
        let id = self.root.inner.content.id();
        ctx.remove_events(id)?;
        self.root.inner.content.on_layout_update(ctx, move |e| {
            h.set_if_changed(e.size(id)?.1.min(252.));
            Ok(())
        });
        let h = self.height.clone();
        self.root
            .height(&self.bindings.cell([h.dependency()], move || {
                if h.get_val() > 0. {
                    gfx_ui::lib::taffy::Dimension::length(h.get_val())
                } else {
                    gfx_ui::lib::taffy::Dimension::auto()
                }
            }))
            .width(pct(100.))
            .max_height(px(252.));
        self.context = Some(context.clone());
        Ok(())
    }
}
