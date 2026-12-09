//! The paragraph shapes once; native link leaves project those same prepared fragments.
use super::{
    anchor::AnchorSurface,
    content::{InlineContent, Part},
    owner::InlineOwner,
    widget::{InlineWidget, Retirement, WidgetHost},
};
use crate::{
    bindings::Bindings,
    prose::{
        ProseContext, TextLinkEvents,
        context::{Descendants, LinkRecipe},
    },
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RenderCtx, SceneInfo, Widget},
    elements::{Rect, Text, TextSelectionPolicyReading},
    errors::{Result, TeardownErrors},
    hit_test::result::{BoxHitTestResult, HitTestEntry},
    interaction::spatial_index::ClipRegion,
    layout::{Style, StyleExt},
    lib::{peniko::kurbo::Affine, taffy::Display},
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    text::{TextInlinePlacement, TextSpanPaint, TextSpanPaints, TextUnderline},
    var::StateCell,
};
use std::collections::HashMap;
pub(super) struct Composition {
    pub(super) content: InlineContent,
    pub(super) events: TextLinkEvents,
    pub(super) widgets: HashMap<String, InlineWidget>,
}

#[derive(WidgetTrace)]
pub(super) struct InlineBody {
    #[widget_trace]
    root: Box<Rect>,
    #[widget_trace]
    text: Box<Text>,
    #[widget_trace]
    anchors: Vec<AnchorSurface>,
    #[widget_trace]
    widgets: Vec<WidgetHost>,
    placements: HashMap<usize, TextInlinePlacement>,
    bindings: Bindings,
    selection_policy: TextSelectionPolicyReading,
    text_interaction: bool,
    context: Option<ProseContext>,
    descendants: Descendants,
    recipe: StateCell<Option<LinkRecipe>>,
    formatter: Option<gfx_ui::ids::ElementId>,
    prepared: Option<crate::prose::context::PreparationKey>,
    scroll: super::scroll::InlineScroll,
    owner: Option<InlineOwner>,
}
impl InlineBody {
    #[cfg(test)]
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: Option<ProseContext>,
        content: InlineContent,
        events: TextLinkEvents,
        formatter: gfx_ui::ids::ElementId,
    ) -> Result<()> {
        self.configure_composition(
            ctx,
            theme,
            context,
            Composition {
                content,
                events,
                widgets: HashMap::new(),
            },
            formatter,
        )
    }

    pub(super) fn configure_composition(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: Option<ProseContext>,
        composition: Composition,
        formatter: gfx_ui::ids::ElementId,
    ) -> Result<()> {
        ctx.validate_owner(self.id())?;
        let Composition {
            content,
            events,
            mut widgets,
        } = composition;
        self.context = context;
        self.formatter = Some(formatter);
        self.text
            .rich_text(content.source().clone())
            .visible(!content.is_empty())
            .semantic_role(SemanticRole::Label)
            .accessible_name(content.semantic_text());
        self.text.selectable(ctx)?;
        self.text.interaction_handle().set_tab_stop(false);
        if let Some(commands) = self.text.selection_commands() {
            self.root.register_command(ctx, &commands.copy)?;
            self.root.register_command(ctx, &commands.select_all)?;
        }
        let owner = InlineOwner::new(self.text.selection_handle(), self.text.id());
        let mut anchors = content.anchors.into_iter();
        for part in content.parts {
            match part {
                Part::Anchor => {
                    let spec = anchors.next().expect("anchor part has a source definition");
                    let mut anchor = AnchorSurface::build(ctx)?;
                    anchor.configure(ctx, theme, spec, events.clone(), owner.clone())?;
                    ctx.add_child(self.id(), anchor.id())?;
                    self.anchors.push(*anchor);
                }
                Part::Widget(index) => {
                    let atom = &content.widgets[index];
                    let widget = widgets
                        .remove(&atom.key)
                        .expect("validated native widget binding");
                    self.widgets
                        .push(WidgetHost::mount(ctx, self.id(), atom.metadata, widget)?);
                }
            }
        }
        self.owner = Some(owner);
        let tokens = theme.tokens.clone();
        let recipe = self.recipe.clone();
        let states: Vec<_> = self
            .anchors
            .iter()
            .map(|anchor| {
                (
                    anchor.spec.as_ref().unwrap().metadata,
                    anchor.control.state.clone(),
                    anchor.spec.as_ref().unwrap().direct,
                )
            })
            .collect();
        let mut inputs = vec![recipe.dependency(), tokens.dependency()];
        inputs.extend(states.iter().map(|(_, state, _)| state.dependency()));
        self.text.span_paints(self.bindings.value(inputs, move || {
            TextSpanPaints::new(states.iter().map(|(metadata, state, direct)| {
                let recipe = recipe.get_val().filter(|recipe| recipe.accepts(*direct));
                TextSpanPaint {
                    metadata: *metadata,
                    color: recipe.filter(|_| state.get_val().hovered).map(|recipe| {
                        if recipe.primary_hover() {
                            tokens.get_val().primary
                        } else {
                            tokens.get_val().foreground
                        }
                    }),
                    underline: recipe.map(|recipe| {
                        TextUnderline::new(recipe.offset(), 1.).expect("source offsets are finite")
                    }),
                }
            }))
            .expect("compiled anchor metadata is unique")
        }));
        Ok(())
    }
}
impl StyleExt for InlineBody {
    fn style(&self) -> &Style {
        self.root.style()
    }
    fn style_mut(&mut self) -> &mut Style {
        self.root.style_mut()
    }
}
impl Widget for InlineBody {
    const HAS_PORTALS: bool = true;

