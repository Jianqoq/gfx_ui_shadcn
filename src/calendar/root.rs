//! Calendar frame, responsive month order, and retained navigation controls.
use super::{
    CalendarContext, CalendarEvents, CalendarLabel, CalendarNavigationLayout, CalendarProps,
    CalendarState,
    grid::{MonthView, MonthWidget},
    model::{Config, Model},
    motion::MonthMotion,
};
use crate::{
    bindings::Bindings,
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    data::{Attributes, Provider, Reading},
    direction::Direction,
    style::Style,
    theme::{FONT_FAMILY, Theme},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, DynSlot, DynSlotHandle, Rect, Text},
    layout::StyleExt,
    lib::taffy::{Dimension, Display, FlexDirection, LengthPercentage},
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    var::{State, StateCell},
};
use std::rc::Rc;

const LEFT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg>"#;
const RIGHT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg>"#;

/// The Calendar's stock Rect-backed root.
pub type Calendar = CalendarRender<Rect>;

/// A native host providing the Calendar's own layout and paint surface.
pub trait CalendarSurface: Widget + StyleExt + 'static {
    fn calendar_surface_mut(&mut self) -> &mut Rect;
}

impl CalendarSurface for Rect {
    fn calendar_surface_mut(&mut self) -> &mut Rect {
        self
    }
}

impl CalendarSurface for DynChildren {
    fn calendar_surface_mut(&mut self) -> &mut Rect {
        self.surface_mut()
    }
}

/// Mounts the Calendar's native grid and controls in an authored native root.
#[component(hierarchy:root {body {before months} footer footer_content},initialize:initialize,prepare:prepare)]
pub struct CalendarRender<W: CalendarSurface = Rect> {
    #[child]
    pub root: W,
    #[child]
    body: Rect,
    #[child]
    #[overlay]
    before: Nav,
    #[child]
    months: DynChildren,
    #[child]
    pub footer: Text,
    #[child]
    footer_content: DynSlot,
    #[default(false)]
    has_text_footer: bool,
    #[default(false)]
    has_native_footer: bool,
    #[default(false)]
    has_configured_name: bool,
    #[default(None)]
    model: Option<Model>,
    #[default(None)]
    motion: Option<MonthMotion>,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    data: Option<(Provider, Reading)>,
    #[default(StateCell::default())]
    embedded: StateCell<bool>,
    #[default(StateCell::default())]
    wide: StateCell<bool>,
}

