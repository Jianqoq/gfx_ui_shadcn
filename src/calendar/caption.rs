//! The caption label and its month/year controls share the calendar's civil date source.
use super::{
    CalendarCaption, CalendarDate as Date, CalendarLabel, content::VisualSlot, grid::MonthView,
    model::NavigationReason,
};
use crate::{
    bindings::Bindings,
    native_select::{
        NativeSelect, NativeSelectEvents, NativeSelectOption, NativeSelectOptionProps,
        NativeSelectProps, NativeSelectState, NativeSelectValue,
    },
    theme::{FONT_FAMILY, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{Rect, Svg, Text},
    layout::StyleExt,
    lib::taffy::{Dimension, Display},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderWidths},
    semantics::SemanticRole,
    text::{TextWeight, TextWrap},
};
use std::rc::Rc;

const DOWN: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"#;

#[component(hierarchy:root {label custom month year announcement},initialize:initialize)]
pub(super) struct Caption {
    #[child]
    #[opacity]
    pub root: Rect,
    #[child]
    label: Text,
    #[child]
    custom: VisualSlot,
    #[child]
    month: Dropdown,
    #[child]
    year: Dropdown,
    #[child]
    announcement: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl Caption {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        view: &Rc<MonthView>,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let options = &view.config.props;
        let label = options.caption_layout == CalendarCaption::Label;
        let cell = view.dimension(b, |cell| cell);
        self.root
            .width(pct(100.))
            .height(&cell)
            .flex_shrink(0.)
            .flex_direction(view.direction())
            .align_items(align_center())
            .justify_content(justify_center())
            .gap(px(6.))
            .automation_id(format!("month-{}.caption", view.index))
            .semantic_role(SemanticRole::Group);
        let padding = view.length(b, |cell| cell);
        self.root.pad_left(&padding).pad_right(&padding);
        let source = view.month.clone();
        let locale = options.locale.clone();
        let v = view.clone();
        let text = b.value([source.dependency()], move || locale.caption(v.date()));
        let ready = self.custom.ready.clone();
        let stock_label = b.cell([ready.dependency()], move || label && !ready.get_val());
        let stock = stock_label.clone();
        self.label
            .display(&b.cell([stock.dependency()], move || {
                if stock.get_val() {
                    Display::Flex
                } else {
                    Display::None
                }
            }))
            .visible(&stock_label)
            // Status replaces the automatic Text role. Publish the same value for the
            // native live region so changes are readable when the month is updated.
            .semantic_role(SemanticRole::Status)
            .accessible_name(&text);
        caption_text(&mut self.label, view);
        self.label.text(&text);
        let stock = stock_label.clone();
        self.announcement
            .position(absolute())
            .width(px(0.))
            .height(px(0.))
            .visible(&b.cell([stock.dependency()], move || !stock.get_val()))
            .semantic_role(SemanticRole::Status)
            .accessible_name(&text);
        if !label {
            self.month.configure(ctx, view, true)?;
            self.year.configure(ctx, view, false)?;
        } else {
            self.month.root.display(Display::None).visible(false);
            self.year.root.display(Display::None).visible(false);
            if let Some(content) = &options.caption_content {
                let v = view.clone();
                let date = b.cell([view.month.dependency()], move || v.date());
                content.install(&self.custom.root.handle(), date.as_state())?;
            }
        }
        Ok(())
    }
}

