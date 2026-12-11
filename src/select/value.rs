//! Value publishes measured world geometry even in an offscreen/native layout transaction.
use super::SelectContext;
use crate::{
    bindings::Bindings,
    data::{Attributes, Provider},
    owner::Owner,
};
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
type PublishGeometry = Box<dyn FnOnce(&BuildContext) -> anyhow::Result<()>>;
#[derive(WidgetTrace)]
pub struct SelectValue {
    #[widget_trace]
    inner: Box<Surface>,
    owner: Owner,
    source: Provider,
    bindings: Bindings,
    geometry: StateCell<Option<crate::anchored::AnchorRect>>,
    publish_geometry: Option<PublishGeometry>,
    visible: bool,
}
impl SelectValue {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let inner = Surface::build(ctx)?;
        let owner = Owner::new(ctx, inner.root.as_ref(), "Select Value")?;
        let source = Provider::slot(ctx, inner.root.as_ref(), "select-value")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        Ok(Box::new(Self {
            inner,
            owner,
            source,
            bindings,
            geometry: StateCell::new(None),
            publish_geometry: None,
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
        let view = model.view();
        let empty = view.empty.clone();
        let attributes = self.bindings.value([empty.dependency()], move || {
            let attributes = Attributes::default().with("slot", "select-value");
            if empty.get_val() {
                attributes.with("placeholder", "")
            } else {
                attributes
            }
        });
        self.source.bind(ctx, attributes.as_state())?;
        let (id, geometry, bindings) = (self.id(), self.geometry.clone(), self.bindings.clone());
        // Value erases T, but still publishes its typed owner's geometry only on committed traversal.
        self.publish_geometry = Some(Box::new(move |ctx| {
            model.register_value(ctx, id, &geometry, &bindings)
        }));
        let placeholder = placeholder.to_owned();
        let text = self.bindings.value(
            [view.text.dependency(), view.show_placeholder.dependency()],
            move || {
                if view.show_placeholder.get_val() {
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
        if let Some(publish) = self.publish_geometry.take() {
            publish(ctx)?;
        }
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
