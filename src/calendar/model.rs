//! Navigation and selection are independent from the retained month and day widgets.
mod focus;
mod projection;

pub use projection::{CalendarGridMonth, CalendarGridWeek};

use super::{
    CalendarDate as Date, CalendarDay, CalendarDayModifiers, CalendarEvents, CalendarModifiers,
    CalendarNavigationTargets, CalendarProps, CalendarSelection, CalendarState, dates,
    dates::{Bounds, Month},
    motion::MonthMotion,
    numerals::numbered_locale,
    selection,
};
use crate::{bindings::Bindings, owner::Owner};
use gfx_ui::{
    build::{BuildContext, Widget},
    ids::ElementId,
    var::{DerivedCell, State, StateCell},
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::{Rc, Weak},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DayKey {
    pub date: Date,
    pub month: Date,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Slot {
    pub key: DayKey,
    pub flags: CalendarDayModifiers,
    pub first: bool,
    pub last: bool,
}

pub(super) struct Config {
    pub state: CalendarState,
    pub props: Rc<CalendarProps>,
    pub events: CalendarEvents,
    pub today: Date,
    pub bounds: Bounds,
    pub months: Vec<State<Month>>,
    pub generation: u64,
}
impl Config {
    pub fn interactive(&self) -> bool {
        self.props.mode != super::CalendarMode::None || self.events.on_day_click.is_some()
    }

    pub fn slot(&self, month: Date, date: Date, column: usize, count: usize) -> Slot {
        let outside = month != self.props.arithmetic.start_of_month(date);
        Slot {
            key: DayKey { date, month },
            flags: CalendarDayModifiers {
                today: date == self.today,
                outside,
                disabled: selection::matches(&self.props.disabled, date),
                hidden: !self.bounds.contains(date)
                    || (outside && !self.props.show_outside_days)
                    || selection::matches(&self.props.hidden, date),
                ..Default::default()
            },
            first: column == 0,
            last: column + 1 == count,
        }
    }
    fn month(&self) -> Date {
        let authored = self.state.month.get_val();
        if self.state.month_controlled {
            self.bounds.initial_month(authored, &self.props)
        } else {
            self.props.arithmetic.start_of_month(authored)
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarSnapshot {
    pub month: Date,
    pub displayed_months: Vec<Date>,
    pub previous_month: Option<Date>,
    pub next_month: Option<Date>,
    pub selected: CalendarSelection,
    pub focused_day: Option<CalendarDay>,
    pub tab_day: Option<CalendarDay>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NavigationReason {
    Programmatic,
    Previous,
    Next,
}

pub(super) struct Inner {
    owner: Owner,
    alive: Cell<bool>,
    config: RefCell<Option<Rc<Config>>>,
    pub navigation: StateCell<CalendarNavigationTargets>,
    pub selected: State<CalendarSelection>,
    pub focused: StateCell<Option<DayKey>>,
    pub tab: StateCell<Option<DayKey>>,
    pending_focus: Cell<Option<DayKey>>,
    focused_widget: Cell<Option<(ElementId, Slot)>>,
    recheck_focus: Cell<bool>,
    focus_layout_queued: Cell<bool>,
    last_focus: Cell<Option<DayKey>>,
    auto_focus: Cell<bool>,
    current_month: Cell<Option<Date>>,
    month_data: RefCell<Vec<Month>>,
    motion: RefCell<Option<MonthMotion>>,
    focusable: RefCell<HashMap<ElementId, StateCell<Option<Slot>>>>,
    stamp: Cell<Option<(u64, u64, u64)>>,
    revision: Cell<u64>,
    redraw: Box<dyn Fn()>,
}
#[derive(Clone)]
pub(super) struct Model(pub Rc<Inner>);
#[derive(Clone)]
pub struct CalendarContext(Weak<Inner>);
impl CalendarContext {
    /// Read the current configuration's authored date rules from a callback or native widget.
    pub fn modifiers(&self) -> anyhow::Result<CalendarModifiers> {
        Ok(self.model()?.config()?.props.modifiers.clone())
    }

    pub(super) fn model(&self) -> anyhow::Result<Model> {
        self.0
            .upgrade()
            .filter(|m| m.alive.get())
            .map(Model)
            .ok_or_else(|| anyhow::anyhow!("Calendar has retired"))
    }
    pub fn snapshot(&self) -> anyhow::Result<CalendarSnapshot> {
        let model = self.model()?;
        model.refresh()?;
        model.snapshot()
    }
    pub fn go_to_month(&self, date: Date) -> anyhow::Result<bool> {
        self.model()?.navigate(date, NavigationReason::Programmatic)
    }
    pub fn previous_month(&self) -> anyhow::Result<bool> {
        self.model()?.step(false)
    }
    pub fn next_month(&self) -> anyhow::Result<bool> {
        self.model()?.step(true)
    }
    /// Live date-based navigation choices for a native authored control.
    pub fn navigation_targets(&self) -> anyhow::Result<DerivedCell<CalendarNavigationTargets>> {
        Ok(self.model()?.0.navigation.map(|targets| targets))
    }
    /// Activate a visible, enabled instance of a day, preferring its owning month.
    /// An accepted activation can retain the current selection, such as at the required minimum.
    pub fn select_date(&self, date: Date) -> anyhow::Result<bool> {
        let model = self.model()?;
        model.refresh()?;
        let config = model.config()?;
        let mut slot = None;
        for month in model.0.month_data.borrow().iter() {
            let Some(m) = month.date else { continue };
            if month.weeks.iter().any(|week| week.days.contains(&date)) {
                let candidate = config.slot(m, date, 0, 1);
                if !candidate.flags.hidden && !candidate.flags.disabled {
                    slot = Some(candidate);
                    if !candidate.flags.outside {
                        break;
                    }
                }
            }
        }
        if let Some(slot) = slot {
            model.activate(slot, config.generation)?;
            Ok(config.interactive())
        } else {
            Ok(false)
        }
    }
}

struct Lease(Model);
impl Drop for Lease {
    fn drop(&mut self) {
        let inner = &self.0.0;
        inner.alive.set(false);
        inner.config.take();
        inner.month_data.take();
        inner.focusable.borrow_mut().clear();
    }
}

impl Model {
    pub fn new(ctx: &mut BuildContext, widget: &impl Widget) -> gfx_ui::errors::Result<Self> {
        let owner = Owner::new(ctx, widget, "Calendar")?;
        let redraw = widget.get_base().get_redraw_signal();
        let model = Self(Rc::new(Inner {
            owner,
            alive: Cell::new(true),
            config: RefCell::default(),
            navigation: StateCell::default(),
            selected: State::default(),
            focused: StateCell::default(),
            tab: StateCell::default(),
            pending_focus: Cell::default(),
            focused_widget: Cell::default(),
            recheck_focus: Cell::default(),
            focus_layout_queued: Cell::default(),
            last_focus: Cell::default(),
            auto_focus: Cell::default(),
            current_month: Cell::default(),
            month_data: RefCell::default(),
            motion: RefCell::default(),
            focusable: RefCell::default(),
            stamp: Cell::default(),
            revision: Cell::default(),
            redraw: Box::new(move || redraw.set(true)),
        }));
        let lease = Lease(model.clone());
        ctx.on_unmount(widget.id(), move |_| {
            drop(lease);
            Ok(())
        })?;
        Ok(model)
    }
    pub fn context(&self) -> CalendarContext {
        CalendarContext(Rc::downgrade(&self.0))
    }
    pub fn validate(&self, ctx: &BuildContext) -> anyhow::Result<()> {
        self.0.owner.validate(ctx)
    }
    pub fn set_motion(&self, motion: Option<MonthMotion>) {
        if let Some(previous) = self.0.motion.replace(motion) {
            previous.cancel();
        }
    }
    pub fn config(&self) -> anyhow::Result<Rc<Config>> {
        self.0
            .config
            .borrow()
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Calendar is unconfigured"))
    }
    pub fn matches_generation(&self, generation: u64) -> bool {
        self.0
            .config
            .borrow()
            .as_ref()
            .is_some_and(|c| c.generation == generation)
    }
    pub fn configure(
        &self,
        state: &CalendarState,
        mut props: CalendarProps,
        events: CalendarEvents,
        bindings: &Bindings,
    ) -> anyhow::Result<Rc<Config>> {
        anyhow::ensure!(
            (1..=239_988).contains(&props.number_of_months),
            "Invalid number of Calendar months"
        );
        anyhow::ensure!(
            (1..=7).contains(&dates::week_rules(&props).first_week_contains),
            "Calendar week rules must designate a January day from one to seven"
        );
        let today = props
            .today
            .unwrap_or_else(|| props.arithmetic.today(props.time_zone.as_ref()));
        let bounds = Bounds::from_props(&props, today);
        anyhow::ensure!(
            !bounds
                .start
                .zip(bounds.end)
                .is_some_and(|(start, end)| start > end),
            "Calendar start month follows its end month"
        );

        let initial = if state.month_controlled || state.month.revision() != 0 {
            state.month.get_val()
        } else if state.use_today {
            today
        } else {
            state.initial_date
        };
        let first = bounds.initial_month(initial, &props);
        bindings.clear();
        if !state.month_controlled {
            state.month.set_if_changed(first);
        }
        let generation = self
            .0
            .config
            .borrow()
            .as_ref()
            .map_or(0, |c| c.generation.wrapping_add(1));
        props.locale = numbered_locale(props.locale, props.numerals);
        let config = Rc::new(Config {
            state: state.clone(),
            months: (0..props.number_of_months)
                .map(|_| State::default())
                .collect(),
            props: Rc::new(props),
            events,
            today,
            bounds,
            generation,
        });
        self.0.focusable.borrow_mut().clear();
        self.0
            .auto_focus
            .set(config.props.auto_focus && config.interactive());
        self.0.last_focus.set(None);
        self.0.pending_focus.set(None);
        self.0.focused_widget.set(None);
        self.0.recheck_focus.set(false);
        self.0.focus_layout_queued.set(false);
        self.0.focused.set_if_changed(None);
        self.0.current_month.set(None);
        self.0.stamp.set(None);
        self.0.config.replace(Some(config.clone()));
        let c = self.context();
        bindings.watch(&state.month, move |_| {
            if let Ok(model) = c.model() {
                (model.0.redraw)();
            }
        });
        let c = self.context();
        let watch = state.selected.watch(move || {
            if let Ok(model) = c.model() {
                (model.0.redraw)();
            }
        });
        bindings.on_retire(move || drop(watch));
        self.refresh()?;
        Ok(config)
    }
    pub fn refresh(&self) -> anyhow::Result<()> {
        let Some(c) = self.0.config.borrow().clone() else {
            return Ok(());
        };
        let stamp = (
            c.state.month.revision(),
            c.state.selected.revision(),
            self.0.revision.get(),
        );
        if self.0.stamp.get() == Some(stamp) {
            return Ok(());
        }
        let month = c.month();
        let previous = self.0.current_month.replace(Some(month));
        if previous != Some(month) {
            let grid = dates::display(month, c.bounds, &c.props);
            if previous.is_some()
                && let Some(motion) = self.0.motion.borrow().as_ref()
            {
                motion.start(
                    &self.0.month_data.borrow(),
                    &grid,
                    &self.0.selected.get_ref(),
                    self.0.focused.get_val().is_some(),
                    c.props.direction,
                );
            }
            for (i, slot) in c.months.iter().enumerate() {
                slot.set_if_changed(grid.get(i).cloned().unwrap_or_default());
            }
            if self
                .0
                .pending_focus
                .get()
                .is_some_and(|key| !grid.iter().any(|month| month.date == Some(key.month)))
            {
                self.0.pending_focus.set(None);
            }
            self.0.month_data.replace(grid);
            self.0
                .recheck_focus
                .set(self.0.focused_widget.get().is_some());
            self.0
                .navigation
                .set_if_changed(CalendarNavigationTargets::new(month, c.bounds, &c.props));
        }
        self.0
            .selected
            .set_if_changed(c.state.selected.get_ref().for_mode(c.props.mode));
        self.publish_tab(&c);
        self.0.stamp.set(Some(stamp));
        Ok(())
    }
    fn snapshot(&self) -> anyhow::Result<CalendarSnapshot> {
        let c = self.config()?;
        let nav = self.0.navigation.get_val();
        let find = |key: DayKey| self.describe(c.slot(key.month, key.date, 0, 1));
        Ok(CalendarSnapshot {
            month: c.month(),
            displayed_months: self
                .0
                .month_data
                .borrow()
                .iter()
                .filter_map(|m| m.date)
                .collect(),
            previous_month: nav.previous,
            next_month: nav.next,
            selected: self.0.selected.get_ref().clone(),
            focused_day: self.0.focused.get_val().map(find),
            tab_day: self.0.tab.get_val().map(find),
        })
    }
    pub fn invalidate(&self) {
        self.0.revision.set(self.0.revision.get().wrapping_add(1));
        (self.0.redraw)();
    }
    pub fn describe(&self, slot: Slot) -> CalendarDay {
        let mut modifiers = slot.flags;
        modifiers.focused = self.0.focused.get_val() == Some(slot.key);
        self.0
            .selected
            .get_ref()
            .apply(slot.key.date, &mut modifiers);
        CalendarDay {
            date: slot.key.date,
            display_month: slot.key.month,
            modifiers,
        }
    }
    pub fn activate(&self, slot: Slot, generation: u64) -> anyhow::Result<()> {
        if slot.flags.hidden || slot.flags.disabled || !self.matches_generation(generation) {
            return Ok(());
        }
        let c = self.config()?;
        let day = self.describe(slot);
        let selected = self.0.selected.get_ref().clone();
        if let Some(next) = selection::select(
            c.props.mode,
            &selected,
            slot.key.date,
            &c.props.disabled,
            c.props.arithmetic.as_ref(),
        ) {
            if !c.state.selection_controlled {
                c.state.selected.set_if_changed(next.clone());
            }
            if let Some(on_select) = &c.events.on_select {
                on_select(&next, day)?;
            }
        }
        if let Some(click) = &c.events.on_day_click {
            click(day)?;
        }
        self.refresh()?;
        Ok(())
    }
    pub fn navigate(&self, date: Date, reason: NavigationReason) -> anyhow::Result<bool> {
        let c = self.config()?;
        if c.props.disable_navigation {
            return Ok(false);
        }
        let month = c.bounds.month(date, c.props.arithmetic.as_ref());
        if !c.state.month_controlled {
            c.state.month.set_if_changed(month);
        }
        if let Some(change) = &c.events.on_month_change {
            change(month)?;
        }
        let event = match reason {
            NavigationReason::Previous => c.events.on_previous.as_ref(),
            NavigationReason::Next => c.events.on_next.as_ref(),
            NavigationReason::Programmatic => None,
        };
        if let Some(event) = event {
            event(date)?;
        }
        self.refresh()?;
        Ok(true)
    }
    pub fn step(&self, next: bool) -> anyhow::Result<bool> {
        self.refresh()?;
        let n = self.0.navigation.get_val();
        match if next { n.next } else { n.previous } {
            Some(date) => self.navigate(
                date,
                if next {
                    NavigationReason::Next
                } else {
                    NavigationReason::Previous
                },
            ),
            None => Ok(false),
        }
    }
    #[cfg(test)]
    pub fn day_nodes(&self) -> Vec<ElementId> {
        self.0.focusable.borrow().keys().copied().collect()
    }

    pub fn register_day(&self, id: ElementId, day: StateCell<Option<Slot>>, b: &Bindings) {
        self.0.focusable.borrow_mut().insert(id, day);
        let c = self.context();
        b.on_retire(move || {
            if let Ok(m) = c.model() {
                m.0.focusable.borrow_mut().remove(&id);
            }
        });
    }
}
