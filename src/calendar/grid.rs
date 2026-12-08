//! Retained months, week rows and day slots. Navigation updates their source dates in place.
mod cell;
mod motion;

use super::{
    CalendarContext, CalendarDate as Date, CalendarLabel, CalendarMode, CalendarMonthContext,
    CalendarNavigationLayout, CalendarSelection, CalendarSurface, CalendarVisual, CalendarWeek,
    CalendarWeekContext,
    caption::Caption,
    content::VisualSlot,
    dates::{self, Month},
    model::Config,
    motion::{MonthMotion, MonthTransition},
    root::{Nav, configure_nav, position_nav_overlay, row},
    week_template::ConfigureWeek,
};
use crate::{
    bindings::Bindings,
    button::Button,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use cell::DayCell;
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Text},
    layout::StyleExt,
    lib::taffy::{Dimension, Display, FlexDirection, LengthPercentage, Position},
    macros::component,
    prelude::*,
    semantics::SemanticRole,
    text::{TextAlign, TextWeight, TextWrap},
    var::{DerivedCell, State, StateCell},
};
use std::rc::Rc;

pub(super) struct MonthView {
    pub index: usize,
    pub month: State<Month>,
    pub config: Rc<Config>,
    pub calendar: CalendarContext,
    pub theme: Theme,
    pub motion: Option<MonthMotion>,
    pub frozen_selection: Option<Rc<CalendarSelection>>,
}
impl MonthView {
    pub fn date(&self) -> Date {
        self.month.get_ref().date.unwrap_or(self.config.today)
    }
    pub fn direction(&self) -> FlexDirection {
        row(self.config.props.direction)
    }
    pub fn dimension(
        &self,
        b: &Bindings,
        f: impl Fn(f32) -> f32 + 'static,
    ) -> DerivedCell<Dimension> {
        let style = self.theme.style.clone();
        b.cell([style.dependency()], move || {
            Dimension::length(f(cell_size(style.get_val())))
        })
    }
    pub fn length(
        &self,
        b: &Bindings,
        f: impl Fn(f32) -> f32 + 'static,
    ) -> DerivedCell<LengthPercentage> {
        let style = self.theme.style.clone();
        b.cell([style.dependency()], move || {
            LengthPercentage::length(f(cell_size(style.get_val())))
        })
    }
}
fn cell_size(style: Style) -> f32 {
    if style == Style::Nova { 28. } else { 32. }
}

