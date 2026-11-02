//! Value publishes measured world geometry even in an offscreen/native layout transaction.
use super::SelectContext;
use crate::{bindings::Bindings, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    elements::Text,
    macros::{WidgetTrace, component},
    scene::scene_ctx::SceneCtx,
    text::{TextOverflow, TextWrap},
    var::StateCell,
};
#[component(hierarchy:root)]
pub(super) struct Surface {
    #[child]
    pub root: Text,
}
#[derive(WidgetTrace)]
pub struct SelectValue {
    #[widget_trace]
    inner: Box<Surface>,
    owner: Owner,
    bindings: Bindings,
    geometry: StateCell<Option<crate::anchored::AnchorRect>>,
    visible: bool,
}
impl SelectValue {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Surface::build(ctx)?;
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select Value")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            bindings,
            geometry: StateCell::new(None),
            visible: true,
        }))
    }
    pub fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        context: &SelectContext<T>,
        placeholder: &str,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        let model = context.model()?;
        model.validate(ctx)?;
        self.bindings.clear();
        model.register_value(ctx, self.id(), &self.geometry, &self.bindings)?;
        let view = model.view();
        let placeholder = placeholder.to_owned();
        let text = self.bindings.value(
            [view.text.dependency(), view.empty.dependency()],
            move || {
                if view.empty.get_val() {
                    placeholder.clone()
                } else {
                    view.text.get_ref().clone()
                }
            },
        );
        self.inner.root.text(&text).overflow(TextOverflow::Clip);
        self.inner.root.wrap(TextWrap::None);
        Ok(())
    }
    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.visible = self.inner.before_compute_layout(ctx, visible)?;
        if !self.visible {
            self.geometry.set_if_changed(None);
        }
        Ok(self.visible)
    }
    fn measured(&mut self, _: &mut SceneCtx) -> gfx_ui::errors::Result<bool> {
        if self.visible {
            let b = self.inner.root.get_base().world_bounds();
            self.geometry
                .set_if_changed(Some(crate::anchored::AnchorRect {
                    x: b.x0,
                    y: b.y0,
                    width: b.width(),
                    height: b.height(),
                }));
        }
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
crate::native_alias::native_alias!([]SelectValue => Surface,build:Self::construct,before:Self::before,hit:Self::hit,after:Self::measured);
