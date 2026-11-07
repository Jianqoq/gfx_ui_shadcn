//! Real document Copy / Select all using Badge text buffers without per-label focus targets.
use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        clipboard,
        elements::{Rect, TextSelectionGroup, TextSelectionMember},
        input::{Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, time::Duration};

#[component(hierarchy:root {badges {first second} input})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    badges: Rect,
    #[child]
    first: Badge,
    #[child]
    second: Badge,
    #[child]
    input: Input,
    #[default(TextSelectionGroup::default())]
    selection: TextSelectionGroup,
}

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (style, mode, theme)
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(24.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background)
            .automation_id("document");
        self.badges
            .flex_direction(flex_row())
            .gap(px(16.))
            .align_items(align_center());
        self.first.configure(
            &theme,
            BadgeProps {
                label: "Verified",
                ..Default::default()
            },
        )?;
        self.first.automation_id("first");
        self.second.configure(
            &theme,
            BadgeProps {
                label: "Pending",
                variant: BadgeVariant::Secondary,
                ..Default::default()
            },
        )?;
        self.second.automation_id("second");
        self.input.configure(
            ctx,
            &theme,
            &InputState::new("Editor value"),
            InputProps {
                accessible_name: "Editor",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.input.width(px(260.)).automation_id("editor");
        self.selection.replace_members(vec![
            TextSelectionMember::new(
                self.first.label.id(),
                self.first.label.selection_handle(),
                "",
            ),
            TextSelectionMember::new(
                self.second.label.id(),
                self.second.label.selection_handle(),
                "\n",
            ),
        ])?;
        let document = self.selection.clone();
        let prepared = Cell::new(false);
        ctx.on_layout_inputs_prepared(self.id(), move |_| {
            // This scene owns static labels. Resolve their first prepared buffers once;
            // selection/caret animation frames do not need to reconcile unchanged source text.
            if !prepared.replace(true) {
                document.reconcile();
            }
            Ok(false)
        })?;
        let commands = self.selection.commands();
        ctx.register_fallback_command(self.id(), &commands.copy)?;
        ctx.register_fallback_command(self.id(), &commands.select_all)?;
        let document = self.selection.clone();
        ctx.register_command(
            self.id(),
            &Command::new("selection.clear", "Clear document selection", move |_| {
                document.clear();
                Ok(())
            }),
        )?;
        Ok(())
    }
}

struct ClipboardRestore(String);
impl Drop for ClipboardRestore {
    fn drop(&mut self) {
        let _ = clipboard::set_text(self.0.as_str());
    }
}

async fn chord(ui: &UiAutomation, character: &str) -> anyhow::Result<()> {
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    let result = ui.press_key(Key::Character(character.into())).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    result?;
    // Key dispatch completes the command synchronously. A focused editor intentionally keeps
    // its caret animation running, so global animation-idle is not this operation's boundary.
    ui.render_frame().await?;
    Ok(())
}

async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let restore = ClipboardRestore(clipboard::get_text()?);
    let (style, mode, _) = appearance();
    ui.wait_for_id("editor").visible().await?;
    ui.click((365., 155.), MouseButton::Left).await?;
    ui.wait_until_idle(Duration::from_secs(3)).await?;
    let before = ui.semantics_snapshot().await?;
    anyhow::ensure!(!before.nodes.iter().any(|n| n.focused));
    for id in ["first", "second"] {
        let node = before.unique_node_by_automation_id(id).unwrap();
        anyhow::ensure!(!node.focusable && !node.invokable);
    }
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    anyhow::ensure!(clipboard::get_text()?.replace("\r\n", "\n") == "Verified\nPending");
    let snapshot = ui.semantics_snapshot().await?;
    anyhow::ensure!(
        !snapshot.nodes.iter().any(|n| n.focused),
        "Document commands introduced a text focus owner"
    );
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-badge-selection-commands-{style}-{mode}.png"
    ))?;

    ui.find_by_id("editor").await?.click().await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    anyhow::ensure!(
        clipboard::get_text()? == "Editor value",
        "Document fallback preempted the native input"
    );
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    clipboard::set_text("selection-test-sentinel")?;
    chord(&ui, "c").await?;
    anyhow::ensure!(
        clipboard::get_text()? == "selection-test-sentinel",
        "Empty input copied the older document selection"
    );

    ui.click((365., 155.), MouseButton::Left).await?;
    chord(&ui, "a").await?;
    chord(&ui, "c").await?;
    anyhow::ensure!(clipboard::get_text()?.replace("\r\n", "\n") == "Verified\nPending");
    ui.invoke_command("selection.clear").await?;
    clipboard::set_text("selection-test-sentinel")?;
    chord(&ui, "c").await?;
    anyhow::ensure!(
        clipboard::get_text()? == "selection-test-sentinel",
        "A cleared group kept Copy enabled"
    );
    std::fs::write(
        format!("artifacts/native-badge-selection-commands-{style}-{mode}.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "style": style, "mode": mode,
            "checks": ["no label focus target", "shared select all", "shared clipboard copy",
                "input priority", "disabled input claim", "retained document selection",
                "clear disables copy"]
        }))?,
    )?;
    drop(restore);
    println!("Native document and input selection commands verified for {style}/{mode}");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Shared Badge selection commands".into(),
        width: 400,
        height: 180,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("badge-selection-commands")
                .step("Document defaults and input ownership", run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
