//! The source hides its scrollbars but preserves wheel, keyboard and accessibility scrolling.
use super::{ComboboxContext, content::ListSpace};
use crate::{
    bindings::Bindings,
    scoped::Reading,
    scroll_area::{ScrollArea, ScrollAreaProps},
    scroll_geometry::nearest_scroll_offset,
    theme::Theme,
};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::DynChildren,
    layout::StyleExt,
    lib::taffy::{Dimension, LengthPercentageAuto},
    macros::component,
    prelude::*,
    semantics::{SemanticOrientation, SemanticRole},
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
        self.root.set_viewport_focusable(false);
        let semantics = self.root.inner.root.semantics_handle();
        self.bindings.watch(&m.0.view.grid, move |grid| {
            semantics.set_role(if grid {
                SemanticRole::Grid
            } else {
                SemanticRole::ListBox
            });
            if grid {
                semantics.set_orientation(SemanticOrientation::Horizontal);
            } else {
                semantics.clear_orientation();
            }
        });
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
        let read_space = space.clone();
        let list = self.root.id();
        let model = context.clone();
        self.root.set_post_measure(move |tree, viewport, scroll| {
            let space = read_space.get_val();
            if space == ListSpace::Pending {
                return Ok(false);
            }
            let Ok(model) = model.model() else {
                return Ok(false);
            };
            let area = scroll.snapshot()?;
            // Publishing a cap can update this binding after Taffy has measured the list.
            // Keep the request until the current layout actually reflects the cap.
            if area.viewport.1 <= 0.
                || space
                    .viewport_limit()
                    .is_some_and(|limit| area.viewport.1 > limit)
            {
                return Ok(false);
            }
            let Some(active) = model.take_pending_reveal(list) else {
                return Ok(false);
            };
            let Ok(row) = tree.node(active) else {
                return Ok(false);
            };
            // Layout coordinates exclude the retained scroll transform. Count authored wrappers
            // on the way to this viewport, and never reveal a row in a different scroll area.
            let mut top = 0.;
            for node in row.ancestors() {
                if node.id() == viewport {
                    let height = f64::from(area.viewport.1);
                    let padding = 4_f64.min(height * 0.5);
                    let next = nearest_scroll_offset(
                        top,
                        f64::from(row.size().1),
                        f64::from(area.offset.1) + padding,
                        height - padding * 2.,
                    ) - padding;
                    return scroll.scroll_to(area.offset.0, next as f32);
                }
                top += f64::from(node.layout().location.y);
            }
            Ok(false)
        });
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
                    .viewport_limit()
                    .map_or_else(LengthPercentageAuto::auto, LengthPercentageAuto::length)
            }));
        let owner = context.clone();
        self.bindings.on_retire(move || {
            if let Ok(model) = owner.model()
                && model.0.list.get() == Some(list)
            {
                model.0.list.set(None);
                model.invalidate();
            }
        });
        self.context = Some(context.clone());
        Ok(())
    }
}
