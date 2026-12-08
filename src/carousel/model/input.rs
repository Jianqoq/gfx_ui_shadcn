//! Drag and focus use the owning window's real pointer transactions and native focus.
use super::*;
use crate::carousel::dynamics::{DragUpdate, release};
use gfx_ui::{
    input::{ElementState, Key, MouseButton, NamedKey},
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerDevice, WindowKeyEvent, WindowPointer,
    },
    scene::scene_ctx::SceneCtx,
    semantics::SemanticRole,
};
use std::time::Instant;

impl Model {
    pub(super) fn install_input(&self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.0.root;
        let api = self.api();
        let moves = ctx.pointer_observer(id, move |pointer| {
            if let Ok(model) = api.model() {
                model.pointer_move(pointer)?;
            }
            Ok(())
        })?;
        self.0.move_observer.replace(Some(moves));
        let api = self.api();
        ctx.pointer_button_observer(id, move |event| {
            if let Ok(model) = api.model() {
                model.pointer_button(event)?;
            }
            Ok(())
        })?
        .set_enabled(true);
        let api = self.api();
        ctx.keyboard_observer(id, move |event| {
            if let Ok(model) = api.model() {
                match event {
                    WindowKeyEvent::Input { input, target, .. }
                        if input.state == ElementState::Pressed =>
                    {
                        model.0.tab_from.set(
                            (input.logical_key == Key::Named(NamedKey::Tab)).then_some(target),
                        );
                    }
                    WindowKeyEvent::Cancelled => model.0.tab_from.set(None),
                    _ => {}
                }
            }
            Ok(())
        })?
        .set_enabled(true);
        Ok(())
    }

    fn pointer_button(&self, event: PointerButtonEvent) -> anyhow::Result<()> {
        let options = self.0.options.get();
        match event.change {
            PointerButtonChange::Pressed {
                button: MouseButton::Left,
                ..
            } if options.active
                && options.watch_drag
                && !self.0.geometry.borrow().snaps.is_empty() =>
            {
                let Some(content) = self.0.content.get() else {
                    return Ok(());
                };
                if !event.pointer.is_within(content.viewport)
                    || event.target_is_within_role(&[
                        SemanticRole::TextField,
                        SemanticRole::ComboBox,
                        SemanticRole::EditableComboBox,
                    ])
                {
                    return Ok(());
                }
                let Some((point, inside)) = self.point(event.pointer.position) else {
                    return Ok(());
                };
                if !inside {
                    return Ok(());
                }
                self.stop();
                let position = self.0.position.get();
                self.0.target.set(position);
                self.0.drag.set(Some(Drag::new(
                    point,
                    position,
                    Instant::now(),
                    event.device() == Some(PointerDevice::Touch),
                )));
                if let Some(observer) = self.0.move_observer.borrow().as_ref() {
                    observer.set_enabled(true);
                }
                self.emit(CarouselEvent::PointerDown)?;
            }
            PointerButtonChange::Released {
                button: MouseButton::Left,
                ..
            } => {
                self.finish_pointer(false)?;
            }
            PointerButtonChange::Cancelled {
                button: None | Some(MouseButton::Left),
            } => {
                self.finish_pointer(true)?;
            }
            _ => {}
        }
        Ok(())
    }

    fn pointer_move(&self, event: WindowPointer<'_>) -> anyhow::Result<()> {
        if !event.buttons.contains(&MouseButton::Left) {
            return Ok(());
        }
        let Some(mut drag) = self.0.drag.get() else {
            return Ok(());
        };
        if event.touch_interrupted() {
            // The browser ends its active gesture when a second contact joins the swipe.
            return self.finish_pointer(false);
        }
        let Some((point, _)) = self.point(event.position) else {
            return Ok(());
        };
        let options = self.0.options.get();
        match drag.update(point, self.sign(), Instant::now()) {
            DragUpdate::StationaryTouch => return Ok(()),
            // Embla ends the contact on the first cross-axis movement.
            DragUpdate::CrossAxisTouch => return self.finish_pointer(false),
            DragUpdate::Moved => {}
        }
        if drag.moved(options.drag_threshold) {
            event.suppress_primary_click();
        }
        self.0.drag.set(Some(drag));
        self.drive(Response {
            target: drag.target,
            duration: 0.75,
            friction: 0.3,
            dragging: true,
        })?;
        Ok(())
    }

    fn finish_pointer(&self, cancelled: bool) -> anyhow::Result<()> {
        let Some(drag) = self.end_pointer() else {
            return Ok(());
        };
        let options = self.0.options.get();
        let force = drag.force(Instant::now(), options, self.sign());
        let (index, response) = if cancelled {
            let selected = self.selected();
            let target = self
                .0
                .geometry
                .borrow()
                .target(selected, self.0.position.get(), 0);
            (
                selected,
                Response {
                    target,
                    duration: options.duration,
                    friction: BASE_FRICTION,
                    dragging: false,
                },
            )
        } else {
            release(
                &self.0.geometry.borrow(),
                options,
                self.selected(),
                drag.target,
                force,
            )
        };
        self.commit_target(index, response)?;
        self.emit(CarouselEvent::PointerUp)
    }

    pub(super) fn end_pointer(&self) -> Option<Drag> {
        if let Some(observer) = self.0.move_observer.borrow().as_ref() {
            observer.set_enabled(false);
        }
        self.0.drag.take()
    }

    fn point(&self, position: (f32, f32)) -> Option<((f64, f64), bool)> {
        let (inverse, size) = self.0.input_geometry.get()?;
        let point = inverse
            * gfx_ui::lib::peniko::kurbo::Point::new(f64::from(position.0), f64::from(position.1));
        let inside = (0.0..=f64::from(size.0)).contains(&point.x)
            && (0.0..=f64::from(size.1)).contains(&point.y);
        let orientation = self.0.orientation.get_val();
        Some((
            (
                orientation.main(point.x, point.y),
                orientation.main(point.y, point.x),
            ),
            inside,
        ))
    }

    pub fn reveal_focused(&self, ctx: &mut SceneCtx) -> anyhow::Result<bool> {
        let Some(previous) = self.0.tab_from.take() else {
            return Ok(false);
        };
        let options = self.0.options.get();
        if !options.active || !options.watch_focus {
            return Ok(false);
        }
        let Some(focused) = ctx
            .focused_element()
            .filter(|focused| Some(*focused) != previous)
        else {
            return Ok(false);
        };
        let build = ctx.build_context();
        let node = build.tree.node(focused)?;
        let group = {
            let geometry = self.0.geometry.borrow();
            let index = geometry
                .measurement
                .slides
                .iter()
                .position(|slide| node.ancestors().any(|node| node.id() == slide.id));
            index.and_then(|index| {
                geometry
                    .groups
                    .iter()
                    .position(|range| range.contains(&index))
            })
        };
        let Some(group) = group else { return Ok(false) };
        self.emit(CarouselEvent::SlideFocusStart)?;
        let moved = self.go(group as isize, true, 0)?;
        self.emit(CarouselEvent::SlideFocus)?;
        Ok(moved)
    }
}
