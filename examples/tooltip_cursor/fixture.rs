use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{ElementState, Key, NamedKey},
        interaction::WindowKeyEvent,
        layout::StyleExt,
        macros::component,
        prelude::*,
        props::BorderRadius,
        var::StateCell,
    },
    style::Style,
    theme::{Mode, Theme},
    tooltip::*,
};
use std::time::Duration;
pub fn axis() -> TooltipCursorAxis {
    match std::env::var("SHADCN_AXIS").as_deref() {
        Ok("x") => TooltipCursorAxis::X,
        Ok("y") => TooltipCursorAxis::Y,
        Ok("both") => TooltipCursorAxis::Both,
        _ => TooltipCursorAxis::None,
    }
}
#[component(hierarchy:root {trigger outside tooltip},initialize:initialize)]
pub struct Scene {
    #[child]
    root: Rect,
    #[child]
    trigger: TooltipTrigger,
    #[child]
    outside: TooltipButton,
    #[child]
    tooltip: Tooltip,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.provide_text_style(ctx, self.id())?;
        self.root
            .width(px(760.))
            .height(px(580.))
            .color(theme.tokens.get_val().background);
        let tracking = StateCell::new(axis());
        self.tooltip.configure::<Text, _>(
            ctx,
            &theme,
            &TooltipState::default(),
            TooltipProps {
                track_cursor_axis_source: Some(&tracking),
                ..Default::default()
            },
            TooltipEvents::default(),
            |content, _, _| {
                content.inner.popup.automation_id("popup");
                content
                    .body_mut()
                    .text("Retained cursor content".to_owned())
                    .automation_id("caption");
                Ok(())
            },
        )?;
        self.trigger.configure(
            ctx,
            &theme,
            &self.tooltip.context(),
            TooltipTriggerProps {
                options: TooltipTriggerOptions {
                    delay: Some(Duration::ZERO),
                    close_delay: Some(Duration::from_millis(250)),
                    ..Default::default()
                },
                ..TooltipTriggerProps::new(TooltipButtonProps {
                    label: "Cursor target",
                    ..Default::default()
                })
            },
            TooltipActionEvents::default(),
        )?;
        let left = StateCell::new(gfx_ui::lib::taffy::LengthPercentageAuto::length(140.));
        let top = StateCell::new(gfx_ui::lib::taffy::LengthPercentageAuto::length(180.));
        self.trigger
            .position(absolute())
            .inset_left(&left)
            .inset_top(&top)
            .width(px(220.))
            .height(px(70.))
            .automation_id("trigger");
        let radius = StateCell::new(BorderRadius::all(8.));
        self.trigger.inner.root.border_radius(&radius).color(
            theme
                .tokens
                .map_state(|t| gfx_ui::Brush::Solid(t.secondary)),
        );
        self.outside.configure_action(
            ctx,
            &theme,
            TooltipButtonProps {
                label: "Outside",
                ..Default::default()
            },
            gfx_ui_shadcn::dialog::DialogActionState {
                disabled: &StateCell::new(false),
                expanded: None,
                has_popup: false,
            },
            Default::default(),
        )?;
        self.outside
            .position(absolute())
            .inset_left(px(24.))
            .inset_top(px(420.))
            .automation_id("outside");
        let observer = ctx.keyboard_observer(self.id(), move |event| {
            if let WindowKeyEvent::Input { input, .. } = event
                && input.state == ElementState::Pressed
            {
                match input.logical_key {
                    Key::Named(NamedKey::F6) => gfx_ui::var::batch(|| {
                        left.set(gfx_ui::lib::taffy::LengthPercentageAuto::length(180.));
                        top.set(gfx_ui::lib::taffy::LengthPercentageAuto::length(210.));
                    }),
                    Key::Named(NamedKey::F7) => tracking.set(TooltipCursorAxis::None),
                    Key::Named(NamedKey::F8) => tracking.set(axis()),
                    Key::Named(NamedKey::F9) => radius.set(BorderRadius::all(0.)),
                    Key::Named(NamedKey::F10) => radius.set(BorderRadius::all(3.)),
                    Key::Named(NamedKey::F11) => radius.set(BorderRadius::all(20.)),
                    Key::Named(NamedKey::F12) => radius.set(BorderRadius::all(8.)),
                    _ => {}
                }
            }
            Ok(())
        })?;
        observer.set_enabled(true);
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
}
