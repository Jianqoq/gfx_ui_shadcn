//! The opening press outlives the trigger's pointer hit once the popup mounts.
use super::*;
use crate::anchored::{AnchorRect, near_trigger};
use gfx_ui::{
    input::MouseButton,
    interaction::{
        PointerButtonChange, PointerButtonEvent, PointerButtonObserver, PointerDevice,
        WindowPointer,
    },
};
use std::{
    cell::OnceCell,
    time::{Duration, Instant},
};

#[derive(Default)]
pub(in crate::dropdown_menu) struct OpeningPress {
    observer: OnceCell<PointerButtonObserver>,
    pending: Cell<Option<(ElementId, Instant)>>,
}

#[derive(Debug, PartialEq, Eq)]
enum Release {
    Keep,
    Activate(ElementId),
    Cancel,
}

fn can_select(elapsed: Duration) -> bool {
    elapsed >= Duration::from_millis(200)
}

impl OpeningPress {
    pub fn bind(
        &self,
        ctx: &mut BuildContext,
        owner: ElementId,
        callback: impl Fn(PointerButtonEvent<'_>) -> anyhow::Result<()> + 'static,
    ) -> gfx_ui::errors::Result<()> {
        self.clear();
        if self.observer.get().is_none() {
            let observer = ctx.pointer_button_observer(owner, callback)?;
            self.observer.get_or_init(|| observer);
        }
        Ok(())
    }

    pub fn start(&self, id: ElementId, started: Instant) {
        if let Some(observer) = self.observer.get() {
            self.pending.set(Some((id, started)));
            observer.set_enabled(true);
        }
    }

    pub fn take_release(&self, change: PointerButtonChange) -> Option<(ElementId, Instant)> {
        match change {
            PointerButtonChange::Cancelled {
                button: None | Some(MouseButton::Left),
            } => {
                self.clear();
                None
            }
            PointerButtonChange::Released {
                button: MouseButton::Left,
                ..
            } => {
                let pending = self.pending.take();
                self.clear();
                pending
            }
            _ => None,
        }
    }

    pub fn retire_trigger(&self, id: ElementId) {
        if self.pending.get().is_some_and(|(trigger, _)| trigger == id) {
            self.clear();
        }
    }

    pub fn clear(&self) {
        self.pending.set(None);
        if let Some(observer) = self.observer.get() {
            observer.set_enabled(false);
        }
    }
}

impl Model {
    pub fn bind_press(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: ElementId,
    ) -> gfx_ui::errors::Result<()> {
        let menu = self.context();
        self.press.bind(ctx, owner, move |event| {
            if let Some(model) = menu.model()
                && let Some((trigger, started)) = model.press.take_release(event.change)
                && let Some(bounds) = model.dialog.active_trigger_bounds(trigger)
            {
                model.finish_release(event, trigger, Some(bounds), started.elapsed())?;
            }
            Ok(())
        })
    }

    pub fn press_trigger(
        &self,
        id: ElementId,
        source: ActivationSource,
        device: PointerDevice,
    ) -> anyhow::Result<()> {
        self.press.clear();
        let closed = !self.dialog.is_open();
        let started = Instant::now();
        if self.dialog.press_trigger(id, source, device)?
            && closed
            && self.dialog.is_open()
            && self.dialog.state()?.trigger.get_val() == Some(id)
        {
            self.press.start(id, started);
        }
        Ok(())
    }

    pub fn finish_release(
        &self,
        event: PointerButtonEvent<'_>,
        owner: ElementId,
        bounds: Option<AnchorRect>,
        elapsed: Duration,
    ) -> anyhow::Result<()> {
        let p = event.pointer;
        match self.release_target(p, owner, bounds, elapsed) {
            Release::Keep => {}
            Release::Activate(row) => {
                // Base calls the destination's click(). Use the live pointer route
                // so authored handlers, disabled state and close policy all apply.
                event.request_release_click(row);
            }
            Release::Cancel if self.bar.borrow().is_some() => {
                gfx_ui::var::batch(|| {
                    self.dialog
                        .request_change(false, DialogChangeReason::CancelOpen, None, None)
                })?;
            }
            Release::Cancel => {
                self.dialog.request_change(
                    false,
                    DialogChangeReason::CancelOpen,
                    None,
                    Some(ActivationSource::Pointer {
                        x: p.position.0,
                        y: p.position.1,
                        button: MouseButton::Left,
                        modifiers: p.modifiers,
                    }),
                )?;
            }
        }
        Ok(())
    }

    fn release_target(
        &self,
        pointer: WindowPointer<'_>,
        owner: ElementId,
        bounds: Option<AnchorRect>,
        elapsed: Duration,
    ) -> Release {
        if let Some(target) = self.popup_release(pointer, can_select(elapsed)) {
            target
        } else if pointer.is_within(owner) || near_trigger(bounds, pointer.position) {
            Release::Keep
        } else {
            Release::Cancel
        }
    }

