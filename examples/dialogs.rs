//! Real native Root/Trigger/Close acceptance, using a complete statically authored form per mount.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    dialog::*,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::{State, StateCell},
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
#[path = "dialogs/scenario.rs"]
mod scenario;
#[path = "dialogs/scroll.rs"]
mod scroll;
use scenario::Case;

#[component(hierarchy:root {title description})]
struct Heading {
    #[child]
    root: Rect,
    #[child]
    title: DialogTitle,
    #[child]
    description: DialogDescription,
}
impl Heading {
    fn configure(
        &mut self,
        ctx: &BuildContext,
        theme: &Theme,
        dialog: &DialogContext,
        nested: bool,
    ) -> anyhow::Result<()> {
        self.title.configure_in(
            ctx,
            theme,
            if nested {
                "Nested dialog"
            } else {
                "Edit profile"
            },
            dialog,
        )?;
        self.description.configure_in(
            ctx,
            theme,
            if nested {
                "Only the top dialog is active."
            } else {
                "Make changes to your profile. Save when you are finished."
            },
            dialog,
        )?;
        if !nested {
            self.title.automation_id("title");
            self.description.automation_id("description");
        }
        Ok(())
    }
}
#[component(hierarchy:root {close})]
struct NestedActions {
    #[child]
    root: Rect,
    #[child]
    close: DialogClose<Button>,
}
impl DialogFooterBody for NestedActions {}
#[component(hierarchy:root {header footer})]
struct NestedForm {
    #[child]
    root: Rect,
    #[child]
    header: DialogHeader<Heading>,
    #[child]
    footer: DialogFooter<NestedActions>,
}
impl NestedForm {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        dialog: &DialogContext,
    ) -> gfx_ui::errors::Result<()> {
        let theme = dialog.theme()?;
        dialog
            .popup_semantics()
            .unwrap()
            .set_automation_id("nested-content".to_owned());
        self.header.configure();
        self.header.root.configure(ctx, &theme, dialog, true)?;
        self.footer.configure(
            ctx,
            &theme,
            DialogFooterProps::default(),
            dialog.close_events(),
        )?;
        self.footer.body.close.configure(
            ctx,
            &theme,
            dialog,
            ButtonProps {
                label: "Close nested",
                ..Default::default()
            },
            DialogActionEvents::default(),
        )?;
        self.footer.body.close.automation_id("nested-close");
        Ok(())
    }
}
#[component(hierarchy:root {label input trigger nested})]
struct Fields {
    #[child]
    root: Rect,
    #[child]
    label: Text,
    #[child]
    input: Input,
    #[child]
    trigger: DialogTrigger<Button>,
    #[child]
    nested: Dialog,
}
impl Fields {
    fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) -> gfx_ui::errors::Result<()> {
        self.root
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(px(12.0));
        self.label
            .text("Name".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(theme.tokens.get_val().foreground);
        self.input.configure(
            ctx,
            theme,
            &InputState::new("Ada Lovelace"),
            InputProps {
                accessible_name: "Name",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.input.automation_id("name");
        self.nested.configure::<NestedForm, _>(
            ctx,
            theme,
            &DialogState::new(false),
            DialogProps {
                show_close_button: false,
                ..Default::default()
            },
            DialogEvents::default(),
            |form, ctx, dialog| form.configure(ctx, dialog),
        )?;
        self.trigger.configure(
            ctx,
            theme,
            &self.nested.context(),
            ButtonProps {
                label: "Open nested dialog",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            None,
            DialogActionEvents::default(),
        )?;
        self.trigger
            .width(pct(100.0))
            .automation_id("nested-trigger");
        Ok(())
    }
}
#[component(hierarchy:root {cancel save})]
struct Actions {
    #[child]
    root: Rect,
    #[child]
    cancel: DialogClose<Button>,
    #[child]
    save: Button,
}
impl DialogFooterBody for Actions {}
#[component(hierarchy:root {header fields scroll footer log document_log})]
struct ProfileForm {
    #[child]
    root: Rect,
    #[child]
    header: DialogHeader<Heading>,
    #[child]
    fields: Fields,
    #[child]
    scroll: scroll::PopupViewport,
    #[child]
    footer: DialogFooter<Actions>,
    #[child]
    log: Text,
    #[child]
    document_log: Text,
}
impl ProfileForm {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        dialog: &DialogContext,
        log: &State<String>,
        case: Case,
        outside: gfx_ui::ids::ElementId,
        document: &scroll::Probe,
    ) -> gfx_ui::errors::Result<()> {
        let theme = dialog.theme()?;
        dialog
            .popup_semantics()
            .unwrap()
            .set_automation_id("content".to_owned());
        self.header.configure();
        self.header.automation_id("header");
        self.header.root.configure(ctx, &theme, dialog, false)?;
        self.fields.configure(ctx, &theme)?;
        self.scroll.configure(ctx, &theme);
        self.footer.configure(
            ctx,
            &theme,
            DialogFooterProps {
                show_close_button: case == Case::FooterClose,
                ..Default::default()
            },
            dialog.close_events(),
        )?;
        self.footer.automation_id("footer");
        self.footer.body.cancel.configure(
            ctx,
            &theme,
            dialog,
            ButtonProps {
                label: "Cancel",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            DialogActionEvents::default(),
        )?;
        self.footer.body.cancel.automation_id("cancel");
        self.footer.body.save.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Save changes",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.footer.body.save.automation_id("save");
        let context = dialog.clone();
        ctx.register_command(
            self.id(),
            &gfx_ui::command::Command::new("dialog.unmount", "Unmount dialog", move |_| {
                context.unmount()
            }),
        )?;
        ctx.register_command(
            self.id(),
            &gfx_ui::command::Command::new("dialog.focus-outside", "Focus outside", move |e| {
                anyhow::ensure!(
                    e.request_focus(outside),
                    "outside target must remain focusable"
                );
                Ok(())
            }),
        )?;
        let context = dialog.clone();
        ctx.register_command(
            self.id(),
            &gfx_ui::command::Command::new("dialog.focus-trigger", "Focus trigger", move |e| {
                let target = context.state()?.trigger.get_val().unwrap();
                anyhow::ensure!(e.request_focus(target), "trigger must remain focusable");
                Ok(())
            }),
        )?;
        if scroll::enabled() {
            for (command, mode) in [
                ("dialog.mode-modal", DialogModal::Modal),
                ("dialog.mode-nonmodal", DialogModal::NonModal),
                ("dialog.mode-trap", DialogModal::TrapFocus),
            ] {
                let source = dialog.state()?.modal;
                ctx.register_command(
                    self.id(),
                    &gfx_ui::command::Command::new(command, "Set dialog mode", move |_| {
                        source.set(mode);
                        Ok(())
                    }),
                )?;
            }
        }
        let disabled = dialog.state()?.disable_pointer_dismissal;
        ctx.register_command(
            self.id(),
            &gfx_ui::command::Command::new(
                "dialog.enable-focus-out",
                "Enable outside dismissal",
                move |_| {
                    disabled.set(false);
                    Ok(())
                },
            ),
        )?;
        // Native equivalent of the reference's hidden output: metadata-only, outside layout/paint.
        self.log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("inside-log")
            .semantic_value(log);
        self.document_log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .visible(scroll::enabled())
            .automation_id("inside-document-offset")
            .semantic_value(&document.value);
        Ok(())
    }
}
fn append(log: &State<String>, value: &str) {
    let old = log.get_ref().clone();
    log.set(format!("{old}{value};"));
}
fn reason(reason: DialogChangeReason) -> &'static str {
    match reason {
        DialogChangeReason::TriggerPress => "trigger-press",
        DialogChangeReason::TriggerHover => "trigger-hover",
        DialogChangeReason::TriggerFocus => "trigger-focus",
        DialogChangeReason::Disabled => "disabled",
        DialogChangeReason::EscapeKey => "escape-key",
        DialogChangeReason::ClosePress => "close-press",
        DialogChangeReason::Swipe => "swipe",
        DialogChangeReason::OutsidePress => "outside-press",
        DialogChangeReason::FocusOut => "focus-out",
        DialogChangeReason::ImperativeAction => "imperative-action",
        DialogChangeReason::ListNavigation => "list-navigation",
        DialogChangeReason::SiblingOpen => "sibling-open",
        DialogChangeReason::CancelOpen => "cancel-open",
        DialogChangeReason::ItemPress => "item-press",
        DialogChangeReason::None => "none",
    }
}
#[component(hierarchy:root {page {heading actions {outside trigger imperative} background {copy} dialog} log document_log},initialize:initialize)]
struct Scene {
    #[child]
    #[clip]
    root: Rect,
    #[child]
    #[view_transform]
    page: Rect,
    #[child]
    document_log: Text,
    #[default(scroll::document())]
    document: scroll::Probe,
    #[child]
    heading: Text,
    #[child]
    actions: Rect,
    #[child]
    outside: Button,
    #[child]
    trigger: DialogTrigger<Button>,
    #[child]
    imperative: DialogButton,
    #[child]
    background: Rect,
    #[child]
    copy: Text,
    #[child]
    dialog: Dialog,
    #[child]
    log: Text,
    #[default(State::new(String::new()))]
    events: State<String>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        let tokens = theme.tokens.get_val();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(tokens.background)
            .overflow_x(gfx_ui::lib::taffy::Overflow::Clip)
            .overflow_y(gfx_ui::lib::taffy::Overflow::Clip);
        self.page
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_shrink(0.0)
            .translate(&self.document.transform)
            .pad(px(32.0))
            .gap(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start());
        if scroll::enabled() {
            self.page.height(px(1600.0));
            self.document.bind(&mut self.root, ctx);
        }
        self.document_log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .visible(scroll::enabled())
            .automation_id("document-offset")
            .semantic_value(&self.document.value);
        self.heading
            .text("Native component acceptance".to_owned())
            .family(FONT_FAMILY)
            .font_size(24.0)
            .line_height(32.0)
            .weight(TextWeight::SEMIBOLD)
            .color(tokens.foreground);
        self.actions
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(12.0));
        self.outside.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Outside action",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.outside.automation_id("outside");
        self.background
            .width(px(760.0))
            .height(px(240.0))
            .pad(px(24.0))
            .color(tokens.muted)
            .border_widths(gfx_ui::props::BorderWidths::all(1.0))
            .border_color(tokens.border)
            .border_radius(gfx_ui::props::BorderRadius::all(14.0));
        self.copy.text("Background text and structure remain visible behind the modal overlay.\nDialogs must isolate focus and pointer input without reparenting their native owners.".to_owned()).family(FONT_FAMILY).font_size(16.0).line_height(24.0).color(tokens.foreground);
        let case = Case::from_env()?;
        let held = case == Case::Held;
        let log = self.events.clone();
        let complete = log.clone();
        let body_log = log.clone();
        let final_log = log.clone();
        let outside = self.outside.id();
        let save = StateCell::new(None);
        let initial_target = save.clone();
        let initial_focus = if case == Case::NoInitial {
            DialogFocus::None
        } else if case == Case::InitialTarget {
            DialogFocus::Resolve(std::rc::Rc::new(move |_| {
                initial_target
                    .get_val()
                    .map_or(DialogFocusTarget::None, DialogFocusTarget::Target)
            }))
        } else {
            DialogFocus::Auto
        };
        let final_focus = if case == Case::NoFinal {
            DialogFocus::None
        } else if case == Case::FinalTarget {
            DialogFocus::Target(outside)
        } else if held {
            DialogFocus::Resolve(std::rc::Rc::new(move |_| {
                append(&final_log, "final-focus");
                DialogFocusTarget::Auto
            }))
        } else {
            DialogFocus::Auto
        };
        let state = if case == Case::Controlled {
            DialogState::controlled(StateCell::new(false))
        } else {
            DialogState::new(false)
        };
        state.modal.set(case.modal());
        state.disable_pointer_dismissal.set(case.no_outside());
        let reentrant_open = state.open.clone();
        let document = self.document.clone();
        self.dialog.configure::<ProfileForm, _>(
            ctx,
            &theme,
            &state,
            DialogProps {
                initial_focus,
                final_focus,
                show_close_button: case != Case::NoClose,
            },
            DialogEvents {
                on_open_change: Some(std::rc::Rc::new(move |open, e| {
                    if held && !open {
                        e.prevent_unmount_on_close();
                    }
                    if matches!(case, Case::Veto | Case::NonModalVetoFocusOut) && !open {
                        e.cancel();
                    }
                    if case == Case::Reentrant {
                        reentrant_open.set(false);
                    }
                    append(
                        &log,
                        &format!(
                            "{}:{}",
                            if open { "open" } else { "close" },
                            reason(e.reason)
                        ),
                    );
                    Ok(())
                })),
                on_open_change_complete: Some(std::rc::Rc::new(move |open| {
                    append(&complete, &format!("complete:{open}"));
                    Ok(())
                })),
            },
            move |form, ctx, dialog| {
                form.configure(ctx, dialog, &body_log, case, outside, &document)?;
                save.set(Some(form.footer.body.save.id()));
                Ok(())
            },
        )?;
        if scroll::enabled() {
            // The page is deliberately a scroll observer. A window portal must bypass this
            // covered logical parent for both device and semantic input while it is mounted.
            let dialog = self.dialog.context();
            self.page.on_wheel(ctx, move |_| {
                anyhow::ensure!(
                    dialog.popup_id().is_none(),
                    "portal leaked Wheel to its logical parent"
                );
                Ok(())
            });
            let dialog = self.dialog.context();
            self.page.on_scroll_by(ctx, move |_| {
                anyhow::ensure!(
                    dialog.popup_id().is_none(),
                    "portal leaked ScrollBy to its logical parent"
                );
                Ok(())
            });
        }
        self.trigger.configure(
            ctx,
            &theme,
            &self.dialog.context(),
            ButtonProps {
                label: "Edit profile",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            None,
            DialogActionEvents::default(),
        )?;
        self.trigger.automation_id("trigger");
        let context = self.dialog.context();
        self.imperative.configure_action(
            ctx,
            &theme,
            DialogButtonProps {
                label: "Imperative close",
                ..Default::default()
            },
            DialogActionState {
                disabled: &Default::default(),
                expanded: None,
                has_popup: false,
            },
            ButtonEvents::new(move |_| {
                if held {
                    context.unmount()?;
                } else {
                    context.close()?;
                }
                Ok(())
            }),
        )?;
        self.imperative.automation_id("imperative-close");
        self.log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("outside-log")
            .semantic_value(&self.events);
        Ok(())
    }
}
impl WidgetInit for Scene {
    type Args<'a> = ();
}
#[app(hierarchy:window,args:())]
struct DialogApp {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let width = if std::env::var_os("SHADCN_NARROW").is_some() {
        480
    } else {
        960
    };
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        "vega"
    } else {
        "nova"
    };
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        "dark"
    } else {
        "light"
    };
    let case = Case::from_env()?;
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Dialog".into(),
        width,
        height: 720,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            if scroll::enabled() {
                scroll::scenario(case)
            } else {
                scenario::build(width, style, mode, case)
            },
        );
    }
    AppRunner::new(DialogApp { window }).run(())
}