#[component(hierarchy:root {previous caption_host {outgoing_caption caption} next after_nav grid {head weeks_host {outgoing_weeks weeks}}},initialize:initialize,prepare:prepare_motion)]
pub(super) struct MonthWidget<M: CalendarSurface = Rect, G: CalendarSurface = Rect> {
    #[child]
    root: M,
    #[child]
    previous: Button,
    #[child]
    caption_host: Rect,
    #[child]
    outgoing_caption: DynChildren,
    #[child]
    caption: Caption,
    #[child]
    next: Button,
    #[child]
    #[overlay]
    after_nav: DynChildren,
    #[child]
    grid: G,
    #[child]
    head: DynChildren,
    #[child]
    weeks_host: Rect,
    #[child]
    #[view_transform]
    outgoing_weeks: DynChildren,
    #[child]
    #[view_transform]
    weeks: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    motion_view: Option<Rc<MonthView>>,
    #[default(StateCell::default())]
    motion_width: StateCell<f32>,
    #[default(None)]
    drawn_outgoing: Option<Rc<MonthTransition>>,
}
impl<M: CalendarSurface, G: CalendarSurface> MonthWidget<M, G> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.id();
        let grid = self.grid.id();
        if root != self.root.calendar_surface_mut().id()
            || grid != self.grid.calendar_surface_mut().id()
        {
            return Err(anyhow::anyhow!(
                "Calendar month and grid surfaces must be their native roots"
            )
            .into());
        }
        self.bindings.attach(ctx, self.id())
    }

    pub(super) fn configure_authored_roots(
        &mut self,
        ctx: &mut BuildContext,
        view: &MonthView,
        configure: &impl Fn(
            &mut M,
            &mut G,
            &mut BuildContext,
            CalendarMonthContext,
        ) -> gfx_ui::errors::Result<()>,
    ) -> gfx_ui::errors::Result<()> {
        let dates = view.month.clone();
        let month = self
            .bindings
            .cell([dates.dependency()], move || dates.get_ref().date);
        configure(
            self.root.as_mut(),
            self.grid.as_mut(),
            ctx,
            CalendarMonthContext {
                index: view.index,
                month: month.as_state().clone(),
            },
        )
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        view: &Rc<MonthView>,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let props = &view.config.props;
        let week_number = props.show_week_number;
        let columns = if week_number { 8. } else { 7. };
        let width = view.dimension(b, move |cell| cell * columns);
        let m = view.month.clone();
        let visible = b.cell([m.dependency()], move || m.get_ref().date.is_some());
        let v = visible.clone();
        self.root
            .position(Position::Static)
            .flex_direction(flex_column())
            .align_items(align_stretch())
            .flex_shrink(0.)
            .gap(px(16.))
            .display(&b.cell([v.dependency()], move || display(v.get_val())))
            .visible(&visible)
            .automation_id(format!("month-{}", view.index))
            .semantic_role(SemanticRole::Group);
        if view.config.interactive() {
            self.root.width(&width);
        } else {
            self.root.width(Dimension::max_content());
        }
        let around =
            props.nav_layout == CalendarNavigationLayout::AroundCaption && !props.hide_navigation;
        let model = view.calendar.model()?;
        for (button, next) in [(&mut self.previous, false), (&mut self.next, true)] {
            let show = around && view.index == if next { props.number_of_months - 1 } else { 0 };
            button
                .root
                .display(display(show))
                .visible(show)
                .align_self(Some(align_start()));
            if show {
                configure_nav(button, ctx, b, &view.theme, &model, &view.config, next)?;
            }
        }
        self.caption.configure(ctx, view)?;
        // The after-caption buttons belong to the final month, before its grid in Tab order.
        // The month is static so the absolute slot still spans the full positioned months row.
        let show_after = props.nav_layout == CalendarNavigationLayout::AfterCaption
            && !props.hide_navigation
            && view.index + 1 == props.number_of_months;
        position_nav_overlay(self.after_nav.as_mut(), show_after);
        if show_after {
            let view = view.clone();
            let bindings = b.clone();
            self.after_nav
                .handle()
                .push_with(move |nav: &mut Box<Nav>, ctx| {
                    let model = view.calendar.model()?;
                    nav.configure(ctx, &bindings, &view.theme, &model, &view.config)
                })
                .map_err(anyhow::Error::new)?;
        }
        let v = view.clone();
        let name = b.value([view.month.dependency()], move || {
            v.config.props.locale.grid_label(v.date())
        });
        self.grid
            .width(pct(100.))
            .flex_direction(flex_column())
            .semantic_role(SemanticRole::Grid)
            .automation_id(format!("month-{}.grid", view.index))
            .accessible_name(&name)
            .semantic_multiselectable(matches!(
                props.mode,
                CalendarMode::Multiple { .. } | CalendarMode::Range { .. }
            ));
        self.head
            .width(pct(100.))
            .height(px(20.))
            .flex_shrink(0.)
            .flex_direction(view.direction())
            .display(display(!props.hide_weekdays))
            .visible(!props.hide_weekdays)
            .automation_id(format!("month-{}.weekdays", view.index))
            .semantic_role(SemanticRole::Row);
        props.style_layout(
            super::CalendarLayoutPart::Weekdays,
            self.head.surface_mut(),
            ctx,
        )?;
        if !props.hide_weekdays {
            let head = self.head.handle();
            let mut batch = head.batch();
            let rules = dates::week_rules(props);
            for column in 0..(columns as usize) {
                let number = week_number && column == 0;
                let weekday = rules.starts_on.wrapping_add(if week_number {
                    column.saturating_sub(1)
                } else {
                    column
                } as i8);
                let v = view.clone();
                batch
                    .push_with::<Heading, _>(move |text, _| {
                        text.configure(&v, column, number, weekday)
                    })
                    .map_err(anyhow::Error::new)?;
            }
            head.submit(batch).map_err(anyhow::Error::new)?;
        }
        Self::mount_weeks(&mut self.weeks, view, ctx)?;
        self.configure_motion(ctx, view)
    }

    fn mount_weeks(
        host: &mut DynChildren,
        view: &Rc<MonthView>,
        ctx: &mut BuildContext,
    ) -> gfx_ui::errors::Result<()> {
        host.width(pct(100.)).flex_direction(flex_column());
        view.config.props.style_layout(
            super::CalendarLayoutPart::Weeks,
            host.surface_mut(),
            ctx,
        )?;
        let weeks = host.handle();
        let mut batch = weeks.batch();
        for row in 0..6 {
            let v = view.clone();
            if let Some(template) = &view.config.props.week_template {
                template.install(&mut batch, v, row)?;
            } else {
                batch
                    .push_with::<WeekRow, _>(move |week, ctx| week.configure(ctx, &v, row, None))
                    .map_err(anyhow::Error::new)?;
            }
        }
        weeks.submit(batch).map_err(anyhow::Error::new)?;
        Ok(())
    }
}

