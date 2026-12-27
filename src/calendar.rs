//! Native Calendar and CalendarDayButton, composed from the pinned Base wrapper.
mod arithmetic;
mod caption;
mod content;
mod dates;
mod day;
mod grid;
mod layout_style;
mod locale;
mod model;
mod modifiers;
mod month_template;
mod motion;
mod numerals;
mod root;
mod selection;
mod week_template;

pub use arithmetic::{CalendarArithmetic, GregorianCalendarArithmetic};
pub use content::CalendarVisual;
pub use dates::CalendarNavigationTargets;
pub use day::{CalendarDayButton, CalendarDayButtonProps, CalendarDayButtonStyle};
pub use jiff::{
    civil::{Date as CalendarDate, Weekday as CalendarWeekday},
    tz::TimeZone as CalendarTimeZone,
};
pub use layout_style::{CalendarLayoutPart, CalendarLayoutStyle};
pub use locale::{CalendarLabel, CalendarLocale, EnglishCalendarLocale};
pub use model::{CalendarContext, CalendarGridMonth, CalendarGridWeek, CalendarSnapshot};
pub use modifiers::{CalendarDateModifiers, CalendarModifiers};
pub use month_template::{CalendarMonthContext, CalendarMonthTemplate};
pub use numerals::CalendarNumerals;
pub use root::{Calendar, CalendarRender, CalendarSurface};
pub use selection::{CalendarMatcher, CalendarMode, CalendarRange, CalendarSelection};
pub use week_template::{CalendarWeekContext, CalendarWeekTemplate};

use crate::{button::ButtonVariant, direction::Direction};
use gfx_ui::{
    elements::SvgDocument,
    input::{KeyInput, ModifiersState},
    scene::event_ctx::EventCtx,
    var::{State, StateCell},
};
use std::rc::Rc;