impl<W: CalendarSurface> CalendarRender<W> {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let id = self.root.id();
        if id != self.root.calendar_surface_mut().id() {
            return Err(
                anyhow::anyhow!("CalendarRender requires a surface on the authored root").into(),
            );
        }
        self.model = Some(Model::new(ctx, self.root.as_ref())?);
        self.bindings.attach(ctx, self.id())?;
        let provider = Provider::new(ctx, self.root.as_ref())?;
        let reading = Reading::new(
            ctx,
            Rc::downgrade(&self.root.get_base().get_redraw_signal()),
        );
        self.data = Some((provider, reading));
        self.footer_content
            .display(Display::None)
            .visible(false)
            .semantic_role(SemanticRole::Status)
            .automation_id("calendar-footer")
            .semantics_handle()
            .set_name_from_descendant_text(true);
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if self.has_native_footer != self.footer_content.child_id().is_some() {
            self.update_footer_visibility();
        }
        // The viewport becomes available after the initial widget configuration.
        if let Some((width, _)) = ctx.viewport_size() {
            self.wide.set_if_changed(width >= 768.);
        }
        let reading = &self.data.as_ref().unwrap().1;
        // Source ancestor selectors stop at the physical portal, even when its
        // content retains the original native parent for events and lifetime.
        let embedded = reading.source_ancestors(ctx, self.id())?.skip(1).any(|id| {
            reading.matches(ctx, id, "slot", "card-content")
                || reading.matches(ctx, id, "slot", "popover-content")
        });
        self.embedded.set_if_changed(embedded);
        let model = self.model.as_ref().unwrap();
        model.refresh()?;
        if model.queue_focus_layout() {
            let context = model.context();
            // The Calendar owns the body. Keep focus subscriptions off the authored
            // root so a reconfiguration can retire them without clearing caller events.
            self.body.on_layout_update_after_visible(ctx, move |event| {
                context.model()?.settle_focus(event)
            });
        }
        Ok(())
    }

    pub fn context(&self) -> CalendarContext {
        self.model.as_ref().unwrap().context()
    }

    /// The native footer slot replaces the configured text while its child is mounted.
    pub fn footer_content(&self) -> DynSlotHandle {
        self.footer_content.handle()
    }

    fn update_footer_visibility(&mut self) {
        self.has_native_footer = self.footer_content.child_id().is_some();
        let text_visible = self.has_text_footer && !self.has_native_footer;
        self.footer
            .display(if text_visible {
                Display::Flex
            } else {
                Display::None
            })
            .visible(text_visible);
        self.footer_content
            .display(if self.has_native_footer {
                Display::Flex
            } else {
                Display::None
            })
            .visible(self.has_native_footer);
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &CalendarState,
        props: CalendarProps,
        events: CalendarEvents,
    ) -> gfx_ui::errors::Result<()> {
        let model = self.model.as_ref().unwrap();
        model.validate(ctx)?;
        let config = model.configure(state, props, events, &self.bindings)?;
        let b = &self.bindings;
        let motion = if config.props.animate {
            let id = self.root.id();
            let motion = self
                .motion
                .get_or_insert_with(|| MonthMotion::new(ctx, id))
                .clone();
            let target = motion.clone();
            b.watch(&theme.motion, move |policy| target.set_policy(policy));
            Some(motion)
        } else {
            None
        };
        model.set_motion(motion.clone());
        self.data.as_ref().unwrap().0.bind(
            ctx,
            &State::new(Attributes::default().with("slot", "calendar")),
        )?;
        self.body.drop_events(ctx)?;

        let tokens = theme.tokens.clone();
        let embedded = self.embedded.clone();
        let style = theme.style.clone();
        self.root
            .calendar_surface_mut()
            .width(Dimension::max_content())
            .flex_direction(flex_column())
            .align_items(align_stretch())
            .flex_shrink(0.)
            .pad(&b.cell([style.dependency()], move || {
                LengthPercentage::length(if style.get_val() == Style::Nova {
                    8.
                } else {
                    12.
                })
            }))
            .color(
                b.value([tokens.dependency(), embedded.dependency()], move || {
                    Brush::Solid(if embedded.get_val() {
                        Color::TRANSPARENT
                    } else {
                        tokens.get_val().background
                    })
                }),
            );
        if let Some(name) = &config.props.accessible_name {
            self.root
                .semantic_role(SemanticRole::Group)
                .accessible_name(name.clone());
            self.has_configured_name = true;
        } else if self.has_configured_name {
            self.root.semantics_handle().set_role(SemanticRole::Generic);
            self.root.semantics_handle().clear_name();
            self.has_configured_name = false;
        }
        self.body.width(Dimension::max_content());
        let horizontal = row(config.props.direction);
        let wide = self.wide.clone();
        self.months
            .position(relative())
            .width(Dimension::max_content())
            .gap(px(16.))
            .align_items(align_start())
            .flex_direction(&b.cell([wide.dependency()], move || {
                if wide.get_val() {
                    horizontal
                } else {
                    FlexDirection::Column
                }
            }));
        config.props.style_layout(
            super::CalendarLayoutPart::Months,
            self.months.surface_mut(),
            ctx,
        )?;
        let show_before = config.props.nav_layout == CalendarNavigationLayout::BeforeCaption
            && !config.props.hide_navigation;
        position_nav_overlay(self.before.root.as_mut(), show_before);
        if show_before {
            self.before.configure(ctx, b, theme, model, &config)?;
        }
        let host = self.months.handle();
        let mut batch = host.batch();
        batch.clear().map_err(anyhow::Error::new)?;
        for (index, month) in config.months.iter().enumerate() {
            let view = Rc::new(MonthView {
                index,
                month: month.clone(),
                config: config.clone(),
                calendar: model.context(),
                theme: theme.clone(),
                motion: motion.clone(),
                frozen_selection: None,
            });
            if let Some(template) = &config.props.month_template {
                template.install(&mut batch, view)?;
            } else {
                batch
                    .push_with::<MonthWidget, _>(move |month, ctx| month.configure(ctx, &view))
                    .map_err(anyhow::Error::new)?;
            }
        }
        host.submit(batch).map_err(anyhow::Error::new)?;
        let t = theme.tokens.clone();
        let footer = config.props.footer.as_deref();
        let footer_text = footer.unwrap_or_default();
        self.footer
            .semantic_role(SemanticRole::Status)
            .automation_id("calendar-footer")
            .accessible_name(footer_text)
            .text(footer_text.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.)
            .line_height(20.)
            .color(b.value([t.dependency()], move || {
                Brush::Solid(t.get_val().foreground)
            }));
        self.has_text_footer = footer.is_some();
        self.update_footer_visibility();
        Ok(())
    }
}

