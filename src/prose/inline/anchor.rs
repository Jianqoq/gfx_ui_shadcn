//! A source-projected anchor owns native semantics and events, without measuring another word.
use super::{content::Anchor, owner::InlineOwner};
use crate::{bindings::Bindings, interaction::Control, prose::TextLinkEvents, theme::Theme};
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RenderCtx, SceneInfo, Widget},
    elements::{Icon, Rect, TextRangeGeometry},
    errors::{Result, TeardownErrors},
    hit_test::result::BoxHitTestResult,
    input::{CursorIcon, MouseButton},
    interaction::{ActivationKeys, component_event::ActivationSource, spatial_index::ClipRegion},
    layout::{Style, StyleExt},
    lib::peniko::kurbo::{Affine, Rect as Bounds},
    macros::WidgetTrace,
    prelude::*,
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    utils::scene::update_scene_rect,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};
#[derive(WidgetTrace)]
pub(super) struct AnchorSurface {
    #[widget_trace]
    root: Box<Rect>,
    #[widget_trace]
    ring: Box<Icon>,
    outline: crate::focus_outline::AutoOutline,
    pub paint_origin: (f64, f64),
    pub spec: Option<Anchor>,
    pub geometry: Option<TextRangeGeometry>,
    pub control: Control,
    bindings: Bindings,
}
impl AnchorSurface {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        spec: Anchor,
        events: TextLinkEvents,
        owner: InlineOwner,
    ) -> Result<()> {
        let actionable = spec.href.is_some();
        let selection = owner.selection.clone();
        let selection_owner = owner.element;
        self.control.install_with_keys(
            self.root.as_mut(),
            ctx,
            &self.bindings,
            &StateCell::new(false),
            ActivationKeys::Enter,
        );
        self.root.accessible_name(spec.name.clone());
        if let Some(href) = &spec.href {
            self.root
                .semantic_role(SemanticRole::Link)
                .semantic_url(href.clone());
            self.root.cursor_icon(CursorIcon::Pointer);
        } else {
            self.root.semantic_role(SemanticRole::Label);
            self.root.cursor_icon(CursorIcon::Text);
        }
        let current = Rc::new(Cell::new(true));
        let retire = current.clone();
        self.bindings.on_retire(move || retire.set(false));
        if let (Some(href), Some(handler)) = (spec.href.clone(), events.on_activate) {
            let selected = selection.clone();
            self.root.on_activated(ctx, move |e| {
                if current.get()
                    && (!matches!(e.event.source, ActivationSource::Pointer { .. })
                        || !selected.has_selection())
                {
                    handler(&href, e)?;
                }
                Ok(())
            });
        }
        let pressed = selection.clone();
        self.root.on_mouse_down(ctx, MouseButton::Left, move |e| {
            pressed.set_visible(true);
            if !actionable {
                e.request_focus_with_visibility(selection_owner, false);
            }
            pressed.pointer_pressed(e.event.x, e.event.y)?;
            Ok(())
        });
        let dragging = selection.clone();
        self.root.on_drag_started(ctx, move |e| {
            dragging.pointer_drag_started(e.event.start_x, e.event.start_y, e.event.x, e.event.y);
            Ok(())
        });
        let dragging = selection.clone();
        self.root.on_drag(ctx, move |e| {
            dragging.extend_to(e.event.x, e.event.y);
            Ok(())
        });
        let metadata = spec.metadata;
        let focus = owner.clone();
        self.root.on_focused(ctx, move |e| {
            selection.set_visible(true);
            if actionable && focus.focused(metadata, e.event.origin) {
                e.request_redraw();
            }
            Ok(())
        });
        self.root.on_blurred(ctx, move |e| {
            if owner.blurred(metadata) {
                e.request_redraw();
            }
            Ok(())
        });
        let state = self.control.state.clone();
        self.ring
            .visible(&self.bindings.cell([state.dependency()], move || {
                actionable && state.get_val().focused
            }));
        self.outline.bind(self.ring.as_mut(), &self.bindings, theme);
        // Focus/selection registration advertises native focus capability. Apply the final
        // anchor policy afterwards so a non-navigable placeholder remains absent from Tab.
        self.root.interaction_handle().set_focus_target(actionable);
        self.root
            .interaction_handle()
            .set_activation_target(actionable);
        self.spec = Some(spec);
        Ok(())
    }
}
impl StyleExt for AnchorSurface {
    fn style(&self) -> &Style {
        self.root.style()
    }
    fn style_mut(&mut self) -> &mut Style {
        self.root.style_mut()
    }
}
impl Widget for AnchorSurface {
    fn root(&self) -> &impl Widget {
        self.root.as_ref()
    }
    fn root_mut(&mut self) -> &mut impl Widget {
        self.root.as_mut()
    }
    fn bind_interaction_transform(&mut self, _: &StateCell<Affine>) {} // Source geometry already owns this matrix.
    fn build(ctx: &mut BuildContext) -> Result<Box<Self>> {
        ctx.construct(|ctx| {
            let mut root = Rect::build(ctx)?;
            root.color(Color::TRANSPARENT)
                .position(absolute())
                .width(px(0.))
                .height(px(0.));
            let mut ring = Icon::build(ctx)?;
            ring.position(absolute())
                .width(px(0.))
                .height(px(0.))
                .visible(false)
                .pixel_snap(false)
                .exclude_from_semantics();
            ring.interaction_handle().set_enabled(false);
            ctx.add_child(root.id(), ring.id())?;
            let bindings = Bindings::default();
            bindings.attach(ctx, root.id())?;
            Ok(Box::new(Self {
                root,
                ring,
                outline: crate::focus_outline::AutoOutline::default(),
                paint_origin: (0., 0.),
                spec: None,
                geometry: None,
                control: Control::default(),
                bindings,
            }))
        })
    }
    fn before_compute_layout(&mut self, ctx: &mut BuildContext, v: bool) -> Result<bool> {
        let visible = self.root.before_compute_layout(ctx, v)?;
        self.ring.before_compute_layout(ctx, visible)?;
        Ok(visible)
    }
    fn after_compute_layout(&mut self, ctx: &mut SceneCtx) -> Result<SceneInfo> {
        let transform = self
            .geometry
            .as_ref()
            .map_or(Affine::IDENTITY, |g| g.transform);
        let window_bounds = self
            .geometry
            .as_ref()
            .into_iter()
            .flat_map(|g| g.rects.iter())
            .map(|&(x, y, w, h)| {
                transform.transform_rect_bbox(Bounds::new(
                    x.into(),
                    y.into(),
                    (x + w).into(),
                    (y + h).into(),
                ))
            })
            .reduce(|a, b| a.union(b))
            .unwrap_or(Bounds::ZERO);
        let info = update_scene_rect(
            &mut ctx.projected_child_ctx(Affine::IDENTITY),
            self.root.as_mut(),
            window_bounds,
        )?;
        let bounds = if self.ring.is_visible() {
            let fragments = self
                .geometry
                .as_ref()
                .map_or(&[][..], |g| g.rects.as_slice());
            self.outline
                .prepare(self.ring.as_mut(), fragments, self.paint_origin)?
        } else {
            Bounds::ZERO
        };
        update_scene_rect(
            &mut ctx.projected_child_ctx(transform),
            self.ring.as_mut(),
            bounds,
        )?;
        Ok(info)
    }
    fn contains_point(&self, p: (f32, f32)) -> Result<bool> {
        Ok(self.geometry.as_ref().is_some_and(|g| g.contains_point(p)))
    }
    fn hit_test(
        &self,
        r: &mut BoxHitTestResult,
        p: (f32, f32),
        c: Option<&ClipRegion>,
    ) -> Result<bool> {
        if !self.contains_point(p)? {
            return Ok(false);
        }
        self.root.hit_test(r, p, c)
    }
    fn render(&mut self, ctx: &mut RenderCtx) -> Recording {
        self.root.render(ctx)?;
        self.ring.render(ctx)
    }
    fn drop_widget(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mut errors = TeardownErrors::default();
        errors.record(self.ring.drop_widget(ctx));
        errors.record(self.root.drop_widget(ctx));
        errors.finish()
    }
    fn drop_events(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mut errors = TeardownErrors::default();
        errors.record(self.ring.drop_events(ctx));
        errors.record(self.root.drop_events(ctx));
        errors.finish()
    }
    fn drop_animations(&mut self, ctx: &mut BuildContext) -> Result<()> {
        let mut errors = TeardownErrors::default();
        errors.record(self.ring.drop_animations(ctx));
        errors.record(self.root.drop_animations(ctx));
        errors.finish()
    }
}