#[component(hierarchy:root {custom},initialize:initialize)]
struct Heading {
    #[child]
    root: Text,
    #[child]
    custom: VisualSlot,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl Heading {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    fn configure(
        &mut self,
        view: &MonthView,
        column: usize,
        number: bool,
        weekday: super::CalendarWeekday,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let locale = &view.config.props.locale;
        muted_text(&mut self.root, b, &view.theme);
        self.root
            .semantic_role(SemanticRole::ColumnHeader)
            .automation_id(format!("month-{}.weekday-{column}", view.index));
        if number {
            let width = view.dimension(b, |cell| cell);
            self.root
                .width(&width)
                .flex_shrink(0.)
                .accessible_name(locale.control_label(CalendarLabel::WeekNumber));
            if let Some(content) = &view.config.props.week_number_header_content {
                self.configure_custom(view, content, CalendarLabel::WeekNumber)?;
            }
        } else {
            self.root
                .flex_grow(1.)
                .flex_basis(px(0.))
                .min_width(px(0.))
                .accessible_name(locale.weekday(weekday, false))
                .text(locale.weekday(weekday, true));
            if let Some(content) = &view.config.props.weekday_content {
                self.configure_custom(view, content, weekday)?;
            }
        }
        Ok(())
    }

    fn configure_custom<T: Copy + 'static>(
        &mut self,
        view: &MonthView,
        content: &CalendarVisual<T>,
        value: T,
    ) -> gfx_ui::errors::Result<()> {
        self.custom
            .root
            .position(absolute())
            .inset(px(0.))
            .justify_content(justify_center())
            .align_items(align_center());
        let ready = self.custom.ready.clone();
        let tokens = view.theme.tokens.clone();
        // Preserve the native heading's intrinsic dimensions while the authored child paints.
        self.root.color(self.bindings.value(
            [ready.dependency(), tokens.dependency()],
            move || {
                Brush::Solid(if ready.get_val() {
                    Color::TRANSPARENT
                } else {
                    tokens.get_val().muted_foreground
                })
            },
        ));
        content.install(&self.custom.root.handle(), &StateCell::new(value))
    }
}