#[component(hierarchy:root {previous next})]
pub(super) struct Nav {
    #[child]
    root: Rect,
    #[child]
    previous: Button,
    #[child]
    next: Button,
}

impl Nav {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        bindings: &Bindings,
        theme: &Theme,
        model: &Model,
        config: &Config,
    ) -> gfx_ui::errors::Result<()> {
        use gfx_ui::interaction::PointerEvents;
        self.root
            .width(pct(100.))
            .flex_direction(row(config.props.direction))
            .align_items(align_center())
            .justify_content(gfx_ui::lib::taffy::JustifyContent::SPACE_BETWEEN)
            .gap(px(4.))
            .semantic_role(SemanticRole::Navigation)
            .accessible_name(config.props.locale.control_label(CalendarLabel::Navigation));
        configure_nav(
            &mut self.previous,
            ctx,
            bindings,
            theme,
            model,
            config,
            false,
        )?;
        configure_nav(&mut self.next, ctx, bindings, theme, model, config, true)?;
        // The gap between the buttons passes pointer input to the caption controls.
        self.root.set_pointer_events(PointerEvents::None);
        self.previous.root.set_pointer_events(PointerEvents::Auto);
        self.next.root.set_pointer_events(PointerEvents::Auto);
        config
            .props
            .style_layout(super::CalendarLayoutPart::Navigation, &mut self.root, ctx)?;
        Ok(())
    }
}

pub(super) fn position_nav_overlay(root: &mut impl StyleExt, visible: bool) {
    root.position(absolute())
        .inset_top(px(0.))
        .inset_left(px(0.))
        .inset_right(px(0.))
        .display(if visible {
            Display::Flex
        } else {
            Display::None
        })
        .visible(visible)
        .set_pointer_events(gfx_ui::interaction::PointerEvents::None);
}

pub(super) fn configure_nav(
    button: &mut Box<Button>,
    ctx: &mut BuildContext,
    b: &Bindings,
    theme: &Theme,
    model: &Model,
    config: &Config,
    next: bool,
) -> gfx_ui::errors::Result<()> {
    let nav = model.0.navigation.clone();
    let n = nav.clone();
    let disabled = b.cell([nav.dependency()], move || {
        let n = n.get_val();
        if next {
            n.next.is_none()
        } else {
            n.previous.is_none()
        }
    });
    let locale = config.props.locale.clone();
    let dependencies = [nav.dependency()];
    let label = b.value(dependencies, move || {
        let targets = nav.get_val();
        let label = if next {
            locale.next_month_label(targets.next)
        } else {
            locale.previous_month_label(targets.previous)
        };
        if label.trim().is_empty() {
            locale.control_label(if next {
                CalendarLabel::Next
            } else {
                CalendarLabel::Previous
            })
        } else {
            label
        }
    });
    let calendar = model.context();
    let generation = config.generation;
    let points_right = next != (config.props.direction == Direction::Rtl);
    let custom_icon = if points_right {
        &config.props.chevrons.right
    } else {
        &config.props.chevrons.left
    };
    button.configure(
        ctx,
        theme,
        ButtonProps {
            accessible_name: Some(label.get().as_str()),
            variant: config.props.button_variant,
            size: ButtonSize::IconSm,
            disabled: Some(disabled.as_state()),
            leading_icon: Some(if points_right { RIGHT } else { LEFT }),
            ..Default::default()
        },
        ButtonEvents::new(move |_| {
            let model = calendar.model()?;
            if model.matches_generation(generation) {
                model.step(next)?;
            }
            Ok(())
        }),
    )?;
    if let Some(document) = custom_icon {
        button.leading.document(document.clone());
    }
    button
        .root
        .automation_id(if next { "next" } else { "previous" })
        // Icon-only Button setup validates an initial name before this live binding is attached.
        .accessible_name(&label);
    let t = theme.tokens.clone();
    let style = theme.style.clone();
    let radius = b.cell([style.dependency(), t.dependency()], move || {
        BorderRadius::all(
            t.get_val().radius
                * if style.get_val() == Style::Nova {
                    1.
                } else {
                    0.8
                },
        )
    });
    button.surface.pad(px(0.)).border_radius(&radius);
    let r = radius.clone();
    button
        .ring
        .border_radius(&b.cell([r.dependency()], move || {
            crate::button_group::ring_radius(r.get_val())
        }));
    config.props.style_layout(
        if next {
            super::CalendarLayoutPart::Next
        } else {
            super::CalendarLayoutPart::Previous
        },
        &mut button.surface,
        ctx,
    )?;
    Ok(())
}