    fn root(&self) -> &impl Widget {
        self.root.as_ref()
    }
    fn root_mut(&mut self) -> &mut impl Widget {
        self.root.as_mut()
    }
    fn build(ctx: &mut BuildContext) -> Result<Box<Self>> {
        ctx.construct(|ctx| {
            let mut root = Rect::build(ctx)?;
            root.display(Display::Block)
                .width(pct(100.))
                .min_width(px(0.))
                .color(Color::TRANSPARENT);
            let mut text = Text::build(ctx)?;
            let scroll = super::scroll::InlineScroll::default();
            text.translate(&scroll.transform);
            text.width(pct(100.)).min_width(px(0.));
            ctx.add_child(root.id(), text.id())?;
            let bindings = Bindings::default();
            bindings.attach(ctx, root.id())?;
            let descendants = Descendants::new(ctx, root.as_ref());
            let selection_policy = TextSelectionPolicyReading::new(ctx, text.as_ref())?;
            Ok(Box::new(Self {
                root,
                text,
                anchors: Vec::new(),
                widgets: Vec::new(),
                placements: HashMap::new(),
                bindings,
                selection_policy,
                text_interaction: true,
                context: None,
                descendants,
                recipe: StateCell::new(None),
                formatter: None,
                prepared: None,
                scroll,
                owner: None,
            }))
        })
    }
    fn bind_interaction_transform(&mut self, t: &StateCell<Affine>) {
        self.root.bind_interaction_transform(t);
        self.text.bind_interaction_transform(t);
    }
    fn before_compute_layout(&mut self, ctx: &mut BuildContext, v: bool) -> Result<bool> {
        // A shared formatter is not an authored focus target inside a native button. Preserve
        // its local selection commands, but let passive text hits reach the real parent control.
        // Explicit Text declarations retain the caller's selectable surface.
        let text_interaction = self.selection_policy.read(ctx)?.allows_text_surface();
        if self.text_interaction != text_interaction {
            self.text_interaction = text_interaction;
            self.text
                .interaction_handle()
                .set_focus_target(text_interaction);
        }
        let explicit = self.context.as_ref();
        let key = self.descendants.key(ctx, explicit);
        if self.prepared != Some(key) {
            let recipe = self.descendants.inline_link_recipe(
                ctx,
                self.formatter.unwrap_or(self.id()),
                explicit,
            )?;
            self.recipe.set_if_changed(recipe);
            self.prepared = Some(key);
        }
        let visible = self.root.before_compute_layout(ctx, v)?;
        self.text.before_compute_layout(ctx, visible)?;
        for anchor in &mut self.anchors {
            anchor.before_compute_layout(ctx, visible)?;
        }
        for widget in &mut self.widgets {
            widget.prepare(ctx, visible)?;
        }
        Ok(visible)
    }
    fn after_compute_layout(&mut self, ctx: &mut SceneCtx) -> Result<SceneInfo> {
        let info = self.root.after_compute_layout(ctx)?;
        let mut child = ctx.transformed_child_ctx(
            (info.x, info.y),
            self.root.get_base().child_view_transform(),
        );
        self.text.after_compute_layout(&mut child)?;
        let focused = self
            .owner
            .as_ref()
            .and_then(InlineOwner::reveal_target)
            .and_then(|metadata| {
                self.anchors
                    .iter()
                    .find(|anchor| anchor.spec.as_ref().unwrap().metadata == metadata)
                    .map(|anchor| {
                        let spec = anchor.spec.as_ref().unwrap();
                        (spec.metadata, spec.range)
                    })
            });
        let viewport = self
            .context
            .as_ref()
            .map(|context| {
                context.viewport(&child.build_context(), self.formatter.unwrap_or(self.id()))
            })
            .transpose()?
            .flatten();
        if self.scroll.update(
            &self.text,
            focused,
            viewport,
            child.build_context().font_system,
        ) {
            // Position-only scene refresh: source text, shaped runs and line-clamp resources stay.
            self.text.after_compute_layout(&mut child)?;
        }
        let origin = self.text.get_base().get_child_origin();
        let layout = child.tree.layout(self.text.id())?;
        let paint_origin = (
            f64::from(origin.0) + f64::from(layout.border.left + layout.padding.left),
            f64::from(origin.1) + f64::from(layout.border.top + layout.padding.top),
        );
        for anchor in &mut self.anchors {
            anchor.paint_origin = paint_origin;
            anchor.geometry = self.text.inline_range_geometry(
                anchor.spec.as_ref().unwrap().range,
                child.build_context().font_system,
            );
            anchor.after_compute_layout(&mut child)?;
        }
        if !self.widgets.is_empty() {
            self.placements.clear();
            let transform = self
                .text
                .with_prepared_layout(|layout| {
                    self.placements
                        .extend(layout.inline_objects().map(|atom| (atom.metadata, atom)));
                    layout.content_to_window()
                })
                .unwrap_or(Affine::IDENTITY);
            let mut changed = false;
            for widget in &mut self.widgets {
                changed |= widget.place(
                    &mut child,
                    self.placements.get(&widget.metadata()).copied(),
                    transform,
                )?;
            }
            if changed {
                // A first measurement or changed intrinsic extent may alter line breaks.
                // Retry this frame before paint or native input sees stale placement.
                self.text
                    .set_inline_objects(self.widgets.iter().filter_map(WidgetHost::metrics))?;
                ctx.request_redraw();
            }
        }
        Ok(info)
    }
    fn contains_point(&self, p: (f32, f32)) -> Result<bool> {
        self.root.contains_point(p)
    }
    fn hit_test(
        &self,
        r: &mut BoxHitTestResult,
        p: (f32, f32),
        c: Option<&ClipRegion>,
    ) -> Result<bool> {
        if r.ignores_subtree(self.id())
            || !self.is_visible()
            || !self.interaction_handle().is_enabled()
        {
            return Ok(false);
        }
        if c.is_none_or(|c| c.region.contains_point(p.0, p.1)) {
            let mut hit = false;
            for widget in self.widgets.iter().rev() {
                if widget.hit_test(r, p, c)? {
                    hit = true;
                    break;
                }
            }
            if !hit {
                for anchor in self.anchors.iter().rev() {
                    if anchor.hit_test(r, p, c)? {
                        hit = true;
                        break;
                    }
                }
            }
            if hit || (self.text_interaction && self.text.hit_test(r, p, c)?) {
                r.add(HitTestEntry {
                    target: self.id(),
                    position: p,
                    cursor: self.get_base().get_cursor(),
                });
                return Ok(true);
            }
        }
        self.root.hit_test(r, p, c)
    }
    fn render(&mut self, ctx: &mut RenderCtx) -> Recording {
        self.root.render(ctx)?;
        ctx.render_widget(self.text.as_mut())?;
        for anchor in &mut self.anchors {
            ctx.render_widget(anchor)?;
        }
        for widget in &mut self.widgets {
            widget.render(ctx)?;
        }
        Recording::Continue(())
    }
    fn render_portals(&mut self, ctx: &mut RenderCtx) -> Recording {
        for widget in &mut self.widgets {
            widget.render_portals(ctx)?;
        }
        Recording::Continue(())
    }
    fn hit_test_portals(&self, result: &mut BoxHitTestResult, point: (f32, f32)) -> Result<bool> {
        for widget in self.widgets.iter().rev() {
            if widget.hit_test_portals(result, point)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn drop_widget(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mut errors = TeardownErrors::default();
        for anchor in &mut self.anchors {
            errors.record(anchor.drop_widget(ctx));
        }
        for widget in &mut self.widgets {
            errors.record(widget.retire(ctx, Retirement::Widget));
        }
        errors.record(self.text.drop_widget(ctx));
        errors.record(self.root.drop_widget(ctx));
        errors.finish()
    }
    fn drop_events(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mut errors = TeardownErrors::default();
        for anchor in &mut self.anchors {
            errors.record(anchor.drop_events(ctx));
        }
        for widget in &mut self.widgets {
            errors.record(widget.retire(ctx, Retirement::Events));
        }
        errors.record(self.text.drop_events(ctx));
        errors.record(self.root.drop_events(ctx));
        errors.finish()
    }
    fn drop_animations(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mut errors = TeardownErrors::default();
        for anchor in &mut self.anchors {
            errors.record(anchor.drop_animations(ctx));
        }
        for widget in &mut self.widgets {
            errors.record(widget.retire(ctx, Retirement::Animations));
        }
        errors.record(self.text.drop_animations(ctx));
        errors.record(self.root.drop_animations(ctx));
        errors.finish()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod scroll_tests;
