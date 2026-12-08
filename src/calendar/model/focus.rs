//! Roving focus follows civil days, including when the target crosses a month boundary.
use super::*;
use gfx_ui::{
    input::{ElementState, Key, KeyInput, ModifiersState, NamedKey},
    scene::event_ctx::EventCtx,
};

#[derive(Clone, Copy)]
enum Move {
    Days(i64),
    Weeks(i64),
    Months(i64),
    Years(i64),
    WeekStart,
    WeekEnd,
}
impl Move {
    fn forward(self) -> bool {
        match self {
            Self::Days(n) | Self::Weeks(n) | Self::Months(n) | Self::Years(n) => n > 0,
            Self::WeekStart => false,
            Self::WeekEnd => true,
        }
    }
    fn apply(self, date: Date, config: &Config) -> Date {
        let props = &config.props;
        let arithmetic = props.arithmetic.as_ref();
        let limit = if self.forward() { Date::MAX } else { Date::MIN };
        match self {
            Self::Days(n) => arithmetic.add_days(date, n),
            Self::Weeks(n) => arithmetic.add_weeks(date, n),
            Self::Months(n) => arithmetic.add_months(date, n).unwrap_or(limit),
            Self::Years(n) => arithmetic.add_years(date, n).unwrap_or(limit),
            Self::WeekStart if props.broadcast_calendar => arithmetic.start_of_broadcast_week(date),
            Self::WeekEnd if props.broadcast_calendar => arithmetic.end_of_broadcast_week(date),
            Self::WeekStart => arithmetic.start_of_week(date, dates::week_rules(props).starts_on),
            Self::WeekEnd => arithmetic.end_of_week(date, dates::week_rules(props).starts_on),
        }
    }
}

impl Model {
    pub(super) fn publish_tab(&self, c: &Config) {
        if !c.interactive() {
            self.0.tab.set_if_changed(None);
            return;
        }
        let grid = self.0.month_data.borrow();
        let selected = self.0.selected.get_ref();
        let last = self.0.focused.get_val().or_else(|| self.0.last_focus.get());
        let mut best = None;
        for month in grid.iter() {
            let Some(m) = month.date else { continue };
            for date in month
                .weeks
                .iter()
                .flat_map(|week| week.days.iter().copied())
            {
                let slot = c.slot(m, date, 0, 1);
                if slot.flags.outside || slot.flags.hidden || slot.flags.disabled {
                    continue;
                }
                let priority = if last == Some(slot.key) {
                    3
                } else if selected.contains(date) {
                    2
                } else if slot.flags.today {
                    1
                } else {
                    0
                };
                if best.is_none_or(|(current, _)| priority > current) {
                    best = Some((priority, slot.key));
                }
            }
        }
        let target = best.map(|(_, key)| key);
        self.0.tab.set_if_changed(target);
        if target.is_some() && self.0.auto_focus.replace(false) {
            self.0.pending_focus.set(target);
        }
    }

    pub fn focus_day(&self, id: ElementId, slot: Slot, generation: u64) -> anyhow::Result<()> {
        if !self.matches_generation(generation) || slot.flags.hidden || slot.flags.disabled {
            return Ok(());
        }
        self.0.focused_widget.set(Some((id, slot)));
        self.0.focused.set_if_changed(Some(slot.key));
        self.invalidate();
        if let Some(f) = &self.config()?.events.on_day_focus {
            f(self.describe(slot))?;
        }
        Ok(())
    }

    pub fn blur_day(&self, id: ElementId, generation: u64) -> anyhow::Result<()> {
        let Some((owner, slot)) = self.0.focused_widget.get() else {
            return Ok(());
        };
        if owner != id || !self.matches_generation(generation) {
            return Ok(());
        }
        self.0.focused_widget.set(None);
        self.0.focused.set_if_changed(None);
        self.0.last_focus.set(Some(slot.key));
        self.invalidate();
        if let Some(f) = &self.config()?.events.on_day_blur {
            f(self.describe(slot))?;
        }
        Ok(())
    }

