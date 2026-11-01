//! Visual acceptance of the native Dialog parts. This scene holds content open; native Root/open-state behavior remains pending.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    dialog::*,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        scene::event_ctx::{FocusScopeOptions, FocusScopeReturnFocus},
        semantics::SemanticRole,
        text::TextWeight,
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;

#[component(hierarchy:root {label input nested})]
struct Fields {
    #[child]
    root: Rect,
    #[child]
    label: Text,
    #[child]
    input: Input,
    #[child]
    nested: Button,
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
        let input = self.input.id();
        self.input.on_mounted(ctx, move |e| {
            e.request_focus(input);
            Ok(())
        });
        self.nested.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Open nested dialog",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.nested
            .width(pct(100.0))
            .automation_id("nested-trigger");
        Ok(())
    }
}
#[component(hierarchy:root {heading actions {outside trigger imperative} background {copy} dialog},initialize:initialize,prepare:prepare)]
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
    trigger: Button,
    #[child]
    imperative: Text,
    #[child]
    background: Rect,
    #[child]
    copy: Text,
    #[child]
    dialog: DialogContent,
    #[default(StateCell::new(false))]
    exit_requested: StateCell<bool>,
}
impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if self.exit_requested.get_val() {
            self.exit_requested.set(false);
            let before = ctx.focused_element();
            assert!(
                ctx.suspend_focus_scope(self.dialog.popup_id(), FocusScopeReturnFocus::Previous)
            );
            assert_eq!(ctx.focused_element(), before);
        }
        Ok(())
    }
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
        self.trigger.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Edit profile",
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.imperative
            .text("Imperative close".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(tokens.foreground);
        self.background
            .width(px(760.0))
            .height(px(240.0))
            .pad(px(24.0))
            .color(tokens.muted)
            .border_widths(gfx_ui::props::BorderWidths::all(1.0))
            .border_color(tokens.border)
            .border_radius(gfx_ui::props::BorderRadius::all(14.0));
        self.copy.text("Background text and structure remain visible behind the modal overlay.\nDialogs must isolate focus and pointer input without reparenting their native owners.".to_owned())
            .family(FONT_FAMILY).font_size(16.0).line_height(24.0).color(tokens.foreground);
        self.dialog.configure(
            ctx,
            &theme,
            DialogContentProps::default(),
            ButtonEvents::default(),
        )?;
        // Explicit SDK acceptance: release isolation during prepare, leaving these static parts
        // mounted/focused. Root's automatic transition/factory-unmount controller remains pending.
        let popup_id = self.dialog.popup_id();
        self.dialog.root.content.popup.on_mounted(ctx, move |e| {
            assert!(e.activate_focus_scope_with_options(popup_id, FocusScopeOptions::default()));
            Ok(())
        });
        let exit = self.exit_requested.clone();
        self.dialog
            .root
            .content
            .popup
            .on_dismiss_requested(ctx, move |e| {
                assert!(e.focused_element().is_some());
                exit.set(true);
                e.request_redraw();
                Ok(())
            });
        self.dialog.root.content.popup.automation_id("content");
        let popup = self.dialog.root.content.popup.semantics_handle();
        let t = theme.clone();
        self.dialog
            .body()
            .push_with::<DialogHeader, _>(move |header, _ctx| {
                header.configure();
                header.automation_id("header");
                let title_theme = t.clone();
                let association = popup.clone();
                header
                    .root
                    .handle()
                    .push_with::<DialogTitle, _>(move |title, _| {
                        title.configure(&title_theme, "Edit profile");
                        title.automation_id("title");
                        association.set_labelled_by([title.id()]);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                let description_theme = t.clone();
                header
                    .root
                    .handle()
                    .push_with::<DialogDescription, _>(move |description, _| {
                        description.configure(
                            &description_theme,
                            "Make changes to your profile. Save when you are finished.",
                        );
                        description.automation_id("description");
                        popup.set_described_by([description.id()]);
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        let t = theme.clone();
        self.dialog
            .body()
            .push_with::<Fields, _>(move |fields, ctx| fields.configure(ctx, &t))
            .map_err(anyhow::Error::from)?;
        self.dialog
            .body()
            .push_with::<DialogFooter, _>(move |footer, ctx| {
                footer.configure(
                    ctx,
                    &theme,
                    DialogFooterProps::default(),
                    ButtonEvents::default(),
                )?;
                footer.automation_id("footer");
                let t = theme.clone();
                footer
                    .body
                    .handle()
                    .push_with::<Button, _>(move |button, ctx| {
                        button.configure(
                            ctx,
                            &t,
                            ButtonProps {
                                label: "Cancel",
                                variant: ButtonVariant::Outline,
                                ..Default::default()
                            },
                            ButtonEvents::default(),
                        )?;
                        button.automation_id("cancel");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                footer
                    .body
                    .handle()
                    .push_with::<Button, _>(move |button, ctx| {
                        button.configure(
                            ctx,
                            &theme,
                            ButtonProps {
                                label: "Save changes",
                                ..Default::default()
                            },
                            ButtonEvents::default(),
                        )?;
                        button.automation_id("save");
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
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
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Dialog parts".into(),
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
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-dialog-parts").step(
                "source anatomy and native portal layout",
                move |ui| async move {
                    ui.wait_for_id("name").focused(true).await?;
                    ui.wait_for_id("save").visible().await?;
                    ui.move_mouse((width as f32 - 10.0, 710.0)).await?;
                    // The focused Input intentionally owns an infinite caret timeline. Global idle
                    // is not a valid wait here; settle its official 150ms finite focus transition
                    // and capture a committed frame while the caret is still in its first phase.
                    gfx_ui::lib::tokio::time::sleep(Duration::from_millis(160)).await;
                    ui.render_frame().await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let popup = snapshot.unique_node_by_automation_id("content").unwrap();
                    assert_eq!(popup.role, SemanticRole::Dialog);
                    let reference: serde_json::Value = serde_json::from_str(include_str!(
                        "../docs/screenshots/browser-dialogs.json"
                    ))?;
                    let reference = reference
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|v| v["style"] == style && v["mode"] == mode)
                        .unwrap();
                    let list = if width < 640 { "narrow" } else { "nodes" };
                    let expected = reference[list]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|v| v["id"] == "content")
                        .unwrap();
                    assert_eq!(
                        popup.bounds.width as f64,
                        expected["width"].as_f64().unwrap()
                    );
                    assert_eq!(
                        popup.bounds.height as f64,
                        expected["height"].as_f64().unwrap()
                    );
                    let suffix = if width < 640 { "-narrow" } else { "" };
                    ui.screenshot_full().await?.save(format!(
                        "artifacts/native-dialog-parts-{style}-{mode}{suffix}.png"
                    ))?;
                    let nodes = snapshot
                        .nodes
                        .iter()
                        .filter_map(|n| {
                            n.automation_id.as_ref().map(|id|{
                    let b=n.bounds;
                    serde_json::json!({"id":id,"x":b.x,"y":b.y,"width":b.width,"height":b.height,
                        "name":n.name,"heading_level":n.heading_level})
                })
                        })
                        .collect::<Vec<_>>();
                    std::fs::write(
                        format!("artifacts/native-dialog-parts-{style}-{mode}{suffix}.json"),
                        serde_json::to_string_pretty(&nodes)?,
                    )?;
                    assert!(snapshot.unique_node_by_automation_id("outside").is_none());
                    let before = snapshot.unique_node_by_automation_id("name").unwrap().id;
                    ui.press_key(Key::Named(NamedKey::Escape)).await?;
                    ui.wait_for_id("outside").visible().await?;
                    ui.wait_for_id("name").focused(true).await?;
                    let exiting = ui.semantics_snapshot().await?;
                    let after = exiting.unique_node_by_automation_id("name").unwrap().id;
                    assert_eq!(before, after);
                    assert!(exiting.unique_node_by_automation_id("content").is_some());
                    std::fs::write(
                        format!("artifacts/native-dialog-exit-{style}-{mode}{suffix}.json"),
                        serde_json::to_string_pretty(&serde_json::json!({
                            "outside_initially_isolated": true,
                            "outside_released": exiting.unique_node_by_automation_id("outside").is_some(),
                            "focus_retained": before == after,
                            "popup_remains_mounted": exiting.unique_node_by_automation_id("content").is_some()
                        }))?,
                    )?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(DialogApp { window }).run(())
}