#[component(hierarchy:root {text arrow select ring},initialize:initialize)]
struct Dropdown {
    #[child]
    root: Rect,
    #[child]
    text: Text,
    #[child]
    arrow: Svg,
    #[child]
    select: NativeSelect,
    #[child]
    #[overlay]
    ring: Rect,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl Dropdown {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        view: &Rc<MonthView>,
        month: bool,
    ) -> gfx_ui::errors::Result<()> {
        let b = &self.bindings;
        let props = &view.config.props;
        let with_select = if month {
            props.caption_layout.months()
        } else {
            props.caption_layout.years()
        };
        let id = format!(
            "month-{}.{}-dropdown",
            view.index,
            if month { "month" } else { "year" }
        );
        self.root
            .automation_id(format!("{id}-frame"))
            .width(Dimension::max_content())
            .height(px(20.))
            .flex_shrink(0.)
            .flex_direction(view.direction())
            .align_items(align_center())
            .gap(px(4.));
        caption_text(&mut self.text, view);
        let locale = props.locale.clone();
        let v = view.clone();
        self.text.text(b.value([view.month.dependency()], move || {
            let date = v.date();
            if month {
                locale.month(date, true)
            } else {
                locale.year(v.config.props.arithmetic.year_number(date))
            }
        }));
        self.select.display(if with_select {
            Display::Flex
        } else {
            Display::None
        });
        self.arrow.display(if with_select {
            Display::Flex
        } else {
            Display::None
        });
        self.ring.display(if with_select {
            Display::Flex
        } else {
            Display::None
        });
        if !with_select {
            return Ok(());
        }
        self.text.exclude_from_semantics();
        if let Some(document) = &props.chevrons.down {
            self.arrow.document(document.clone());
        } else {
            self.arrow.data(DOWN)?;
        }
        let tokens = view.theme.tokens.clone();
        let t = tokens.clone();
        self.arrow
            .width(px(14.))
            .height(px(14.))
            .flex_shrink(0.)
            .current_color(&b.cell([t.dependency()], move || t.get_val().muted_foreground))
            .exclude_from_semantics();
        self.arrow.interaction_handle().set_enabled(false);
        let v = view.clone();
        let value = b.value([view.month.dependency()], move || {
            let arithmetic = v.config.props.arithmetic.as_ref();
            let date = v.date();
            let value = if month {
                i16::from(arithmetic.month_number(date)) - 1
            } else {
                arithmetic.year_number(date)
            };
            NativeSelectValue::Single(Some(value.to_string()))
        });
        let state = NativeSelectState::controlled(value.as_state().clone());
        state.disabled.set(props.disable_navigation);
        let label = props.locale.control_label(if month {
            CalendarLabel::MonthDropdown
        } else {
            CalendarLabel::YearDropdown
        });
        let v = view.clone();
        self.select.configure(
            ctx,
            &view.theme,
            &state,
            NativeSelectProps {
                accessible_name: Some(&label),
                ..Default::default()
            },
            NativeSelectEvents {
                on_change: Some(Rc::new(move |event| {
                    let value: i16 = event.value.parse()?;
                    let date = v.date();
                    let arithmetic = v.config.props.arithmetic.as_ref();
                    let next = if month {
                        arithmetic.date_in_month(arithmetic.year_number(date), (value + 1) as i8)
                    } else {
                        arithmetic.date_in_month(value, arithmetic.month_number(date))
                    };
                    let model = v.calendar.model()?;
                    if let Some(next) = next
                        && model.matches_generation(v.config.generation)
                    {
                        model.navigate(next, NavigationReason::Programmatic)?;
                    }
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        self.select.automation_id(id);
        let focus = self.select.use_embedded_trigger();
        let bounds = view.config.bounds;
        let arithmetic = props.arithmetic.as_ref();
        let entries = if month {
            0..=11
        } else {
            arithmetic.year_number(bounds.start.unwrap_or(Date::MIN))
                ..=arithmetic.year_number(bounds.end.unwrap_or(Date::MAX))
        };
        let select = self.select.context();
        let body = self.select.body_mut().handle();
        let mut batch = body.batch();
        for entry in entries {
            let select = select.clone();
            let locale = &view.config.props.locale;
            let disabled = month.then(|| {
                let m = view.month.clone();
                let fallback = view.config.today;
                let arithmetic = props.arithmetic.clone();
                b.cell([m.dependency()], move || {
                    let year = arithmetic.year_number(m.get_ref().date.unwrap_or(fallback));
                    arithmetic
                        .date_in_month(year, (entry + 1) as i8)
                        .is_none_or(|date| !bounds.contains(date))
                })
            });
            let text = if month {
                locale.month(
                    arithmetic
                        .date_in_month(arithmetic.year_number(view.date()), (entry + 1) as i8)
                        .ok_or_else(|| anyhow::anyhow!("Missing Calendar month {}", entry + 1))?,
                    true,
                )
            } else {
                locale.year(entry)
            };
            batch
                .push_with::<NativeSelectOption, _>(move |option, ctx| {
                    option.configure(
                        ctx,
                        &select,
                        NativeSelectOptionProps {
                            text: &text,
                            value: Some(&entry.to_string()),
                            disabled: disabled.as_ref().map(|d| d.as_state()),
                            ..Default::default()
                        },
                    )?;
                    Ok(())
                })
                .map_err(anyhow::Error::new)?;
        }
        body.submit(batch).map_err(anyhow::Error::new)?;
        let t = tokens.clone();
        let radius = b.cell([t.dependency()], move || {
            BorderRadius::all(t.get_val().radius * 0.8)
        });
        // The installed recipe expands the frame's radius but leaves the dropdown
        // border/shadow class unresolved. Expose a ring only for native keyboard focus.
        self.root.border_radius(&radius);
        let r = radius.clone();
        self.ring
            .position(absolute())
            .inset_left(px(-3.))
            .inset_right(px(-3.))
            .inset_top(px(-3.))
            .inset_bottom(px(-3.))
            .border_widths(BorderWidths::all(3.))
            .border_radius(&b.cell([r.dependency()], move || {
                crate::button_group::ring_radius(r.get_val())
            }))
            .border_color(b.value([tokens.dependency(), focus.dependency()], move || {
                Brush::Solid(if focus.get_val().focused {
                    alpha(tokens.get_val().ring, 0.5)
                } else {
                    Color::TRANSPARENT
                })
            }))
            .exclude_from_semantics();
        self.ring.interaction_handle().set_enabled(false);
        Ok(())
    }
}

fn caption_text(text: &mut Text, view: &MonthView) {
    let t = view.theme.tokens.clone();
    text.family(FONT_FAMILY)
        .font_size(14.)
        .line_height(20.)
        .weight(TextWeight::MEDIUM)
        .color(gfx_ui::var::Derived::computed_eq(
            [t.dependency()],
            move || Brush::Solid(t.get_val().foreground),
        ));
    text.flex_shrink(0.);
    text.wrap(TextWrap::None);
}
