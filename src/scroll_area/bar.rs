use super::{
    ScrollAreaContext, ScrollOrientation,
    attributes::{Kind, Part},
    geometry::round_scroll_offset,
    rails::{Track, WheelRoute},
};
use crate::{
    bindings::Bindings,
    direction::{Direction, DirectionReading, use_direction},
    native_alias::native_alias,
    owner::Owner,
    theme::Theme,
};
use gfx_ui::{
    Color,
    build::{BuildContext, Recording, RenderCtx, Widget},
    elements::{Rect, RectPixelSnapGrid},
    ids::ElementId,
    layout::StyleExt,
    lib::peniko::kurbo::{Affine, Point},
    macros::{WidgetTrace, component},
    prelude::*,
    var::StateCell,
};
mod layout;
mod skin;
mod thin;
use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};
pub(crate) use thin::CssScrollbar;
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

#[derive(Clone, Copy)]
struct RailPoint {
    along: f64,
    across: f64,
}

#[derive(Clone, Copy)]
enum ThumbDrag {
    Standard { point: f32, offset: f32 },
    Thin(thin::Drag),
}

struct Data {
    context: RefCell<Option<ScrollAreaContext>>,
    reference: RefCell<Option<super::rails::Reference>>,
    orientation: StateCell<ScrollOrientation>,
    direction: StateCell<Direction>,
    inline_direction: StateCell<gfx_ui::lib::taffy::Direction>,
    keep: StateCell<bool>,
    enabled: StateCell<bool>,
    mounted: StateCell<bool>,
    inverse: Cell<Affine>,
    pressed: Cell<Option<ThumbDrag>>,
    thin: Cell<bool>,
    thin_hold: OnceCell<thin::Hold>,
    motion: StateCell<Affine>,
}
impl Data {
    fn point(&self, x: f32, y: f32) -> RailPoint {
        let p = self.inverse.get() * Point::new(x.into(), y.into());
        if self.orientation.get_val() == ScrollOrientation::Vertical {
            RailPoint {
                along: p.y,
                across: p.x,
            }
        } else {
            RailPoint {
                along: p.x,
                across: p.y,
            }
        }
    }
    fn axis_position(&self, (x, y): (f32, f32)) -> f32 {
        match self.orientation.get_val() {
            ScrollOrientation::Horizontal => x,
            ScrollOrientation::Vertical => y,
        }
    }
    fn track(&self) -> Option<Track> {
        self.context
            .borrow()
            .as_ref()?
            .0
            .rails
            .track(self.orientation.get_val())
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
                        s.scroll_left()
                    }
                })
            })
            .transpose()
    }
    fn set_offset(&self, value: f64) -> anyhow::Result<()> {
        self.set_raw_offset(round_scroll_offset(value) as f32)
    }
    fn set_raw_offset(&self, value: f32) -> anyhow::Result<()> {
        if let Some(c) = self.context.borrow().as_ref() {
            let s = c.snapshot()?;
            if self.orientation.get_val() == ScrollOrientation::Vertical {
                c.scroll_to(s.offset.0, value)?;
            } else {
                c.scroll_to(s.inline_offset(value), s.offset.1)?;
            }
        }
        Ok(())
    }
    fn press(
        &self,
        position: (f32, f32),
        jump: bool,
        hits_thumb: impl FnOnce(ElementId) -> bool,
    ) -> anyhow::Result<()> {
        if self.thin.get()
            && let Some(hold) = self.thin_hold.get()
        {
            let point = self.point(position.0, position.1).along as f32;
            self.pressed
                .set(hold.press(self, point, jump)?.map(ThumbDrag::Thin));
            return Ok(());
        }
        let Some(mut offset) = self.offset()? else {
            return Ok(());
        };
        let Some(track) = self.track() else {
            return Ok(());
        };
        let point = self.axis_position(position);
        let axis = self.orientation.get_val();
        // The current axis ref owns the thumb, but only a hit inside that thumb starts
        // without jumping. Its painted bounds may cover a hit on a different element.
        if !hits_thumb(track.thumb) {
            let rtl =
                axis == ScrollOrientation::Horizontal && self.direction.get_val() == Direction::Rtl;
            let mut value = track.input.offset_at(point - track.origin, rtl);
            // The pinned track handler chooses the RTL sign from the current raw scrollLeft.
            if rtl && offset <= 0. {
                value = -value;
            }
            self.set_offset(f64::from(value))?;
            if let Some(c) = self.context.borrow().as_ref() {
                c.0.activity.direct_scroll(c.snapshot()?.offset)?;
            }
            offset = self.offset()?.unwrap_or(offset);
        }
        self.pressed
            .set(Some(ThumbDrag::Standard { point, offset }));
        Ok(())
    }
    fn wheel(&self, x: f32, y: f32) -> anyhow::Result<bool> {
        let Some(c) = self.context.borrow().clone() else {
            return Ok(false);
        };
        let mut s = c.snapshot()?;
        let mut handled = false;
        if self.thin.get() {
            let route = WheelRoute {
                axis: self.orientation.get_val(),
                direction: s.direction,
            };
            handled = route.apply(&mut s, x, y, std::convert::identity);
        } else if let Some(reference) = self.reference.borrow().as_ref() {
            reference.visit_wheel_routes(|route| {
                handled |= route.apply(&mut s, x, y, round_scroll_offset);
            });
        }
        if handled {
            c.scroll_to(s.offset.0, s.offset.1)?;
            c.0.activity.direct_scroll(c.snapshot()?.offset)?;
        }
        Ok(handled)
    }

    fn end_drag(&self, cancelled: bool) -> anyhow::Result<()> {
        self.pressed.set(None);
        if let Some(hold) = self.thin_hold.get() {
            if cancelled {
                hold.cancel();
            } else {
                hold.release();
            }
        }
        if let Some(c) = self.context.borrow().as_ref() {
            c.0.activity.end_drag(self.orientation.get_val())?;
        }
        Ok(())
    }
    fn drag(&self, position: (f32, f32)) -> anyhow::Result<()> {
        let Some(pressed) = self.pressed.get() else {
            return Ok(());
        };
        if let Some(c) = self.context.borrow().as_ref() {
            c.0.activity.drag(self.orientation.get_val())?;
        }
        match pressed {
            ThumbDrag::Standard {
                point: start,
                offset,
            } => {
                let Some(track) = self.track() else {
                    return Ok(());
                };
                let g = track.input;
                let travel = g.input_travel();
                if travel <= 0. {
                    return Ok(());
                }
                // The source adds physical displacement to raw scrollLeft independently
                // of either useDirection context.
                let delta = (f64::from(self.axis_position(position)) - f64::from(start))
                    / f64::from(travel)
                    * f64::from(g.maximum);
                self.set_offset(f64::from(offset) + delta)
            }
            ThumbDrag::Thin(mut drag) => {
                if let Some(hold) = self.thin_hold.get() {
                    let point = self.point(position.0, position.1);
                    let rail = hold.rail();
                    let target = drag.update(rail, point, cfg!(windows), || self.offset())?;
                    self.pressed.set(Some(ThumbDrag::Thin(drag)));
                    if let Some(target) = target {
                        self.set_raw_offset(target)?;
                    }
                }
                Ok(())
            }
        }
    }
    fn stop_thin_interaction(&self) {
        if matches!(self.pressed.get(), Some(ThumbDrag::Thin(_))) {
            self.pressed.set(None);
        }
        if let Some(hold) = self.thin_hold.get() {
            hold.cancel();
        }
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
    direction: DirectionReading,
    attributes: [Part; 2],
    _presence: crate::data::Presence,
    css_skin: Option<(CssScrollbar, StateCell<crate::theme::Tokens>)>,
    thumb_has_transform: bool,
}
fn build(ctx: &mut BuildContext) -> gfx_ui::errors::Result<Box<ScrollBar>> {
    ctx.construct(|ctx| {
        let mut inner = Surface::build(ctx)?;
        inner.root.position(absolute()).color(Color::TRANSPARENT);
        inner.thumb.position(relative()).pill_border_radius();
        let attributes = [
            Part::new(ctx, inner.root.as_ref(), Kind::Bar)?,
            Part::new(ctx, inner.thumb.as_ref(), Kind::Thumb)?,
        ];
        let owner = Owner::new(ctx, inner.root.as_ref(), "ScrollBar")?;
        let bindings = Bindings::default();
        bindings.attach(ctx, inner.id())?;
        let direction = use_direction(ctx, inner.root.as_ref())?;
        let data = Rc::new(Data {
            context: RefCell::default(),
            reference: RefCell::default(),
            orientation: StateCell::default(),
            direction: direction.source(),
            inline_direction: StateCell::default(),
            keep: StateCell::new(false),
            enabled: StateCell::new(false),
            mounted: StateCell::new(false),
            inverse: Cell::new(Affine::IDENTITY),
            pressed: Cell::new(None),
            thin: Cell::new(false),
            thin_hold: OnceCell::new(),
            motion: StateCell::new(Affine::IDENTITY),
        });
        let presence = crate::data::Presence::new(ctx, inner.root.as_ref(), &data.mounted)?;
        super::nesting::ScrollViewports::block_touch_pan(ctx, inner.root.as_ref())?;
        let d = data.clone();
        ctx.on_unmount(inner.id(), move |_| {
            d.stop_thin_interaction();
            d.reference.borrow_mut().take();
            Ok(())
        })?;
        inner.thumb.translate(&data.motion);
        let d = data.clone();
        inner
            .root
            .on_mouse_down(ctx, gfx_ui::input::MouseButton::Left, move |e| {
                let pointer = e.pointer();
                d.press(
                    (e.event.x, e.event.y),
                    e.event.modifiers.shift_key(),
                    |thumb| pointer.is_within(thumb),
                )?;
                if let Some(hold) = d.thin_hold.get() {
                    hold.move_pointer(&d, Some((e.event.x, e.event.y)))?;
                }
                Ok(())
            });
        let d = data.clone();
        inner.root.on_wheel(ctx, move |e| {
            if e.event.modifiers.control_key() {
                return Ok(());
            }
            let (x, y) = e.remaining_delta();
            // Any listener that accepts the wheel prevents the default for the whole event.
            if d.wheel(x, y)? {
                e.consume_delta(x, y);
            }
            Ok(())
        });
        let d = data.clone();
        inner.root.on_drag_started(ctx, move |e| {
            // Use the original press; the first moved position may hit another element.
            d.drag((e.event.x, e.event.y))
        });
        let d = data.clone();
        inner.root.on_drag(ctx, move |e| {
            d.drag((e.event.x, e.event.y))?;
            e.request_redraw();
            Ok(())
        });
        let d = data.clone();
        inner
            .root
            .on_drag_ended(ctx, move |e| d.end_drag(e.event.cancelled));
        let d = data.clone();
        inner
            .root
            .on_mouse_up(ctx, gfx_ui::input::MouseButton::Left, move |e| {
                d.end_drag(e.event.cancelled)
            });
        let lifetime = Bindings::default();
        lifetime.attach(ctx, inner.id())?;
        let redraw = inner.root.get_base().get_redraw_signal();
        let d = data.clone();
        lifetime.watch(&data.orientation, move |_| {
            d.pressed.set(None);
            d.stop_thin_interaction();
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
            direction,
            attributes,
            _presence: presence,
            css_skin: None,
            thumb_has_transform: false,
        }))
    })
}
fn before(value: &mut ScrollBar, ctx: &mut BuildContext, v: bool) -> gfx_ui::errors::Result<bool> {
    value.owner.validate(ctx)?;
    if let Some(c) = value.data.context.borrow().as_ref() {
        c.validate(ctx)?;
    }
    value.direction.prepare(ctx)?;
    value.refresh_attributes()?;
    // A source part returning null cannot be painted by overriding a retained node's visibility.
    let mounted = value.data.mounted.get_val();
    if let Some(reference) = value.data.reference.borrow().as_ref() {
        reference.prepare(
            value.data.orientation.get_val(),
            mounted,
            value.data.thin.get(),
        )?;
    }
    let visible = v && mounted;
    if !mounted {
        value.thumb_has_transform = false;
        value.data.motion.set_if_changed(Affine::IDENTITY);
    }
    if !visible {
        value.data.stop_thin_interaction();
    }
    value.inner.before_compute_layout(ctx, visible)
}

