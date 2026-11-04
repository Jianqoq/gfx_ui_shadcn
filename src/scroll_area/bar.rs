use super::{ScrollAreaContext, ScrollOrientation, geometry::BarGeometry};
use crate::{
    bindings::Bindings, direction::Direction, native_alias::native_alias, owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Widget},
    elements::Rect,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, Point},
    macros::{WidgetTrace, component},
    prelude::*,
    var::StateCell,
};
mod layout;
mod skin;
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
    #[view_transform]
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
    length: StateCell<f32>,
    motion: StateCell<Affine>,
    thumb_bounds: Cell<(f32, f32)>,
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
        let (start, length) = self.thumb_bounds.get();
        if point < start || point > start + length {
            let rtl = self
                .context
                .borrow()
                .as_ref()
                .is_some_and(|c| c.0.snapshot.get_val().direction == Direction::Rtl);
            self.set_offset(g.offset_at(point, axis == ScrollOrientation::Horizontal && rtl))?;
        }
        self.pressed
            .set(self.offset()?.map(|offset| (point, offset)));
        Ok(())
    }
    fn drag(&self, point: f32) -> anyhow::Result<()> {
        if let Some((start, offset)) = self.pressed.get() {
            let g = self.geometry.get();
            let travel = g.input_travel();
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
        inner.root.position(absolute()).color(Color::TRANSPARENT);
        inner.thumb.position(relative()).pill_border_radius();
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
            length: StateCell::new(0.),
            motion: StateCell::new(Affine::IDENTITY),
            thumb_bounds: Cell::new((0., 0.)),
        });
        inner.thumb.translate(&data.motion);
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

fn hit(
    value: &ScrollBar,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, p, clip)
}
native_alias!([] ScrollBar => Surface,build:build,before:before,hit:hit,after:layout::measure);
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
        skin::configure(self.inner.as_mut(), &self.bindings, &self.data, area, theme);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_mapping_uses_the_measured_thumb_when_a_caller_overrides_its_length() {
        gfx_ui::testing::with_build_context(|ctx| {
            let mut area = crate::scroll_area::ScrollArea::<Rect>::build(ctx).unwrap();
            area.width(px(200.)).height(px(100.));
            area.content_mut().width(px(400.)).height(px(500.));
            area.configure(ctx, &Theme::default(), Default::default())
                .unwrap();
            area.inner.vertical.thumb_mut().height(px(60.));
            crate::test_frames::idle(area.as_mut(), ctx, (200., 100.)).unwrap();
            assert_eq!(area.inner.vertical.thumb().get_base().get_size().1, 60.);
            assert_eq!(area.inner.vertical.data.geometry.get().input_travel(), 38.);
        });
    }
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
