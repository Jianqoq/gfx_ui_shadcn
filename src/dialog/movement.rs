//! Popup placement uses the native pointer capture and the existing dialog paint transform.
use super::{DialogContext, DialogStatus, model::Model};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    input::CursorIcon,
    var::{Dependency, StateCell, batch},
};
use std::{cell::Cell, rc::Rc};

type Point = (f32, f32);

#[derive(Clone)]
pub(super) struct Movement(Rc<Inner>);

struct Inner {
    popup: ElementId,
    handle: Cell<Option<ElementId>>,
    remembered: StateCell<Option<Point>>,
    preview: StateCell<Option<Point>>,
    origin: Cell<Option<Point>>,
}

impl Movement {
    pub fn new(popup: ElementId, remembered: StateCell<Option<Point>>) -> Self {
        Self(Rc::new(Inner {
            popup,
            handle: Cell::new(None),
            remembered,
            preview: StateCell::new(None),
            origin: Cell::new(None),
        }))
    }

    pub fn dependencies(&self) -> [Dependency; 2] {
        [self.0.remembered.dependency(), self.0.preview.dependency()]
    }

    pub fn offset(&self, viewport: Point, size: Point) -> (f64, f64) {
        let (x, y) = self.displayed(viewport, size);
        let (center_x, center_y) = center(viewport, size);
        (
            f64::from(x) - f64::from(center_x),
            f64::from(y) - f64::from(center_y),
        )
    }

    fn displayed(&self, viewport: Point, size: Point) -> Point {
        let requested = self.0.preview.get_val().or(self.0.remembered.get_val());
        reachable(requested, viewport, size)
    }

    fn start(&self, viewport: Point, size: Point, delta: Point) {
        self.0.origin.set(Some(self.displayed(viewport, size)));
        self.update(delta);
    }

    fn update(&self, delta: Point) {
        if let Some(point) = self
            .0
            .origin
            .get()
            .and_then(|origin| displaced(origin, delta))
        {
            self.0.preview.set_if_changed(Some(point));
        }
    }

    fn finish(&self, viewport: Point, size: Point, delta: Point) {
        let origin = self.0.origin.take();
        let requested = origin.and_then(|origin| displaced(origin, delta));
        let remembered = self.0.remembered.get_val();
        batch(|| {
            if delta != (0.0, 0.0)
                && let Some(requested) = requested
            {
                let final_position = reachable(Some(requested), viewport, size);
                if final_position != reachable(remembered, viewport, size) {
                    self.0.remembered.set_if_changed(Some(final_position));
                }
            }
            self.0.preview.set_if_changed(None);
        });
    }

    fn cancel(&self) {
        self.0.origin.set(None);
        self.0.preview.set_if_changed(None);
    }

    fn can_drag<P: Clone + 'static>(&self, context: &DialogContext<P>) -> bool {
        context.model().is_ok_and(|model| {
            let life = &model.0.lifecycle;
            model.effective_open()
                && life.popup.get() == Some(self.0.popup)
                && matches!(
                    life.phase.get(),
                    DialogStatus::Entering | DialogStatus::Open
                )
        })
    }

    fn register<P: Clone + 'static>(
        &self,
        ctx: &mut BuildContext,
        context: &DialogContext<P>,
        model: &Model<P>,
        handle: &mut impl Widget,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.handle.get().is_none(),
            "Dialog already has a drag handle"
        );
        let id = handle.id();
        ctx.validate_owner(id)?;
        anyhow::ensure!(
            model.0.redraw.borrow().as_ref().is_some_and(|window| {
                Rc::ptr_eq(window, &handle.get_base().get_redraw_signal())
            }) && ctx
                .tree
                .node(id)?
                .ancestors()
                .skip(1)
                .any(|node| node.id() == self.0.popup),
            "Dialog drag handle must belong to the current popup"
        );
        let movement = self.clone();
        ctx.on_unmount(id, move |_| {
            movement.0.handle.set(None);
            movement.cancel();
            Ok(())
        })?;
        handle.cursor_icon(CursorIcon::Grab);
        handle.preserve_focus_on_pointer();
        let movement = self.clone();
        let dialog = context.clone();
        handle.on_drag_started(ctx, move |e| {
            if movement.can_drag(&dialog) {
                movement.start(
                    e.window_size()?,
                    e.size(movement.0.popup)?,
                    (e.event.x - e.event.start_x, e.event.y - e.event.start_y),
                );
                e.set_cursor_icon(CursorIcon::Grabbing);
            }
            Ok(())
        });
        let movement = self.clone();
        let dialog = context.clone();
        handle.on_drag(ctx, move |e| {
            if movement.can_drag(&dialog) {
                movement.update((e.event.total_dx, e.event.total_dy));
            } else {
                movement.cancel();
            }
            Ok(())
        });
        let movement = self.clone();
        let dialog = context.clone();
        handle.on_drag_ended(ctx, move |e| {
            if e.event.cancelled || !movement.can_drag(&dialog) {
                movement.cancel();
                return Ok(());
            }
            let geometry = e
                .window_size()
                .and_then(|viewport| e.size(movement.0.popup).map(|size| (viewport, size)));
            match geometry {
                Ok((viewport, size)) => {
                    movement.finish(viewport, size, (e.event.total_dx, e.event.total_dy))
                }
                Err(error) => {
                    movement.cancel();
                    return Err(error);
                }
            }
            Ok(())
        });
        self.0.handle.set(Some(id));
        Ok(())
    }
}