fn hit(
    value: &ScrollBar,
    out: &mut gfx_ui::hit_test::result::BoxHitTestResult,
    p: (f32, f32),
    clip: Option<&gfx_ui::interaction::spatial_index::ClipRegion>,
) -> gfx_ui::errors::Result<bool> {
    value.inner.hit_test(out, p, clip)
}
fn render(value: &mut ScrollBar, ctx: &mut RenderCtx<'_>) -> Recording {
    let thin = value.data.thin.get();
    if !thin && !value.thumb_has_transform {
        // Base UI writes translate3d to the current thumb ref after the DOM is committed.
        // An earlier duplicate may have been measured before that ref was replaced, but
        // sampling it as a separate layer would resample a thumb painted with its track.
        let context = value.data.context.borrow();
        let reference = value.data.reference.borrow();
        value.thumb_has_transform =
            context
                .as_ref()
                .zip(reference.as_ref())
                .is_some_and(|(context, reference)| {
                    reference.is_current(&context.0.rails, value.data.orientation.get_val())
                });
    }
    // The browser permits viewport compositing once the backing scale reaches
    // 1.5x. Tracks sharing the viewport can then share a sampled paint layer.
    // A thumb with its own translation continues to rasterize independently.
    let scale = ctx.target_canvas.scale_factor();
    let group = if !thin && scale >= 1.5 && scale != scale.floor() {
        value
            .data
            .context
            .borrow()
            .as_ref()
            .map(|context| context.0.owner.id())
    } else {
        None
    };
    value.inner.root.share_fractional_layout_layer(group);
    value
        .inner
        .thumb
        .share_fractional_layout_layer(group.filter(|_| !value.thumb_has_transform))
        .sample_fractional_layout_layer(!thin && value.thumb_has_transform);
    thin::render(value, ctx)
}

