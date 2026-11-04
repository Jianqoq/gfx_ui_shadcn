//! Source Header + Trigger composition; ARIA disability preserves Tab focus and suppresses hits.
mod control;
mod view;
use super::AccordionItemContext;
use crate::{bindings::Bindings, theme::Theme};
use gfx_ui::{
    build::{BuildContext, Recording, RenderCtx, SceneInfo, Widget},
    elements::{DynChildren, Rect},
    errors::Result,
    hit_test::result::BoxHitTestResult,
    ids::ElementId,
    interaction::spatial_index::ClipRegion,
    layout::{LayoutTreeScope, Style, StyleExt},
    lib::peniko::kurbo::Affine,
    macros::WidgetTrace,
    scene::scene_ctx::SceneCtx,
    var::StateCell,
};
use view::TriggerView;

#[derive(Clone, Copy, Default)]
pub struct AccordionTriggerProps<'a> {
    pub label: &'a str,
    pub accessible_name: Option<&'a str>,
    pub disabled: Option<&'a StateCell<bool>>,
    pub has_custom_content: bool,
}
#[derive(WidgetTrace)]
pub struct AccordionTrigger {
    #[widget_trace]
    view: Box<TriggerView>,
    bindings: Bindings,
    scope: LayoutTreeScope,
    availability: crate::fieldset::Reading,
}
impl AccordionTrigger {
    /// The source component includes an h3 wrapper; this is the actual button's ID.
    pub fn control_id(&self) -> ElementId {
        self.view.button.id()
    }
    pub fn button_mut(&mut self) -> &mut Rect {
        self.view.button.as_mut()
    }
    pub fn header_mut(&mut self) -> &mut Rect {
        self.view.header.as_mut()
    }
    pub fn content_mut(&mut self) -> &mut DynChildren {
        self.view.content.as_mut()
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &AccordionItemContext,
        props: AccordionTriggerProps<'_>,
    ) -> Result<()> {
        // Element IDs are only unique within a window. Validate ownership before touching
        // hooks or metadata; a foreign tree can contain numerically identical IDs.
        if self.scope != *ctx.tree.scope() {
            return Err(anyhow::anyhow!("AccordionTrigger belongs to another window").into());
        }
        if !ctx.tree.has_node(self.id()) {
            return Err(anyhow::anyhow!("AccordionTrigger has retired").into());
        }
        self.view.configure(
            ctx,
            theme,
            context,
            props,
            &self.bindings,
            &self.availability.source(),
        )
    }
}
// Style overrides belong to the source Trigger button, not its generated Header wrapper.
impl StyleExt for AccordionTrigger {
    fn style(&self) -> &Style {
        self.view.button.style()
    }
    fn style_mut(&mut self) -> &mut Style {
        self.view.button.style_mut()
    }
}
impl Widget for AccordionTrigger {
    const HAS_PORTALS: bool = <TriggerView as Widget>::HAS_PORTALS;
    fn root(&self) -> &impl Widget {
        self.view.header.as_ref()
    }
    fn root_mut(&mut self) -> &mut impl Widget {
        self.view.header.as_mut()
    }
    fn build(ctx: &mut BuildContext) -> Result<Box<Self>> {
        let view = TriggerView::build(ctx)?;
        let availability = crate::fieldset::Reading::new(ctx, view.button.as_ref())?;
        let bindings = Bindings::default();
        bindings.attach(ctx, view.id())?;
        Ok(Box::new(Self {
            view,
            bindings,
            scope: ctx.tree.scope().clone(),
            availability,
        }))
    }
    fn bind_interaction_transform(&mut self, t: &StateCell<Affine>) {
        self.view.bind_interaction_transform(t)
    }
    fn before_compute_layout(&mut self, ctx: &mut BuildContext, visible: bool) -> Result<bool> {
        self.availability.prepare(ctx)?;
        self.view.before_compute_layout(ctx, visible)
    }
    fn after_compute_layout(&mut self, ctx: &mut SceneCtx) -> Result<SceneInfo> {
        self.view.after_compute_layout(ctx)
    }
    fn render(&mut self, ctx: &mut RenderCtx) -> Recording {
        self.view.render(ctx)
    }
    fn render_portals(&mut self, ctx: &mut RenderCtx) -> Recording {
        self.view.render_portals(ctx)
    }
    fn render_drag_preview(&mut self, ctx: &mut RenderCtx, source: ElementId) -> Recording<bool> {
        self.view.render_drag_preview(ctx, source)
    }
    fn render_drag_preview_companions(
        &mut self,
        ctx: &mut RenderCtx,
        source: ElementId,
    ) -> Recording {
        self.view.render_drag_preview_companions(ctx, source)
    }
    fn hit_test(
        &self,
        hits: &mut BoxHitTestResult,
        pos: (f32, f32),
        clip: Option<&ClipRegion>,
    ) -> Result<bool> {
        // Guard the complete subtree. Disabling only the button Rect leaves its text/content
        // hit-testable and incorrectly focuses an ARIA-disabled disclosure on pointer press.
        if self.view.control.disabled.get_val() || self.availability.is_disabled() {
            Ok(false)
        } else {
            self.view.hit_test(hits, pos, clip)
        }
    }
    fn hit_test_portals(&self, hits: &mut BoxHitTestResult, pos: (f32, f32)) -> Result<bool> {
        self.view.hit_test_portals(hits, pos)
    }
    fn contains_point(&self, pos: (f32, f32)) -> Result<bool> {
        self.view.contains_point(pos)
    }
    fn drop_events(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.view.drop_events(ctx)
    }
    fn drop_animations(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.view.drop_animations(ctx)
    }
    fn drop_widget(&mut self, ctx: &mut BuildContext) -> Result<()> {
        self.view.drop_widget(ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accordion::{
        Accordion, AccordionEvents, AccordionItem, AccordionItemEvents, AccordionItemProps,
        AccordionState,
    };
    use gfx_ui::{animation::VisualTransition, testing::with_build_context};
    #[test]
    fn focus_palette_uses_the_source_transition_and_instant_policy_cancels_it() {
        with_build_context(|ctx| {
            let theme = Theme::default();
            let mut root = Accordion::build(ctx).unwrap();
            root.configure(ctx, &AccordionState::default(), AccordionEvents::default())
                .unwrap();
            let mut item: Box<AccordionItem> = AccordionItem::build(ctx).unwrap();
            item.configure(
                ctx,
                &theme,
                &root.context(),
                AccordionItemProps::default(),
                AccordionItemEvents::default(),
            )
            .unwrap();
            let mut trigger = AccordionTrigger::build(ctx).unwrap();
            trigger
                .configure(
                    ctx,
                    &theme,
                    &item.context(),
                    AccordionTriggerProps {
                        label: "Focus transition",
                        ..Default::default()
                    },
                )
                .unwrap();
            ctx.animation_manager.update_animations().unwrap();
            assert!(!ctx.animation_manager.has_running_animations());
            trigger.view.control.focused.set(true);
            assert!(
                ctx.animation_manager.has_running_animations(),
                "focus border/ring skipped the source transition-all timing"
            );
            theme.motion.set(VisualTransition::Instant);
            ctx.animation_manager.update_animations().unwrap();
            assert!(!ctx.animation_manager.has_running_animations());
        });
    }
}