impl<P: Clone + 'static> DialogContext<P> {
    /// Make one native widget inside the currently mounted movable dialog its title drag handle.
    ///
    /// Call this from the configured body factory, passing a title region separate from buttons
    /// and other interactive controls.
    pub fn register_drag_handle(
        &self,
        ctx: &mut BuildContext,
        handle: &mut impl Widget,
    ) -> gfx_ui::errors::Result<()> {
        let model = self.validate(ctx)?;
        let life = &model.0.lifecycle;
        let movement = life
            .movement
            .borrow()
            .clone()
            .filter(|movement| life.popup.get() == Some(movement.0.popup))
            .ok_or_else(|| anyhow::anyhow!("Dialog has no mounted movable popup"))?;
        movement.register(ctx, self, &model, handle)?;
        Ok(())
    }
}

impl<P: Clone + 'static> Model<P> {
    pub(super) fn cancel_movement(&self) {
        let movement = self.0.lifecycle.movement.borrow().clone();
        if let Some(movement) = movement {
            movement.cancel();
        }
    }

    pub(super) fn clear_movement(&self) {
        let movement = self.0.lifecycle.movement.borrow_mut().take();
        if let Some(movement) = movement {
            movement.cancel();
        }
    }
}

fn center(viewport: Point, size: Point) -> Point {
    ((viewport.0 - size.0) * 0.5, (viewport.1 - size.1) * 0.5)
}

fn reachable(requested: Option<Point>, viewport: Point, size: Point) -> Point {
    let (x, y) = requested
        .filter(finite)
        .unwrap_or_else(|| center(viewport, size));
    // An oversized panel stays at the top or left so its title chrome remains reachable.
    (
        x.clamp(0.0, (viewport.0 - size.0).max(0.0)),
        y.clamp(0.0, (viewport.1 - size.1).max(0.0)),
    )
}

fn displaced(origin: Point, delta: Point) -> Option<Point> {
    let point = (origin.0 + delta.0, origin.1 + delta.1);
    finite(&point).then_some(point)
}

