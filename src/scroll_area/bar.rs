use super::{ScrollAreaContext, ScrollOrientation, geometry::BarGeometry};
use crate::{
    bindings::Bindings, direction::Direction, native_alias::native_alias, owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, Point, Rect as Bounds},
    macros::{WidgetTrace, component},
    prelude::*,
    scene::scene_ctx::SceneCtx,
    utils::scene::update_scene_rect,
    var::StateCell,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
#[derive(Clone, Copy, Default)]
pub struct ScrollBarProps<'a> {
    pub orientation: ScrollOrientation,
    pub orientation_source: Option<&'a StateCell<ScrollOrientation>>,
    pub keep_mounted: bool,
    pub keep_mounted_source: Option<&'a StateCell<bool>>,
}
#[component(hierarchy:root {thumb})]
struct Surface {
    #[child]
    root: Rect,
    #[child]
    thumb: Rect,
}
struct Data {
    context: RefCell<Option<ScrollAreaContext>>,
    orientation: StateCell<ScrollOrientation>,
    keep: StateCell<bool>,
    enabled: StateCell<bool>,
    geometry: Cell<BarGeometry>,
    inverse: Cell<Affine>,
    pressed: Cell<Option<(f32, f32)>>,
    scale: Cell<f32>,
}
impl Data {
    fn point(&self, x: f32, y: f32) -> f32 {
        let p = self.inverse.get() * Point::new(x.into(), y.into());
        if self.orientation.get_val() == ScrollOrientation::Vertical {
            p.y as f32
        } else {
            p.x as f32
        }
    }
    fn offset(&self) -> anyhow::Result<Option<f32>> {
        self.context
            .borrow()
            .as_ref()
            .map(|c| {
                c.snapshot().map(|s| {
                    if self.orientation.get_val() == ScrollOrientation::Vertical {
                        s.offset.1
                    } else {
                        s.offset.0
                    }
                })
            })
            .transpose()
    }
    fn set_offset(&self, value: f32) -> anyhow::Result<()> {
        if let Some(c) = self.context.borrow().as_ref() {
            let scale = f64::from(self.scale.get());
            let value = ((f64::from(value) * scale).round() / scale) as f32;
            let s = c.snapshot()?;
            if self.orientation.get_val() == ScrollOrientation::Vertical {
                c.scroll_to(s.offset.0, value)?;
            } else {
                c.scroll_to(value, s.offset.1)?;
            }
        }
        Ok(())
    }
    fn press(&self, point: f32) -> anyhow::Result<()> {
        let g = self.geometry.get();
        let axis = self.orientation.get_val();
        let (start, length) = if axis == ScrollOrientation::Vertical {
            (g.thumb.1, g.thumb.3)
        } else {
            (g.thumb.0, g.thumb.2)
        };
        if point < start || point > start + length {
            let rtl = self
                .context
                .borrow()
                .as_ref()
                .is_some_and(|c| c.0.snapshot.get_val().direction == Direction::Rtl);
            self.set_offset(g.offset_at(point, axis, rtl))?;
        }
        self.pressed
            .set(self.offset()?.map(|offset| (point, offset)));
        Ok(())
    }
    fn drag(&self, point: f32) -> anyhow::Result<()> {
        if let Some((start, offset)) = self.pressed.get() {
            let g = self.geometry.get();
            let travel = g.input_travel(self.orientation.get_val());
            if travel <= 0. {
                return Ok(());
            }
            let rtl = self.orientation.get_val() == ScrollOrientation::Horizontal
                && self
                    .context
                    .borrow()
                    .as_ref()
                    .is_some_and(|c| c.0.snapshot.get_val().direction == Direction::Rtl);
            let delta = (f64::from(point) - f64::from(start)) / f64::from(travel)
                * f64::from(g.maximum)
                * if rtl { -1. } else { 1. };
            self.set_offset((f64::from(offset) + delta).clamp(0., f64::from(g.maximum)) as f32)?;
        }
        Ok(())
    }
}
/// Source ScrollBar: a 10px overlay rail and a proportional, at-least-16px thumb.
#[derive(WidgetTrace)]
pub struct ScrollBar {
    #[widget_trace]
    inner: Box<Surface>,
    owner: Owner,
    bindings: Bindings,
    data: Rc<Data>,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ScrollBar>> {
    ctx.construct(|ctx| {
        let mut inner = Surface::build(ctx)?;
        inner
            .root
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .color(Color::TRANSPARENT);
        inner
            .thumb
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .pill_border_radius();
        let owner = Owner::new(ctx, inner.root.as_ref(), "ScrollBar")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let data = Rc::new(Data {
            context: RefCell::default(),
            orientation: StateCell::default(),
            keep: StateCell::new(false),
            enabled: StateCell::new(false),
            geometry: Cell::default(),
            inverse: Cell::new(Affine::IDENTITY),
            pressed: Cell::new(None),
            scale: Cell::new(ctx.scale_factor()),
        });
        let d = data.clone();
        inner
            .root
            .on_mouse_down(ctx, gfx_ui::input::MouseButton::Left, move |e| {
                d.press(d.point(e.event.x, e.event.y))?;
                Ok(())
            });
        let d = data.clone();
        inner.root.on_drag_started(ctx, move |e| {
            if d.pressed.get().is_none() {
                d.press(d.point(e.event.start_x, e.event.start_y))?;
            }
            Ok(())
        });
        let d = data.clone();
        inner.root.on_drag(ctx, move |e| {
            d.drag(d.point(e.event.x, e.event.y))?;
            e.request_redraw();
            Ok(())
        });
        let d = data.clone();
        inner.root.on_drag_ended(ctx, move |_| {
            d.pressed.set(None);
            Ok(())
        });
        let d = data.clone();
        inner
            .root
            .on_mouse_up(ctx, gfx_ui::input::MouseButton::Left, move |_| {
                d.pressed.set(None);
                Ok(())
            });
        let lifetime = Bindings::default();
        lifetime.attach(ctx, inner.id())?;
        let redraw = inner.root.get_base().get_redraw_signal();
        let d = data.clone();
        lifetime.watch(&data.orientation, move |_| {
            d.pressed.set(None);
            redraw.set(true);
        });
        let redraw = inner.root.get_base().get_redraw_signal();
        lifetime.watch(&data.enabled, move |_| redraw.set(true));
        let redraw = inner.root.get_base().get_redraw_signal();
        lifetime.watch(&data.keep, move |_| redraw.set(true));
        Ok(Box::new(ScrollBar {
            inner,
            owner,
            bindings,
            data,
        }))
    })
}
fn before(value: &mut ScrollBar, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
    value.owner.validate(ctx)?;
    value.data.scale.set(ctx.scale_factor());
    if let Some(c) = value.data.context.borrow().as_ref() {
        c.validate(ctx)?;
    }
    value.inner.before_compute_layout(ctx, v)
}
fn scene(
    value: &mut ScrollBar,
    ctx: &mut SceneCtx,
) -> gfx_ui::errors::Result<gfx_ui::build::SceneInfo> {
    let context = value.data.context.borrow().clone();
    let axis = value.data.orientation.get_val();
    let (active, geometry) = if let Some(c) = context.as_ref() {
        let s = c.snapshot()?;
        let (x, y) = s.has_overflow();
        let overflow = if axis == ScrollOrientation::Vertical {
            y
        } else {
            x
        };
        (
            value.data.enabled.get_val() && (overflow || value.data.keep.get_val()),
            BarGeometry::calculate(s, c.0.frame.get(), axis, c.0.horizontal.get_val()),
        )
    } else {
        (false, BarGeometry::default())
    };
    value.data.geometry.set(geometry);
    let r = geometry.rail;
    update_scene_rect(
        ctx,
        value.inner.root.as_mut(),
        Bounds::new(
            r.0.into(),
            r.1.into(),
            (r.0 + r.2).into(),
            (r.1 + r.3).into(),
        ),
    )?;
    let origin = value.inner.root.get_base().get_child_origin();
    let t = geometry.thumb;
    update_scene_rect(
        &mut ctx.child_ctx(origin),
        value.inner.thumb.as_mut(),
        Bounds::new(
            t.0.into(),
            t.1.into(),
            (t.0 + t.2).into(),
            (t.1 + t.3).into(),
        ),
    )?;
    if active {
        value.data.inverse.set(
            value
                .inner
                .root
                .get_base()
                .validated_world_transform(value.inner.id())?
                .inverse(),
        );
    }
    Ok(gfx_ui::build::SceneInfo {
        x: ctx.parent_pos.0,
        y: ctx.parent_pos.1,
    })
}
fn hit(
    value: &ScrollBar,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, p, clip)
}
native_alias!([] ScrollBar => Surface,build:build,before:before,hit:hit,scene:scene);
impl ScrollBar {
    pub fn thumb(&self) -> &Rect {
        self.inner.thumb.as_ref()
    }
    pub fn thumb_mut(&mut self) -> &mut Rect {
        self.inner.thumb.as_mut()
    }
    pub(super) fn enabled(&self, value: bool) {
        self.data.enabled.set_if_changed(value);
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        area: &ScrollAreaContext,
        props: ScrollBarProps<'_>,
    ) -> gfx_ui::errors::Result<()> {
        self.owner.validate(ctx)?;
        area.validate(ctx)?;
        ctx.validate_owner(self.id())?;
        self.bindings.clear();
        self.data.pressed.set(None);
        *self.data.context.borrow_mut() = Some(area.clone());
        self.data.enabled.set(true);
        let orientation = self.data.orientation.clone();
        if let Some(s) = props.orientation_source {
            self.bindings
                .watch(s, move |v| orientation.set_if_changed(v));
        } else {
            orientation.set_if_changed(props.orientation);
        }
        let keep = self.data.keep.clone();
        if let Some(s) = props.keep_mounted_source {
            self.bindings.watch(s, move |v| keep.set_if_changed(v));
        } else {
            keep.set_if_changed(props.keep_mounted);
        }
        let (snapshot, orientation, keep, enabled) = (
            area.0.snapshot.clone(),
            self.data.orientation.clone(),
            self.data.keep.clone(),
            self.data.enabled.clone(),
        );
        self.inner.root.visible(&self.bindings.cell(
            [
                snapshot.dependency(),
                orientation.dependency(),
                keep.dependency(),
                enabled.dependency(),
            ],
            move || {
                let s = snapshot.get_val();
                let (x, y) = s.has_overflow();
                enabled.get_val()
                    && (keep.get_val()
                        || if orientation.get_val() == ScrollOrientation::Vertical {
                            y
                        } else {
                            x
                        })
            },
        ));
        let tokens = theme.tokens.clone();
        self.inner
            .thumb
            .color(self.bindings.value([tokens.dependency()], move || {
                Brush::Solid(tokens.get_val().border)
            }));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_retired_scroll_context_is_not_treated_as_an_unconfigured_bar() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut root = Rect::build(ctx).unwrap();
            let c = ScrollAreaContext::new(ctx, root.as_ref()).unwrap();
            let mut bar = ScrollBar::build(ctx).unwrap();
            bar.configure(ctx, &Theme::default(), &c, ScrollBarProps::default())
                .unwrap();
            root.drop_widget(ctx).unwrap();
            assert!(bar.data.press(0.).is_err());
        });
    }
}
