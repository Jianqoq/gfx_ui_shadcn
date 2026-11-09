//! One portal, one animated chrome, and measured content independent of the animated viewport.
use super::{AnchorRect, Placement, Position, model::Model};
use crate::{
    anchored::resolve_dropdown,
    bindings::Bindings,
    direction::Direction,
    motion,
    native_alias::native_alias,
    theme::{Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget, WidgetTraceNode},
    elements::{DynChildren, DynChildrenHandle, Rect},
    ids::ElementId,
    layout::StyleExt,
    lib::{
        peniko::kurbo::Affine,
        taffy::{Dimension, LengthPercentageAuto, Overflow},
    },
    macros::{WidgetTrace, component},
    motion::{Ease, MotionPolicy},
    prelude::*,
    props::{BorderRadius, RectShadow, RectShadowLayer},
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
    var::StateCell,
};
use std::{cell::Cell, rc::Rc};

mod transition;
pub(super) use transition::Presentation;
use transition::{OPEN_EASE, OPEN_TIME, POSITION_TIME, bind_presentation, timed};

#[derive(Clone, Copy, Default, PartialEq)]
struct Pair(f32, f32);

impl motion::Value for Pair {
    type Ramp = (Self, Self);
    fn prepare(start: Self, end: Self) -> Self::Ramp {
        (start, end)
    }
    fn sample((a, b): Self::Ramp, p: f32) -> Self {
        Self(a.0 + (b.0 - a.0) * p, a.1 + (b.1 - a.1) * p)
    }
}

type Target = StateCell<(Pair, MotionPolicy, Ease)>;

#[derive(Clone, Copy)]
pub struct NavigationMenuPositionerProps<'a> {
    pub position: Position,
    pub position_source: Option<&'a StateCell<Position>>,
    /// CSS inline direction affects physical alignment independently of keyboard direction.
    pub layout_direction: Option<&'a StateCell<Direction>>,
}
impl Default for NavigationMenuPositionerProps<'_> {
    fn default() -> Self {
        Self {
            position: Position {
                side_offset: 8.0,
                align: super::Align::Start,
                ..Position::default()
            },
            position_source: None,
            layout_direction: None,
        }
    }
}

#[doc(hidden)]
#[component(hierarchy:root {carrier {popup {viewport {body}}}})]
pub struct PositionerView {
    #[child]
    root: Rect,
    #[child]
    #[portal]
    #[view_transform]
    carrier: Rect,
    #[child]
    #[view_transform]
    #[opacity]
    popup: Rect,
    #[child]
    #[clip]
    viewport: Rect,
    #[child]
    body: DynChildren,
}

#[derive(WidgetTrace)]
pub struct NavigationMenuPositioner {
    #[widget_trace]
    inner: Box<PositionerView>,
    bindings: Bindings,
    boundary: crate::portal_boundary::Boundary,
    position: StateCell<Position>,
    flow: StateCell<Direction>,
    direction: StateCell<Direction>,
    viewport: StateCell<(f32, f32)>,
    anchor: StateCell<Option<AnchorRect>>,
    panel: StateCell<Option<ElementId>>,
    fade: StateCell<f32>,
    target_position: Target,
    target_size: Target,
    displayed_position: StateCell<Pair>,
    displayed_size: StateCell<Pair>,
    base_origin: StateCell<(f32, f32)>,
    pub(super) bounds: StateCell<Option<AnchorRect>>,
    pub(super) placement: StateCell<Option<Placement>>,
    measured: Option<(f32, f32)>,
    motion: StateCell<MotionPolicy>,
    project: Option<Projection>,
    last_open: Cell<bool>,
    complete: Cell<Option<bool>>,
}

type Projection = Rc<dyn Fn(&mut SceneCtx, Option<bool>) -> anyhow::Result<()>>;