    // A submenu is positioned independently. Its rows and its padding are still
    // inside this menu even when the parent's popup is not in their hit path.
    fn popup_release(&self, pointer: WindowPointer<'_>, select: bool) -> Option<Release> {
        if !self.dialog.is_open() || self.disabled.get_val() {
            return None;
        }
        if let Some(outcome) = self
            .active_child()
            .and_then(|child| child.popup_release(pointer, select))
        {
            return Some(outcome);
        }
        if !pointer.is_within(self.popup.get()?) {
            return None;
        }
        if select
            && let Some(row) = self.rows.borrow().entries.values().find(|row| {
                row.child.is_none() && !row.disabled.get_val() && pointer.is_within(row.id)
            })
        {
            return Some(Release::Activate(row.id));
        }
        Some(Release::Keep)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        dropdown_menu::{
            DropdownMenu, DropdownMenuButtonProps, DropdownMenuEvents, DropdownMenuTrigger,
        },
        theme::Theme,
    };
    use gfx_ui::{build::Widget, elements::DynChildren, testing::with_build_context};

    #[test]
    fn quick_release_never_fires_the_command_beneath_a_new_popup() {
        assert!(!can_select(Duration::ZERO));
        assert!(!can_select(Duration::from_micros(199_999)));
        assert!(can_select(Duration::from_millis(200)));
        assert!(can_select(Duration::from_secs(2)));
    }

    #[test]
    fn a_press_delivers_only_one_primary_release_and_expires_with_its_trigger() {
        with_build_context(|ctx| {
            let root = DropdownMenu::build(ctx).unwrap();
            let press = OpeningPress::default();
            press.bind(ctx, root.id(), |_| Ok(())).unwrap();
            let active = || press.observer.get().unwrap().is_enabled();
            let first = ElementId::new(100);
            let sibling = ElementId::new(101);
            let now = Instant::now();
            let up = |button| PointerButtonChange::Released { button, last: true };
            press.start(first, now);
            press.retire_trigger(sibling);
            assert_eq!(press.take_release(up(MouseButton::Right)), None);
            assert!(active());
            assert_eq!(
                press.take_release(up(MouseButton::Left)),
                Some((first, now))
            );
            assert!(!active());
            assert_eq!(press.take_release(up(MouseButton::Left)), None);
            press.start(first, now);
            press.retire_trigger(first);
            assert!(!active());
            assert_eq!(press.take_release(up(MouseButton::Left)), None);
            press.start(sibling, now);
            assert_eq!(
                press.take_release(PointerButtonChange::Cancelled { button: None }),
                None
            );
            assert!(!active());
        });
    }

    #[test]
    fn only_a_committed_opening_owns_release_until_the_menu_closes() {
        with_build_context(|ctx| {
            let theme = Theme::default();
            let mut root = DropdownMenu::build(ctx).unwrap();
            let context = root.context();
            let model = context.model().unwrap();
            let mut trigger =
                DropdownMenuTrigger::<crate::dialog::DialogButton>::build(ctx).unwrap();
            let id = trigger.id();
            let source = ActivationSource::Pointer {
                x: 12.,
                y: 10.,
                button: MouseButton::Left,
                modifiers: Default::default(),
            };
            let press = || {
                model
                    .press_trigger(id, source, PointerDevice::Mouse)
                    .unwrap()
            };
            let armed = || model.press.observer.get().unwrap().is_enabled();
            let state = DropdownMenuState::controlled(StateCell::new(false));
            root.configure::<DynChildren, _>(
                ctx,
                &theme,
                &state,
                Default::default(),
                DropdownMenuEvents::default(),
                |_, _, _| Ok(()),
            )
            .unwrap();
            trigger
                .configure(
                    ctx,
                    &theme,
                    &context,
                    DropdownMenuButtonProps {
                        label: "Actions",
                        ..Default::default()
                    },
                    Default::default(),
                )
                .unwrap();
            press();
            assert!(!state.open.get_val() && !armed(), "uncommitted proposal");

            let state = DropdownMenuState::default();
            let veto = Cell::new(true);
            root.configure::<DynChildren, _>(
                ctx,
                &theme,
                &state,
                Default::default(),
                DropdownMenuEvents::new(move |_, event| {
                    if veto.replace(false) {
                        event.cancel()
                    }
                    Ok(())
                }),
                |_, _, _| Ok(()),
            )
            .unwrap();
            press();
            assert!(!state.open.get_val() && !armed(), "vetoed proposal");
            press();
            assert!(state.open.get_val() && armed());
            context.close().unwrap();
            assert!(!armed(), "dismissal before mouse up must retire the press");
            press();
            assert!(armed());
            press();
            assert!(!state.open.get_val() && !armed(), "closing press");
        });
    }
}
