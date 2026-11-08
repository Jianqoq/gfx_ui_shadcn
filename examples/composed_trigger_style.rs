//! Application ButtonStyle through real Dialog and Popover render actions.
use gfx_ui_shadcn::{
    button::{Button, ButtonProps, ButtonStyle, ButtonVariant, ButtonVisualState, ControlColors},
    checkable::ChangeDecision,
    dialog::{
        Dialog, DialogActionEvents, DialogEvents, DialogFocus, DialogModal, DialogProps,
        DialogState, DialogTrigger,
    },
    gfx_ui::{
        self, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::{Dependency, StateCell},
    },
    popover::{
        Popover, PopoverEvents, PopoverHoverOptions, PopoverProps, PopoverState, PopoverTrigger,
        PopoverTriggerProps,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::time::Duration;
mod composed_trigger_style {
    pub mod capture;
}

const WIDTH: u32 = 480;

struct TriggerStyle(StateCell<Color>);
impl ButtonStyle for TriggerStyle {
    fn color_dependencies(&self) -> Vec<Dependency> {
        vec![self.0.dependency()]
    }
    fn colors(&self, state: ButtonVisualState, mut base: ControlColors) -> ControlColors {
        // Expansion stays semantic. This application's Ghost trigger has no selected fill.
        if state.variant == ButtonVariant::Ghost {
            base.background = if state.hovered && !state.disabled {
                self.0.get_val()
            } else {
                Color::TRANSPARENT
            };
        }
        if state.pressed && !state.disabled {
            base.background = Color::rgb(110, 40, 200);
        }
        if state.focus_visible {
            base.ring = Color::rgb(0, 142, 88);
        }
        base
    }
}

#[component(hierarchy:root {dialog_trigger popover_trigger dialog popover})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    dialog_trigger: DialogTrigger<Button>,
    #[child]
    popover_trigger: PopoverTrigger<Button>,
    #[child]
    dialog: Dialog,
    #[child]
    popover: Popover,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::default();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(Color::WHITE)
            .automation_id("page");
        self.root.interaction_handle().set_focus_target(true);
        theme.provide_text_style(ctx, self.id())?;
        let state = DialogState::new(false);
        state.modal.set(DialogModal::NonModal);
        self.dialog.configure::<Text, _>(
            ctx,
            &theme,
            &state,
            DialogProps {
                initial_focus: DialogFocus::None,
                ..Default::default()
            },
            DialogEvents::default(),
            |body, _, dialog| {
                body.text("Dialog style keeps native popup behavior".to_owned());
                dialog
                    .popup_semantics()
                    .unwrap()
                    .set_automation_id("dialog-popup".to_owned());
                Ok(())
            },
        )?;
        self.popover.configure::<Text, _>(
            ctx,
            &theme,
            &PopoverState::new(false),
            PopoverProps {
                initial_focus: DialogFocus::None,
                ..Default::default()
            },
            PopoverEvents::default(),
            |content, _, _| {
                content.inner.popup.automation_id("popover-popup");
                content
                    .body_mut()
                    .text("Popover style keeps its live anchor".to_owned());
                Ok(())
            },
        )?;
        let shade = StateCell::new(Color::rgb(37, 99, 235));
        let disabled = StateCell::new(false);
        let cancel = StateCell::new(false);
        let veto = cancel.clone();
        self.dialog_trigger.configure_with_style(
            ctx,
            &theme,
            &self.dialog.context(),
            ButtonProps {
                label: "Dialog",
                variant: ButtonVariant::Ghost,
                disabled: Some(&disabled),
                ..Default::default()
            },
            None,
            DialogActionEvents::new(move |_| {
                Ok(if veto.get_val() {
                    ChangeDecision::Cancel
                } else {
                    ChangeDecision::Accept
                })
            }),
            TriggerStyle(shade.clone()),
        )?;
        let hover = StateCell::new(PopoverHoverOptions {
            enabled: false,
            delay: Duration::ZERO,
            close_delay: Duration::ZERO,
        });
        let veto = cancel.clone();
        self.popover_trigger.configure_with_style(
            ctx,
            &theme,
            &self.popover.context(),
            PopoverTriggerProps {
                hover_source: Some(&hover),
                ..PopoverTriggerProps::new(ButtonProps {
                    label: "Popover",
                    variant: ButtonVariant::Ghost,
                    disabled: Some(&disabled),
                    ..Default::default()
                })
            },
            DialogActionEvents::new(move |_| {
                Ok(if veto.get_val() {
                    ChangeDecision::Cancel
                } else {
                    ChangeDecision::Accept
                })
            }),
            TriggerStyle(shade.clone()),
        )?;
        self.dialog_trigger
            .position(absolute())
            .inset_left(px(32.))
            .inset_top(px(32.))
            .automation_id("dialog-trigger");
        self.popover_trigger
            .position(absolute())
            .inset_left(px(240.))
            .inset_top(px(32.))
            .automation_id("popover-trigger");
        let recolor = Command::new("style.recolor", "Change live hover color", move |_| {
            shade.set(Color::rgb(0, 142, 88));
            Ok(())
        });
        let disable = Command::new("style.disable", "Disable the native actions", move |_| {
            disabled.set(true);
            Ok(())
        });
        let cancel = Command::new("style.cancel", "Toggle action cancellation", move |_| {
            cancel.set(!cancel.get_val());
            Ok(())
        });
        let hover = Command::new("style.hover", "Enable Popover hover", move |_| {
            hover.set(PopoverHoverOptions {
                enabled: true,
                delay: Duration::ZERO,
                close_delay: Duration::ZERO,
            });
            Ok(())
        });
        let owner = self.id();
        self.root.on_mounted(ctx, move |event| {
            let mut ctx = event.build_context()?;
            for command in [&recolor, &disable, &cancel, &hover] {
                ctx.register_command(owner, command)?;
            }
            Ok(())
        });
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Native composed Button styles".into(),
        width: WIDTH,
        height: 360,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("composed-trigger-style").step(
                "Native style and popup input",
                composed_trigger_style::capture::verify,
            ),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
