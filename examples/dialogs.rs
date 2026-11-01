//! Real native Root/Trigger/Close acceptance, using a complete statically authored form per mount.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    dialog::*,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, ModifiersState, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::State,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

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
#[component(hierarchy:root {header fields footer log})]
struct ProfileForm {
    #[child]
    root: Rect,
    #[child]
    header: DialogHeader<Heading>,
    #[child]
    fields: Fields,
    #[child]
    footer: DialogFooter<Actions>,
    #[child]
    log: Text,
}
impl ProfileForm {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        dialog: &DialogContext,
        log: &State<String>,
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
        self.footer.configure(
            ctx,
            &theme,
            DialogFooterProps::default(),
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
        // Native equivalent of the reference's hidden output: metadata-only, outside layout/paint.
        self.log
            .position(absolute())
            .width(px(0.0))
            .height(px(0.0))
            .automation_id("inside-log")
            .semantic_value(log);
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
        DialogChangeReason::EscapeKey => "escape-key",
        DialogChangeReason::ClosePress => "close-press",
        DialogChangeReason::OutsidePress => "outside-press",
        DialogChangeReason::FocusOut => "focus-out",
        DialogChangeReason::ImperativeAction => "imperative-action",
        DialogChangeReason::None => "none",
    }
}
#[component(hierarchy:root {heading actions {outside trigger imperative} background {copy} dialog log},initialize:initialize)]
struct Scene {
    #[child]
    root: Rect,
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
            .pad(px(32.0))
            .gap(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start());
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
        let held = std::env::var("SHADCN_DIALOG_KIND").as_deref() == Ok("held");
        let log = self.events.clone();
        let complete = log.clone();
        let body_log = log.clone();
        let final_log = log.clone();
        let final_focus = if held {
            DialogFocus::Resolve(std::rc::Rc::new(move |_| {
                append(&final_log, "final-focus");
                DialogFocusTarget::Auto
            }))
        } else {
            DialogFocus::Auto
        };
        self.dialog.configure::<ProfileForm, _>(
            ctx,
            &theme,
            &DialogState::new(false),
            DialogProps {
                final_focus,
                ..Default::default()
            },
            DialogEvents {
                on_open_change: Some(std::rc::Rc::new(move |open, e| {
                    if held && !open {
                        e.prevent_unmount_on_close();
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
            move |form, ctx, dialog| form.configure(ctx, dialog, &body_log),
        )?;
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
        let unmount = self.dialog.context();
        ctx.register_command(
            self.id(),
            &gfx_ui::command::Command::new("dialog.unmount", "Unmount dialog", move |_| {
                unmount.unmount()
            }),
        )?;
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
    let held = std::env::var("SHADCN_DIALOG_KIND").as_deref() == Ok("held");
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Dialog".into(),
        width,
        height: 720,
        pixel_align: false,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(1, gfx_ui::automation::AutomationScenario::new("native-dialogs")
            .step("real Root factory, default focus, nested Escape, restoration and fresh form state", move |ui| async move {
                ui.wait_for_id("trigger").visible().await?;
                ui.find_by_id("trigger").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::Enter)).await?;
                ui.wait_for_id("name").focused(true).await?;
                let mut expected = "open:trigger-press;complete:true;".to_owned();
                ui.wait_for_id("inside-log").value(expected.clone()).await?;
                gfx_ui::lib::tokio::time::sleep(Duration::from_millis(160)).await;
                ui.move_mouse((width as f32 - 10.0, 710.0)).await?; ui.render_frame().await?;
                let snapshot = ui.semantics_snapshot().await?;
                let first_input = snapshot.unique_node_by_automation_id("name").unwrap().id;
                let ids = ["content","header","title","description","name","nested-trigger","footer","cancel","save"];
                let nodes = snapshot.nodes.iter().filter_map(|n| n.automation_id.as_ref().filter(|id| ids.contains(&id.as_str())).map(|id| {
                    let b=n.bounds;serde_json::json!({"id":id,"x":b.x,"y":b.y,"width":b.width,"height":b.height,"heading_level":n.heading_level})
                })).collect::<Vec<_>>();
                assert_eq!(nodes.len(),9);
                let suffix = if width < 640 { "-narrow" } else { "" };
                ui.screenshot_full().await?.save(format!("artifacts/native-dialogs-{style}-{mode}{suffix}.png"))?;
                std::fs::write(format!("artifacts/native-dialogs-{style}-{mode}{suffix}.json"),serde_json::to_string_pretty(&nodes)?)?;
                if held {
                    ui.press_key(Key::Named(NamedKey::Escape)).await?;
                    gfx_ui::lib::tokio::time::sleep(Duration::from_millis(160)).await;
                    ui.render_frame().await?;
                    expected.push_str("close:escape-key;");
                    ui.wait_for_id("outside-log").value(expected.clone()).await?;
                    ui.wait_for_id("name").focused(true).await?;
                    assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_some());
                    // The reference invokes actionsRef without sending a pointer through its scrim.
                    ui.invoke_command("dialog.unmount").await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    expected.push_str("final-focus;complete:false;");
                    ui.wait_for_id("outside-log").value(expected).await?;
                    assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("content").is_none());
                    return Ok(());
                }
                for _ in 0..5 { ui.press_key(Key::Named(NamedKey::Tab)).await?; }
                ui.wait_for_id("name").focused(true).await?;
                ui.find_by_id("nested-trigger").await?.click().await?;
                ui.wait_for_id("nested-close").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Escape)).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.wait_for_id("nested-trigger").focused(true).await?;
                let snapshot=ui.semantics_snapshot().await?;
                assert!(snapshot.unique_node_by_automation_id("nested-content").is_none());
                assert!(snapshot.unique_node_by_automation_id("content").is_some());
                ui.press_key(Key::Named(NamedKey::Escape)).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.wait_for_id("trigger").focused(true).await?;
                expected.push_str("close:escape-key;complete:false;");
                ui.wait_for_id("outside-log").value(expected.clone()).await?;
                assert!(ui.semantics_snapshot().await?.unique_node_by_automation_id("name").is_none());
                ui.find_by_id("trigger").await?.click().await?;
                ui.wait_for_id("name").focused(true).await?;
                expected.push_str("open:trigger-press;complete:true;");
                ui.wait_for_id("inside-log").value(expected.clone()).await?;
                ui.wait_for_id("name").value("Ada Lovelace").await?;
                let reopened = ui.semantics_snapshot().await?.unique_node_by_automation_id("name").unwrap().id;
                assert_ne!(first_input, reopened, "default closing must unmount, not cache a hidden form");
                ui.set_modifiers(ModifiersState::CONTROL).await?; ui.press_key(Key::Character("a".to_owned())).await?;
                ui.set_modifiers(ModifiersState::empty()).await?; ui.type_text("Grace Hopper").await?;
                ui.wait_for_id("name").value("Grace Hopper").await?;
                ui.find_by_id("cancel").await?.click().await?; ui.wait_until_idle(Duration::from_secs(2)).await?;
                expected.push_str("close:close-press;complete:false;");
                ui.wait_for_id("outside-log").value(expected.clone()).await?;
                ui.find_by_id("trigger").await?.click().await?; ui.wait_for_id("name").value("Ada Lovelace").await?;
                ui.wait_for_id("name").focused(true).await?;
                expected.push_str("open:trigger-press;complete:true;");
                ui.wait_for_id("inside-log").value(expected.clone()).await?;
                ui.press_key(Key::Named(NamedKey::Escape)).await?; ui.wait_until_idle(Duration::from_secs(2)).await?;
                expected.push_str("close:escape-key;complete:false;");
                ui.wait_for_id("outside-log").value(expected.clone()).await?;
                ui.find_by_id("trigger").await?.click().await?;
                ui.wait_for_id("name").focused(true).await?;
                expected.push_str("open:trigger-press;complete:true;");
                ui.wait_for_id("inside-log").value(expected.clone()).await?;
                ui.click((10.0, 10.0), gfx_ui::input::MouseButton::Left).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                expected.push_str("close:outside-press;complete:false;");
                ui.wait_for_id("outside-log").value(expected.clone()).await?;
                ui.wait_for_id("trigger").focused(true).await?;
                std::fs::write(format!("artifacts/native-dialogs-{style}-{mode}{suffix}-events.txt"), expected)?;
                Ok(())
            }));
    }
    AppRunner::new(DialogApp { window }).run(())
}