impl NavigationMenuPositioner {
    fn construct(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<Self>> {
        let mut inner = PositionerView::build(ctx)?;
        let boundary = crate::portal_boundary::Boundary::new(
            ctx,
            inner.root.as_ref(),
            inner.carrier.as_ref(),
        )?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        inner
            .root
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .width(px(0.0))
            .height(px(0.0))
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip);
        inner
            .carrier
            .color(Color::TRANSPARENT)
            .position(absolute())
            .inset_left(px(0.0))
            .inset_top(px(0.0))
            .visible(false);
        inner
            .popup
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_shrink(0.0)
            .semantic_role(SemanticRole::Navigation);
        inner.popup.interaction_handle().set_focus_target(true);
        inner.popup.interaction_handle().set_tab_stop(false);
        inner
            .viewport
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_shrink(0.0);
        inner
            .body
            .flex_shrink(0.0)
            .align_items(align_start())
            .flex_direction(flex_column())
            .width(Dimension::max_content())
            .height(Dimension::max_content());
        Ok(Box::new(Self {
            inner,
            bindings,
            boundary,
            position: StateCell::new(Position::default()),
            flow: StateCell::new(Direction::Ltr),
            direction: StateCell::new(Direction::Ltr),
            viewport: StateCell::new(ctx.viewport_size().unwrap_or((960.0, 720.0))),
            anchor: StateCell::default(),
            panel: StateCell::default(),
            fade: StateCell::default(),
            target_position: StateCell::new((Pair::default(), MotionPolicy::Instant, OPEN_EASE)),
            target_size: StateCell::new((Pair::default(), MotionPolicy::Instant, OPEN_EASE)),
            displayed_position: StateCell::default(),
            displayed_size: StateCell::default(),
            base_origin: StateCell::default(),
            bounds: StateCell::default(),
            placement: StateCell::default(),
            measured: None,
            motion: StateCell::new(MotionPolicy::Instant),
            project: None,
            last_open: Cell::default(),
            complete: Cell::default(),
        }))
    }

    pub fn body(&self) -> DynChildrenHandle {
        self.inner.body.handle()
    }

    pub fn surface_mut(&mut self) -> &mut Rect {
        &mut self.inner.popup
    }

    pub fn positioner_mut(&mut self) -> &mut Rect {
        &mut self.inner.carrier
    }