native_alias!([] ScrollBar => Surface,build:build,before:before,hit:hit,after:layout::measure,render:render);
impl ScrollBar {
    fn refresh_attributes(&self) -> anyhow::Result<()> {
        if let Some(c) = self.data.context.borrow().as_ref() {
            for part in &self.attributes {
                part.refresh(c, self.data.orientation.get_val())?;
            }
        }
        Ok(())
    }
    // Code Block uses the browser's native thin scrollbar recipe, with the same
    // clamping and pointer transactions as the ordinary Scroll Area rails.
    pub(crate) fn use_thin_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        orientation: ScrollOrientation,
    ) -> anyhow::Result<()> {
        self.use_css_skin(ctx, theme, orientation, CssScrollbar::Thin)
    }

    pub(crate) fn use_css_skin(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        orientation: ScrollOrientation,
        skin: CssScrollbar,
    ) -> anyhow::Result<()> {
        use gfx_ui::props::{BorderRadius, BorderWidths};
        if self.data.thin_hold.get().is_none() {
            let hold = thin::Hold::new(ctx, self.inner.root.id(), &self.data)?;
            let _ = self.data.thin_hold.set(hold);
        }
        self.css_skin = Some((skin, theme.tokens.clone()));
        self.data.thin.set(true);
        let thickness = skin.thickness();
        let track_inset = skin.track_inset();
        let root = self.inner.root.as_mut();
        root.pad(px(skin.inset()))
            .border_widths(BorderWidths::all(0.));
        if matches!(skin, CssScrollbar::Classic) {
            // Normal color-scheme keeps the Windows scrollbar light in both recipes.
            root.color(Color::rgb(252, 252, 252));
            // CSS scrollbars are browser chrome. Pressing one must keep menu keyboard focus.
            root.preserve_focus_on_pointer();
            self.inner.thumb.preserve_focus_on_pointer();
        }
        if orientation == ScrollOrientation::Vertical {
            root.width(px(thickness))
                .height(gfx_ui::lib::taffy::Dimension::auto())
                .pad_top(px(track_inset))
                .pad_bottom(px(track_inset));
        } else {
            root.height(px(thickness))
                .pad_left(px(track_inset))
                .pad_right(px(track_inset));
        }
        let tokens = theme.tokens.clone();
        self.inner
            .thumb
            .pixel_snap_grid(RectPixelSnapGrid::Device)
            .border_radius(BorderRadius::all(thickness / 2.))
            .color(self.bindings.value([tokens.dependency()], move || {
                gfx_ui::Brush::Solid(skin.thumb_color(tokens.get_val().mode))
            }));
        Ok(())
    }

    pub fn thumb(&self) -> &Rect {
        self.inner.thumb.as_ref()
    }
    pub fn thumb_mut(&mut self) -> &mut Rect {
        self.inner.thumb.as_mut()
    }
    pub(crate) fn enabled(&self, value: bool) {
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
        self.css_skin = None;
        self.data.thin.set(false);
        self.data.stop_thin_interaction();
        self.data.pressed.set(None);
        *self.data.context.borrow_mut() = Some(area.clone());
        if !self
            .data
            .reference
            .borrow()
            .as_ref()
            .is_some_and(|r| r.belongs_to(&area.0.rails))
        {
            self.data
                .reference
                .replace(Some(area.0.rails.register(super::rails::Parts {
                    root: self.inner.root.id(),
                    thumb: self.inner.thumb.id(),
                    motion: self.data.motion.clone(),
                })?));
            self.thumb_has_transform = false;
        }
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
            area.0.measured.clone(),
            self.data.orientation.clone(),
            self.data.keep.clone(),
            self.data.enabled.clone(),
        );
        let mounted = self.bindings.cell(
            [
                snapshot.dependency(),
                orientation.dependency(),
                keep.dependency(),
                enabled.dependency(),
            ],
            move || {
                let s = snapshot.get_val();
                let (x, y) = s.source_metrics().has_overflow();
                enabled.get_val()
                    && (keep.get_val()
                        || if orientation.get_val() == ScrollOrientation::Vertical {
                            y
                        } else {
                            x
                        })
            },
        );
        let output = self.data.mounted.clone();
        self.bindings.watch(mounted.as_state(), move |value| {
            output.set_if_changed(value)
        });
        self.inner.root.visible(&self.data.mounted);
        skin::configure(self.inner.as_mut(), &self.bindings, &self.data, area, theme);
        self.refresh_attributes()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