pub type CalendarDayButtonContent = CalendarVisual<CalendarDay>;
pub type CalendarDayCellContent = CalendarVisual<CalendarDay>;
pub type CalendarCaptionContent = CalendarVisual<CalendarDate>;
pub type CalendarDropdownContent = CalendarVisual<CalendarDate>;
pub type CalendarWeekNumberContent = CalendarVisual<Option<CalendarWeek>>;
pub type CalendarWeekdayContent = CalendarVisual<CalendarWeekday>;
pub type CalendarWeekNumberHeaderContent = CalendarVisual<CalendarLabel>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarCaption {
    #[default]
    Label,
    Dropdown,
    DropdownMonths,
    DropdownYears,
}
impl CalendarCaption {
    fn months(self) -> bool {
        matches!(self, Self::Dropdown | Self::DropdownMonths)
    }
    fn years(self) -> bool {
        matches!(self, Self::Dropdown | Self::DropdownYears)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CalendarNavigationLayout {
    #[default]
    BeforeCaption,
    AfterCaption,
    AroundCaption,
}

/// Optional vector drawings for the arrows that physically point left, right and down.
/// Navigation picks the horizontal drawing according to the Calendar's direction.
#[derive(Clone, Default)]
pub struct CalendarChevrons {
    pub left: Option<SvgDocument>,
    pub right: Option<SvgDocument>,
    pub down: Option<SvgDocument>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarWeekRules {
    pub starts_on: CalendarWeekday,
    /// The day in January that must belong to the first numbered week.
    pub first_week_contains: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarWeek {
    pub number: u8,
    pub first: CalendarDate,
    pub last: CalendarDate,
}
impl Default for CalendarWeekRules {
    fn default() -> Self {
        Self {
            starts_on: CalendarWeekday::Sunday,
            first_week_contains: 1,
        }
    }
}

#[derive(Clone)]
pub struct CalendarProps {
    pub mode: CalendarMode,
    pub today: Option<CalendarDate>,
    pub time_zone: Option<CalendarTimeZone>,
    pub start_month: Option<CalendarDate>,
    pub end_month: Option<CalendarDate>,
    pub number_of_months: usize,
    pub paged_navigation: bool,
    pub reverse_months: bool,
    pub fixed_weeks: bool,
    pub show_outside_days: bool,
    pub show_week_number: bool,
    pub hide_weekdays: bool,
    pub hide_navigation: bool,
    pub disable_navigation: bool,
    pub caption_layout: CalendarCaption,
    pub nav_layout: CalendarNavigationLayout,
    pub button_variant: ButtonVariant,
    pub chevrons: CalendarChevrons,
    pub layout_style: Option<CalendarLayoutStyle>,
    /// Optional application palette for the date buttons.
    pub day_button_style: Option<Rc<dyn CalendarDayButtonStyle>>,
    /// Optional native content for each interactive date.
    pub day_button_content: Option<CalendarDayButtonContent>,
    pub month_template: Option<CalendarMonthTemplate>,
    pub week_template: Option<CalendarWeekTemplate>,
    /// Optional native content for passive dates.
    pub day_cell_content: Option<CalendarDayCellContent>,
    pub caption_content: Option<CalendarCaptionContent>,
    pub month_dropdown_content: Option<CalendarDropdownContent>,
    pub year_dropdown_content: Option<CalendarDropdownContent>,
    pub week_number_content: Option<CalendarWeekNumberContent>,
    pub weekday_content: Option<CalendarWeekdayContent>,
    pub week_number_header_content: Option<CalendarWeekNumberHeaderContent>,
    pub auto_focus: bool,
    /// Animate month changes when the theme allows motion.
    pub animate: bool,
    pub iso_week: bool,
    pub broadcast_calendar: bool,
    pub week_rules: Option<CalendarWeekRules>,
    pub direction: Direction,
    pub disabled: Vec<CalendarMatcher>,
    pub hidden: Vec<CalendarMatcher>,
    pub modifiers: CalendarModifiers,
    pub locale: Rc<dyn CalendarLocale>,
    /// Date operations for the displayed periods, range length, and navigation.
    pub arithmetic: Rc<dyn CalendarArithmetic>,
    pub numerals: CalendarNumerals,
    pub accessible_name: Option<String>,
    pub footer: Option<String>,
}
impl Default for CalendarProps {
    fn default() -> Self {
        Self {
            mode: CalendarMode::None,
            today: None,
            time_zone: None,
            start_month: None,
            end_month: None,
            number_of_months: 1,
            paged_navigation: false,
            reverse_months: false,
            fixed_weeks: false,
            show_outside_days: true,
            show_week_number: false,
            hide_weekdays: false,
            hide_navigation: false,
            disable_navigation: false,
            caption_layout: CalendarCaption::Label,
            nav_layout: CalendarNavigationLayout::BeforeCaption,
            button_variant: ButtonVariant::Ghost,
            chevrons: CalendarChevrons::default(),
            layout_style: None,
            day_button_style: None,
            day_button_content: None,
            month_template: None,
            week_template: None,
            day_cell_content: None,
            caption_content: None,
            month_dropdown_content: None,
            year_dropdown_content: None,
            week_number_content: None,
            weekday_content: None,
            week_number_header_content: None,
            auto_focus: false,
            animate: false,
            iso_week: false,
            broadcast_calendar: false,
            week_rules: None,
            direction: Direction::Ltr,
            disabled: Vec::new(),
            hidden: Vec::new(),
            modifiers: CalendarModifiers::default(),
            locale: Rc::new(EnglishCalendarLocale),
            arithmetic: Rc::new(GregorianCalendarArithmetic),
            numerals: CalendarNumerals::Latin,
            accessible_name: None,
            footer: None,
        }
    }
}

impl CalendarProps {
    fn style_layout(
        &self,
        part: CalendarLayoutPart,
        rect: &mut gfx_ui::elements::Rect,
        ctx: &mut gfx_ui::build::BuildContext,
    ) -> gfx_ui::errors::Result<()> {
        self.layout_style
            .as_ref()
            .map_or(Ok(()), |style| style.apply(part, rect, ctx))
    }
}

/// Calendar dates are civil days. Use today_in to convert an instant for a chosen exchange zone.
pub fn today_in(time_zone: Option<&CalendarTimeZone>) -> CalendarDate {
    time_zone.map_or_else(
        || jiff::ZonedDateTime::now().date(),
        |zone| {
            jiff::Timestamp::now()
                .to_zoned_datetime(zone.clone())
                .date()
        },
    )
}

#[derive(Clone)]
pub struct CalendarState {
    pub month: StateCell<CalendarDate>,
    pub selected: State<CalendarSelection>,
    initial_date: CalendarDate,
    month_controlled: bool,
    selection_controlled: bool,
    use_today: bool,
}
impl CalendarState {
    pub fn new(default_month: CalendarDate) -> Self {
        Self {
            month: StateCell::new(default_month.first_of_month()),
            selected: State::new(CalendarSelection::None),
            initial_date: default_month,
            month_controlled: false,
            selection_controlled: false,
            use_today: false,
        }
    }
    pub fn with_selection(self, selected: CalendarSelection) -> Self {
        self.selected.set(selected);
        self
    }
    pub fn controlled_month(mut self, month: StateCell<CalendarDate>) -> Self {
        self.month = month;
        self.month_controlled = true;
        self
    }
    pub fn controlled_selection(mut self, selection: State<CalendarSelection>) -> Self {
        self.selected = selection;
        self.selection_controlled = true;
        self
    }
}
impl Default for CalendarState {
    fn default() -> Self {
        Self {
            use_today: true,
            ..Self::new(today_in(None))
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CalendarDayModifiers {
    pub today: bool,
    pub outside: bool,
    pub disabled: bool,
    pub hidden: bool,
    pub selected: bool,
    pub focused: bool,
    pub range_start: bool,
    pub range_middle: bool,
    pub range_end: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    pub date: CalendarDate,
    pub display_month: CalendarDate,
    pub modifiers: CalendarDayModifiers,
}

pub type CalendarDayHandler = Rc<dyn Fn(CalendarDay) -> anyhow::Result<()>>;
pub type CalendarDayKeyHandler =
    Rc<dyn Fn(CalendarDay, ModifiersState, &mut EventCtx<KeyInput>) -> anyhow::Result<()>>;
pub type CalendarSelectHandler = Rc<dyn Fn(&CalendarSelection, CalendarDay) -> anyhow::Result<()>>;
pub type CalendarMonthHandler = Rc<dyn Fn(CalendarDate) -> anyhow::Result<()>>;

#[derive(Clone, Default)]
pub struct CalendarEvents {
    pub on_select: Option<CalendarSelectHandler>,
    pub on_month_change: Option<CalendarMonthHandler>,
    pub on_previous: Option<CalendarMonthHandler>,
    pub on_next: Option<CalendarMonthHandler>,
    pub on_day_click: Option<CalendarDayHandler>,
    pub on_day_focus: Option<CalendarDayHandler>,
    pub on_day_blur: Option<CalendarDayHandler>,
    /// Observe a focused date's key press after Calendar handles navigation.
    pub on_day_key_down: Option<CalendarDayKeyHandler>,
    pub on_day_enter: Option<CalendarDayHandler>,
    pub on_day_leave: Option<CalendarDayHandler>,
}

#[cfg(test)]
mod tests;