    /// Register typed portal content. Inactive content retires after exit unless kept mounted.
    pub fn mount_content<T, W, F>(
        &self,
        ctx: &BuildContext,
        theme: &Theme,
        item: &super::NavigationMenuItemContext<T>,
        keep_mounted: bool,
        configure: F,
    ) -> gfx_ui::errors::Result<()>
    where
        T: Clone + PartialEq + 'static,
        W: Widget + StyleExt + WidgetTraceNode + 'static,
        F: for<'a> Fn(
                &mut Box<super::NavigationMenuContent<W>>,
                &mut BuildContext<'a>,
                &super::NavigationMenuContentContext<T>,
            ) -> gfx_ui::errors::Result<()>
            + 'static,
    {
        let model = item.menu.validate(ctx)?;
        if model.popup_id() != self.popup_id() {
            return Err(anyhow::anyhow!("navigation content belongs to another positioner").into());
        }
        let host = self.body();
        let remove_host = host.clone();
        let configure = Rc::new(configure);
        let theme = theme.clone();
        let owner = item.clone();
        model.register_source(
            item.value.clone(),
            keep_mounted,
            Rc::new(move || {
                let configure = configure.clone();
                let theme = theme.clone();
                let item = owner.clone();
                Ok(
                    host.push_with::<super::NavigationMenuContent<W>, _>(move |panel, ctx| {
                        let content = panel.configure(ctx, &theme, &item)?;
                        configure(panel, ctx, &content)
                    })?,
                )
            }),
            Rc::new(move |child| Ok(remove_host.remove(child)?)),
        )?;
        Ok(())
    }

    pub fn popup_id(&self) -> ElementId {
        self.inner.popup.id()
    }

    pub fn placement(&self) -> StateCell<Option<Placement>> {
        self.placement.clone()
    }

    pub(super) fn configure<T: Clone + PartialEq + 'static>(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        props: NavigationMenuPositionerProps<'_>,
        model: &Rc<Model<T>>,
    ) -> gfx_ui::errors::Result<()> {
        let position = props
            .position_source
            .cloned()
            .unwrap_or_else(|| StateCell::new(props.position));
        position.get_val().validate()?;
        self.bindings.clear();
        self.inner.popup.drop_events(ctx)?;
        self.position = position;
        self.flow = props.layout_direction.cloned().unwrap_or_default();
        self.direction = model.direction.source();
        self.panel = model.active_panel.clone();
        self.anchor = model.anchor.clone();
        self.motion = theme.motion.clone();
        self.measured = None;
        let context = model.context();
        self.project = Some(Rc::new(move |scene, completed| {
            if let Ok(model) = context.model() {
                model.flush_focus(scene)?;
                if let Some(open) = completed {
                    model.completion(open)?;
                }
            }
            Ok(())
        }));
        let id = self.popup_id();
        let b = &self.bindings;
        let visual = model.presentation.clone();
        self.fade = visual.fade.clone();
        bind_presentation(ctx, id, theme, model, b);
        self.displayed_position = motion::bind_target(ctx, id, b, &self.target_position);
        self.displayed_size = motion::bind_target(ctx, id, b, &self.target_size);
        let v = self.displayed_size.clone();
        self.inner
            .carrier
            .width(&b.cell([v.dependency()], move || Dimension::length(v.get_val().0)));
        let v = self.displayed_size.clone();
        self.inner
            .carrier
            .height(&b.cell([v.dependency()], move || Dimension::length(v.get_val().1)));
        let v = self.displayed_position.clone();
        let origin = self.base_origin.clone();
        self.inner
            .carrier
            .translate(&b.cell([v.dependency(), origin.dependency()], move || {
                let Pair(left, top) = v.get_val();
                let (x, y) = origin.get_val();
                Affine::translate((f64::from(left - x), f64::from(top - y)))
            }));

        let (fade, placement) = (self.fade.clone(), self.placement.clone());
        let f = fade.clone();
        let pp = placement.clone();
        self.inner.popup.opacity(
            &b.cell([fade.dependency(), placement.dependency()], move || {
                if pp.get_val().is_some_and(|p| !p.anchor_hidden) {
                    f.get_val()
                } else {
                    0.0
                }
            }),
        );
        self.inner.popup.translate(&b.cell(
            [fade.dependency(), placement.dependency()],
            move || {
                let origin = placement.get_val().map_or((0.0, 0.0), |p| p.origin);
                let scale = 0.9 + 0.1 * f64::from(fade.get_val());
                Affine::translate(origin)
                    * Affine::scale(scale)
                    * Affine::translate((-origin.0, -origin.1))
            },
        ));
        let f = self.fade.clone();
        self.inner
            .popup
            .pixel_snap_scope(&b.cell([f.dependency()], move || f.get_val() == 1.0));
        let pose = visual.panels.clone();
        self.inner
            .carrier
            .visible(&b.cell([pose.dependency()], move || {
                let p = pose.get_val();
                p.active.is_some() || p.outgoing.is_some()
            }));
        let (active, placement) = (self.panel.clone(), self.placement.clone());
        let interactive = b.cell([active.dependency(), placement.dependency()], move || {
            active.get_val().is_some() && placement.get_val().is_some_and(|p| !p.anchor_hidden)
        });
        let (handle, semantics) = (
            self.inner.popup.interaction_handle(),
            self.inner.popup.semantics_handle(),
        );
        b.watch(interactive.as_state(), move |interactive| {
            handle.set_enabled(interactive);
            semantics.set_excluded(!interactive);
        });

        let tokens = theme.tokens.clone();
        self.inner
            .popup
            .color(b.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().popover)
            }));
        let (tokens, style) = (theme.tokens.clone(), theme.style.clone());
        self.inner.popup.border_radius(&b.cell(
            [tokens.dependency(), style.dependency()],
            move || {
                BorderRadius::all(
                    tokens.get_val().radius
                        * if style.get_val() == crate::style::Style::Nova {
                            1.0
                        } else {
                            0.8
                        },
                )
            },
        ));
        let tokens = theme.tokens.clone();
        self.inner
            .popup
            .shadows(b.value([tokens.dependency()], move || {
                vec![
                    RectShadowLayer::new(
                        RectShadow::new(0.0, 0.0, 0.0).outer().spread(1.0),
                        alpha(tokens.get_val().foreground, 0.1),
                    ),
                    RectShadowLayer::new(
                        RectShadow::new(0.0, 1.0, 3.0).outer(),
                        alpha(Color::BLACK, 0.1),
                    ),
                    RectShadowLayer::new(
                        RectShadow::new(0.0, 1.0, 2.0).outer().spread(-1.0),
                        alpha(Color::BLACK, 0.1),
                    ),
                ]
            }));

        let viewport = self.viewport.clone();
        self.inner
            .body
            .max_width(&b.cell([viewport.dependency()], move || {
                LengthPercentageAuto::length((viewport.get_val().0 - 10.0).max(0.0))
            }));
        let context = model.context();
        self.inner.popup.on_dismiss_requested(ctx, move |event| {
            if let Ok(model) = context.model() {
                model.dismiss(event)?;
            }
            Ok(())
        });
        Ok(())
    }

    fn before(&mut self, ctx: &mut BuildContext, visible: bool) -> gfx_ui::errors::Result<bool> {
        self.boundary.prepare(ctx)?;
        if let Some(viewport) = ctx.viewport_size() {
            self.viewport.set_if_changed(viewport);
        }
        self.inner.before_compute_layout(ctx, visible)
    }

    fn measure(&mut self, ctx: &SceneCtx) -> gfx_ui::errors::Result<bool> {
        let old = (
            self.displayed_position.get_val(),
            self.displayed_size.get_val(),
        );
        let Some((id, anchor)) = self.panel.get_val().zip(self.anchor.get_val()) else {
            if self.panel.get_val().is_none() {
                self.measured = None;
            }
            return Ok(false);
        };
        let layout = ctx.tree.layout(id)?;
        let size = (layout.size.width, layout.size.height);
        let viewport = self.viewport.get_val();
        if size.0 <= 0.0 || size.1 <= 0.0 {
            return Ok(false);
        }
        let candidate = resolve_dropdown(
            anchor,
            (size.0.into(), size.1.into()),
            (viewport.0.into(), viewport.1.into()),
            self.position.get_val(),
            self.direction.get_val(),
            self.flow.get_val(),
        )
        .map_err(anyhow::Error::from)?
        .placement;
        let local = ctx.tree.layout(self.inner.carrier.id())?.location;
        let parent = self.inner.carrier.get_base().get_parent_pos();
        self.base_origin
            .set_if_changed((parent.0 + local.x, parent.1 + local.y));
        self.placement.set_if_changed(Some(candidate));
        let target_position = Pair(candidate.x as f32, candidate.y as f32);
        let target_size = Pair(size.0, size.1);
        let policy = if self.measured == Some(viewport) {
            self.motion.get_val()
        } else {
            MotionPolicy::Instant
        };
        if self.target_position.get_val().0 != target_position {
            self.target_position
                .set((target_position, timed(policy, POSITION_TIME), OPEN_EASE));
        }
        if self.target_size.get_val().0 != target_size {
            self.target_size
                .set((target_size, timed(policy, OPEN_TIME), OPEN_EASE));
        }
        self.measured = Some(viewport);
        Ok(old
            != (
                self.displayed_position.get_val(),
                self.displayed_size.get_val(),
            ))
    }

    fn project(&self, ctx: &mut SceneCtx) -> gfx_ui::errors::Result<()> {
        let bounds = if self.panel.get_val().is_some()
            && self.placement.get_val().is_some_and(|p| !p.anchor_hidden)
        {
            let box_ = self.inner.carrier.get_base().world_bounds();
            (box_.width() > 0.0 && box_.height() > 0.0).then_some(AnchorRect {
                x: box_.x0,
                y: box_.y0,
                width: box_.width(),
                height: box_.height(),
            })
        } else {
            None
        };
        self.bounds.set_if_changed(bounds);
        let open = self.panel.get_val().is_some();
        if self.last_open.replace(open) != open {
            self.complete.set(Some(open));
        }
        let completed = if self.complete.get().is_some_and(|open| {
            if open {
                self.fade.get_val() == 1.0 && bounds.is_some()
            } else {
                self.fade.get_val() == 0.0
            }
        }) {
            self.complete.take()
        } else {
            None
        };
        if let Some(project) = &self.project {
            project(ctx, completed)?;
        }
        Ok(())
    }

    fn hit(
        &self,
        out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
        point: (f32, f32),
        clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
    ) -> gfx_ui::errors::Result<bool> {
        self.inner.hit_test(out, point, clip)
    }
}
native_alias!([] NavigationMenuPositioner => PositionerView,
    build:Self::construct,before:Self::before,hit:Self::hit,after:Self::measure,projected:Self::project);