    pub fn day_key(
        &self,
        e: &mut EventCtx<KeyInput>,
        modifiers: ModifiersState,
        slot: Slot,
        generation: u64,
    ) -> anyhow::Result<()> {
        if e.event.state != ElementState::Pressed || !self.matches_generation(generation) {
            return Ok(());
        }
        let c = self.config()?;
        let notification = c
            .events
            .on_day_key_down
            .as_ref()
            .map(|handler| (handler, self.describe(slot)));
        let shift = modifiers.shift_key();
        let right = if c.props.direction == crate::direction::Direction::Rtl {
            -1
        } else {
            1
        };
        let movement = match e.event.logical_key {
            Key::Named(NamedKey::ArrowLeft) => Some(if shift {
                Move::Months(-right)
            } else {
                Move::Days(-right)
            }),
            Key::Named(NamedKey::ArrowRight) => Some(if shift {
                Move::Months(right)
            } else {
                Move::Days(right)
            }),
            Key::Named(NamedKey::ArrowDown) => Some(if shift {
                Move::Years(1)
            } else {
                Move::Weeks(1)
            }),
            Key::Named(NamedKey::ArrowUp) => Some(if shift {
                Move::Years(-1)
            } else {
                Move::Weeks(-1)
            }),
            Key::Named(NamedKey::PageDown) => Some(if shift {
                Move::Years(1)
            } else {
                Move::Months(1)
            }),
            Key::Named(NamedKey::PageUp) => Some(if shift {
                Move::Years(-1)
            } else {
                Move::Months(-1)
            }),
            Key::Named(NamedKey::Home) => Some(Move::WeekStart),
            Key::Named(NamedKey::End) => Some(Move::WeekEnd),
            _ => None,
        };
        if let Some(movement) = movement {
            self.move_focus(e, &c, slot.key.date, movement)?;
        }
        if let Some((handler, day)) = notification {
            handler(day, modifiers, e)?;
        }
        Ok(())
    }

    fn move_focus(
        &self,
        e: &mut EventCtx<KeyInput>,
        config: &Config,
        from: Date,
        movement: Move,
    ) -> anyhow::Result<()> {
        if let Some(date) = next_day(config, from, movement) {
            let month = date.first_of_month();
            let is_displayed = self
                .0
                .month_data
                .borrow()
                .iter()
                .any(|m| m.date == Some(month));
            if !is_displayed && !self.navigate(month, NavigationReason::Programmatic)? {
                return Ok(());
            }
            let is_displayed = self
                .0
                .month_data
                .borrow()
                .iter()
                .any(|m| m.date == Some(month));
            if is_displayed {
                self.0.pending_focus.set(Some(DayKey { date, month }));
                self.try_focus(e)?;
            }
        }
        Ok(())
    }

    fn target(&self, target: DayKey) -> Option<(ElementId, Slot)> {
        self.0.focusable.borrow().iter().find_map(|(&id, source)| {
            let slot = source.get_val()?;
            (slot.key == target && !slot.flags.hidden && !slot.flags.disabled).then_some((id, slot))
        })
    }

    fn try_focus<E>(&self, event: &mut EventCtx<E>) -> anyhow::Result<bool> {
        let Some((id, slot)) = self.0.pending_focus.get().and_then(|key| self.target(key)) else {
            return Ok(false);
        };
        if !event.request_focus(id) {
            return Ok(false);
        }
        self.0.pending_focus.set(None);
        if event.is_focused(id) && self.0.focused.get_val() != Some(slot.key) {
            // A new date can occupy the same native slot. Native Focused/Blurred are
            // delivered for element changes, so transfer the logical date explicitly.
            let generation = self.config()?.generation;
            self.blur_day(id, generation)?;
            self.focus_day(id, slot, generation)?;
        }
        Ok(true)
    }

    pub fn queue_focus_layout(&self) -> bool {
        // Month, week and day factories may commit in separate frames. Only queue
        // the initial focus after the target has registered a real native node.
        let target_exists = self
            .0
            .pending_focus
            .get()
            .is_some_and(|key| self.target(key).is_some());
        (self.0.recheck_focus.get() || target_exists) && !self.0.focus_layout_queued.replace(true)
    }

    pub fn settle_focus<E>(&self, event: &mut EventCtx<E>) -> anyhow::Result<()> {
        self.0.focus_layout_queued.set(false);
        let recheck = self.0.recheck_focus.replace(false);
        if self.try_focus(event)? {
            return Ok(());
        }
        self.0.pending_focus.set(None);
        if recheck
            && let Some((id, day)) = self.0.focused_widget.get()
            && event.is_focused(id)
        {
            match self.target(day.key) {
                Some((other, _)) if other != id => {
                    event.request_focus(other);
                }
                Some(_) => {}
                // An external month change must not silently focus the new date in the old slot.
                None => {
                    event.request_clear_focus();
                }
            }
        }
        Ok(())
    }
}

fn next_day(c: &Config, mut date: Date, movement: Move) -> Option<Date> {
    // The pinned source bounds the repeated same-unit search for hidden and disabled dates.
    for _ in 0..=365 {
        let next = c
            .bounds
            .directional(movement.apply(date, c), movement.forward());
        if !selection::matches(&c.props.disabled, next)
            && !selection::matches(&c.props.hidden, next)
        {
            return Some(next);
        }
        if next == date {
            break;
        }
        date = next;
    }
    None
}