#[component(hierarchy:root {number {label custom} cells},initialize:initialize)]
pub(super) struct WeekRow<W: CalendarSurface = Rect> {
    #[child]
    root: W,
    #[child]
    number: Rect,
    #[child]
    label: Text,
    #[child]
    custom: VisualSlot,
    #[child]
    cells: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
}
impl<W: CalendarSurface> WeekRow<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let root = self.root.id();
        if root != self.root.calendar_surface_mut().id() {
            return Err(anyhow::anyhow!("Calendar week surface must be its native root").into());
        }
        self.bindings.attach(ctx, self.id())
    }

    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        view: &Rc<MonthView>,
        row: usize,
        authored: Option<&ConfigureWeek<W>>,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let week_number = view.config.props.show_week_number;
        let m = view.month.clone();
        let visible = b.cell([m.dependency()], move || {
            m.get_ref().weeks.get(row).is_some()
        });
        let v = visible.clone();
        self.root
            .width(pct(100.))
            .margin_top(px(8.))
            .flex_direction(view.direction())
            .align_items(align_start())
            .display(&b.cell([v.dependency()], move || display(v.get_val())))
            .visible(&visible)
            .semantic_role(SemanticRole::Row)
            .automation_id(format!("month-{}.week-{row}", view.index));
        let size = view.dimension(b, |cell| cell);
        self.number
            .display(display(week_number))
            .visible(week_number)
            .width(&size)
            .height(&size)
            .flex_shrink(0.)
            .justify_content(justify_center())
            .align_items(align_center())
            .automation_id(format!("month-{}.week-{row}.number", view.index))
            .semantic_role(SemanticRole::RowHeader);
        let data = (week_number || authored.is_some()).then(|| {
            let m = view.month.clone();
            b.cell([m.dependency()], move || {
                let month = m.get_ref();
                let week = month.weeks.get(row)?;
                Some(CalendarWeek {
                    number: week.number,
                    first: *week.days.first()?,
                    last: *week.days.last()?,
                })
            })
        });
        if week_number {
            let n = data.as_ref().unwrap();
            let source = n.clone();
            let locale = view.config.props.locale.clone();
            self.number
                .accessible_name(&b.value([n.dependency()], move || {
                    source
                        .get_val()
                        .map(|week| locale.week_label(week.number))
                        .unwrap_or_default()
                }));
            let locale = view.config.props.locale.clone();
            let formatted = n.clone();
            let ready = self.custom.ready.clone();
            self.label
                .text(b.value([n.dependency()], move || {
                    formatted
                        .get_val()
                        .map(|week| locale.week(week.number))
                        .unwrap_or_default()
                }))
                .display(&b.cell([ready.dependency()], move || display(!ready.get_val())));
            muted_text(&mut self.label, b, &view.theme);
            self.label.exclude_from_semantics();
            if let Some(content) = &view.config.props.week_number_content {
                content.install(&self.custom.root.handle(), n.as_state())?;
            }
        }
        self.cells
            .flex_basis(px(0.))
            .flex_grow(1.)
            .min_width(px(0.))
            .flex_direction(view.direction())
            .align_items(align_start());
        let host = self.cells.handle();
        let mut batch = host.batch();
        for column in 0..7 {
            let v = view.clone();
            batch
                .push_with::<DayCell, _>(move |cell, ctx| cell.configure(ctx, &v, row, column))
                .map_err(anyhow::Error::new)?;
        }
        host.submit(batch).map_err(anyhow::Error::new)?;
        if let (Some(configure), Some(data)) = (authored, data) {
            configure(
                self.root.as_mut(),
                ctx,
                CalendarWeekContext {
                    month_index: view.index,
                    row_index: row,
                    week: data.as_state().clone(),
                },
            )?;
        }
        Ok(())
    }
}

fn muted_text(text: &mut Text, b: &Bindings, theme: &Theme) {
    let t = theme.tokens.clone();
    text.family(FONT_FAMILY)
        .font_size(12.8)
        .line_height(20.)
        .weight(TextWeight::NORMAL)
        .align(TextAlign::Center)
        .color(b.value([t.dependency()], move || {
            Brush::Solid(t.get_val().muted_foreground)
        }));
    text.wrap(TextWrap::None);
}

fn display(visible: bool) -> Display {
    if visible {
        Display::Flex
    } else {
        Display::None
    }
}