fn finite(&(x, y): &Point) -> bool {
    x.is_finite() && y.is_finite()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dialog::{Dialog, DialogEvents, DialogLayout, DialogProps, DialogState},
        theme::Theme,
    };
    use gfx_ui::{
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        testing::{pointer_handler_counts, settled_semantic_snapshot, with_build_context},
    };

    #[test]
    fn a_drag_paints_live_and_commits_the_final_position_once() {
        let remembered = StateCell::new(None);
        let movement = Movement::new(ElementId::new(1), remembered.clone());
        let writes = Rc::new(Cell::new(0));
        let observed = writes.clone();
        let _watch = remembered.watch(move |_| observed.set(observed.get() + 1));
        let viewport = (900.0, 700.0);
        let size = (440.0, 400.0);

        assert_eq!(movement.displayed(viewport, size), (230.0, 150.0));
        movement.start(viewport, size, (5.0, 7.0));
        movement.update((20.0, 30.0));
        assert_eq!(movement.displayed(viewport, size), (250.0, 180.0));
        assert_eq!(remembered.get_val(), None);
        assert_eq!(writes.get(), 0);

        movement.finish(viewport, size, (24.0, 36.0));
        assert_eq!(remembered.get_val(), Some((254.0, 186.0)));
        assert_eq!(movement.displayed(viewport, size), (254.0, 186.0));
        assert_eq!(writes.get(), 1);
        movement.finish(viewport, size, (50.0, 50.0));
        movement.start(viewport, size, (12.0, 12.0));
        movement.finish(viewport, size, (0.0, 0.0));
        assert_eq!(writes.get(), 1);
    }

    #[test]
    fn resize_and_cancel_preserve_the_preferred_position_and_restore_it_when_room_returns() {
        let remembered = StateCell::new(Some((380.0, 260.0)));
        let movement = Movement::new(ElementId::new(1), remembered.clone());
        let viewport = (900.0, 700.0);
        let size = (440.0, 420.0);
        let smaller = (500.0, 320.0);

        assert_eq!(movement.displayed(smaller, size), (60.0, 0.0));
        movement.start(smaller, size, (-20.0, 30.0));
        assert_eq!(movement.displayed(smaller, size), (40.0, 0.0));
        movement.cancel();
        movement.finish(smaller, size, (-20.0, 30.0));
        assert_eq!(movement.displayed(smaller, size), (60.0, 0.0));
        assert_eq!(remembered.get_val(), Some((380.0, 260.0)));

        // A blocked drag against the current edge must not replace the larger-window preference.
        movement.start(smaller, size, (20.0, 40.0));
        movement.finish(smaller, size, (20.0, 40.0));
        assert_eq!(remembered.get_val(), Some((380.0, 260.0)));
        let reopened = Movement::new(ElementId::new(2), remembered.clone());
        assert_eq!(reopened.displayed(viewport, size), (380.0, 260.0));
        remembered.set(Some((f32::NAN, f32::INFINITY)));
        assert_eq!(reopened.displayed(viewport, size), (230.0, 140.0));
        remembered.set(None);
        assert_eq!(reopened.displayed(smaller, size), (30.0, 0.0));
    }

    #[component(hierarchy: root { title })]
    struct Body {
        #[child]
        root: Rect,
        #[child]
        title: Rect,
    }

    #[test]
    fn the_factory_registers_the_native_capture_and_logical_close_cancels_the_drag() {
        with_build_context(|ctx| {
            let theme = Theme::default();
            let state = DialogState::new(true);
            let remembered = StateCell::new(None);
            let mut dialog: Box<Dialog> = Dialog::build(ctx).unwrap();
            let title_id = Rc::new(Cell::new(None));
            let title = title_id.clone();
            dialog
                .configure_movable::<Body, _>(
                    ctx,
                    &theme,
                    &state,
                    (
                        DialogProps::default(),
                        DialogLayout::default(),
                        remembered.clone(),
                    ),
                    DialogEvents::default(),
                    move |body, ctx, dialog| {
                        body.root.height(px(180.0));
                        body.title.height(px(40.0));
                        dialog.register_drag_handle(ctx, body.title.as_mut())?;
                        title.set(Some(body.title.id()));
                        Ok(())
                    },
                )
                .unwrap();
            let viewport = (960.0, 720.0);
            settled_semantic_snapshot(dialog.as_mut(), ctx, viewport).unwrap();
            settled_semantic_snapshot(dialog.as_mut(), ctx, viewport).unwrap();
            let title = title_id.get().unwrap();
            let handlers = pointer_handler_counts(ctx, title);
            assert_eq!((handlers.drag_started, handlers.drag_ended), (1, 1));
            let model = dialog.context().model().unwrap();
            let movement = model.0.lifecycle.movement.borrow().clone().unwrap();
            let size = ctx
                .tree
                .size(model.0.lifecycle.popup.get().unwrap())
                .unwrap();
            movement.start(viewport, size, (40.0, 30.0));
            assert_ne!(movement.offset(viewport, size), (0.0, 0.0));
            state.open.set(false);
            state.open.set(true);
            movement.finish(viewport, size, (40.0, 30.0));
            assert_eq!(remembered.get_val(), None);
            assert_eq!(movement.offset(viewport, size), (0.0, 0.0));
        });
    }
}