pub(super) fn row(direction: Direction) -> FlexDirection {
    if direction == Direction::Rtl {
        FlexDirection::RowReverse
    } else {
        FlexDirection::Row
    }
}

#[cfg(test)]
mod popover_background_tests {
    use super::*;
    use crate::{
        calendar::{CalendarDate, CalendarState},
        hover_card::{HoverCardContent, HoverCardContentProps},
        popover::{AnchorRect, PopoverContent, PopoverContentProps},
        test_frames::idle,
    };
    use gfx_ui::{elements::Rect, testing::with_build_context};

    #[component(hierarchy:root {direct nested})]
    struct Calendars {
        #[child]
        root: Rect,
        #[child]
        direct: Calendar,
        #[child]
        nested: HoverCardContent<Calendar>,
    }

    #[test]
    fn popover_calendar_background_follows_only_its_physical_source_ancestors() {
        with_build_context(|ctx| {
            let theme = Theme::default();
            let state = CalendarState::new("2025-10-15".parse::<CalendarDate>().unwrap());
            let anchor = StateCell::new(Some(AnchorRect {
                x: 100.,
                y: 60.,
                width: 40.,
                height: 30.,
            }));
            let outside = StateCell::new(Some(AnchorRect {
                x: 520.,
                y: 160.,
                width: 40.,
                height: 30.,
            }));
            let mut popup = PopoverContent::<Calendars>::build(ctx).unwrap();
            popup
                .configure(ctx, &theme, PopoverContentProps::new(&anchor))
                .unwrap();
            let body = popup.body_mut();
            body.direct
                .configure(
                    ctx,
                    &theme,
                    &state,
                    CalendarProps::default(),
                    CalendarEvents::default(),
                )
                .unwrap();
            body.nested
                .configure(ctx, &theme, HoverCardContentProps::new(&outside))
                .unwrap();
            body.nested
                .body_mut()
                .configure(
                    ctx,
                    &theme,
                    &state,
                    CalendarProps::default(),
                    CalendarEvents::default(),
                )
                .unwrap();

            let alias = Provider::new(ctx, popup.inner.popup.as_ref()).unwrap();
            let attributes = State::new(Attributes::default());
            alias.bind(ctx, &attributes).unwrap();
            let mut embedded = Vec::new();
            for value in [
                Attributes::default(),
                Attributes::default().with("slot", "popover-content"),
                Attributes::default().with("slot", "custom"),
            ] {
                attributes.set(value);
                idle(popup.as_mut(), ctx, (880., 640.)).unwrap();
                let body = popup.body_mut();
                embedded.push((
                    body.direct.embedded.get_val(),
                    body.nested.body_mut().embedded.get_val(),
                ));
            }
            assert_eq!(embedded, [(true, false), (true, false), (false, false)]);
        });
    }
}
