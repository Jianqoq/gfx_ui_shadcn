//! Validate native Badge selection against actual body-mounted React Portal source order.
use anyhow::{Result, ensure};
use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps},
    dialog::DialogPortal,
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        clipboard,
        elements::{Rect, TextSelectionDocument, TextSelectionStyle, TextUserSelect},
        input::{Key, ModifiersState, MouseButton},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};

#[component(hierarchy:root {label nested})]
struct Overlay {
    #[child]
    root: Rect,
    #[child]
    label: Badge,
    #[child]
    nested: DialogPortal<Badge>,
}

#[component(hierarchy:root {owner {local overlay} after {tail sibling}},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    owner: Rect,
    #[child]
    local: Badge,
    #[child]
    overlay: DialogPortal<Overlay>,
    #[child]
    after: Rect,
    #[child]
    tail: Badge,
    #[child]
    sibling: DialogPortal<Badge>,
    #[default(StateCell::new(TextUserSelect::All))]
    policy: StateCell<TextUserSelect>,
    #[default(StateCell::new(false))]
    reversed: StateCell<bool>,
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

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let pair = if self.reversed.get_val() {
            [self.after.id(), self.owner.id()]
        } else {
            [self.owner.id(), self.after.id()]
        };
        ctx.tree.set_children(self.root.id(), &pair)?;
        ctx.provide_text_selection_style(
            self.owner.id(),
            TextSelectionStyle {
                user_select: Some(self.policy.get_val()),
                ..Default::default()
            },
        )?;
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> Result<()> {
        let (_, _, theme) = appearance();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(16.))
            .align_items(align_start())
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        self.owner.flex_direction(flex_column());
        self.after.flex_direction(flex_column());
        let overlay = &mut self.overlay.content;
        overlay
            .root
            .position(absolute())
            .inset_top(px(126.))
            .inset_left(px(24.))
            .width(px(90.))
            .height(px(26.))
            .align_items(align_start());
        for (surface, top) in [
            (&mut overlay.nested.content, 102.),
            (&mut self.sibling.content, 150.),
        ] {
            surface
                .position(absolute())
                .inset_top(px(top))
                .inset_left(px(24.))
                .width(px(90.))
                .height(px(24.));
        }
        for (part, name) in [
            (&mut self.local, "Local"),
            (&mut self.tail, "Tail"),
            (&mut overlay.nested.content, "Nested"),
            (&mut overlay.label, "Portal"),
            (&mut self.sibling.content, "Sibling"),
        ] {
            part.configure(
                &theme,
                BadgeProps {
                    label: name,
                    ..Default::default()
                },
            )?;
            part.label.automation_id(name);
        }
        let document = TextSelectionDocument::new(ctx, self.root.as_ref())?.selection();
        for (id, value) in [
            ("portal.all", TextUserSelect::All),
            ("portal.none", TextUserSelect::None),
            ("portal.text", TextUserSelect::Text),
        ] {
            let policy = self.policy.clone();
            let reversed = self.reversed.clone();
            let document = document.clone();
            ctx.register_command(
                self.id(),
                &Command::new(id, id, move |event| {
                    policy.set_if_changed(value);
                    reversed.set_if_changed(false);
                    document.clear();
                    event.request_redraw();
                    Ok(())
                }),
            )?;
        }
        let reversed = self.reversed.clone();
        ctx.register_command(
            self.id(),
            &Command::new("portal.reorder", "Reorder document", move |event| {
                reversed.set_if_changed(true);
                event.request_redraw();
                Ok(())
            }),
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

struct ClipboardRestore(String);
impl Drop for ClipboardRestore {
    fn drop(&mut self) {
        let _ = clipboard::set_text(self.0.as_str());
    }
}

async fn chord(ui: &UiAutomation, key: &str) -> Result<()> {
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    let result = ui.press_key(Key::Character(key.into())).await;
    ui.set_modifiers(ModifiersState::empty()).await?;
    result?;
    ui.render_frame().await?;
    Ok(())
}

async fn copied(ui: &UiAutomation, expected: &serde_json::Value, field: &str) -> Result<()> {
    const SENTINEL: &str = "badge-portal-clipboard-sentinel";
    let expected = expected[field]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Missing source result for {field}"))?;
    clipboard::set_text(SENTINEL)?;
    chord(ui, "c").await?;
    let actual = clipboard::get_text()?.replace("\r\n", "\n");
    let expected = if expected.is_empty() {
        SENTINEL
    } else {
        expected
    };
    ensure!(
        actual == expected,
        "{field}: native clipboard {actual:?}, Chromium {expected:?}"
    );
    Ok(())
}

async fn run(ui: UiAutomation) -> Result<()> {
    let _restore = ClipboardRestore(clipboard::get_text()?);
    let (style, mode, _) = appearance();
    let source: serde_json::Value = serde_json::from_str(include_str!(
        "../tests/fixtures/badge-portal-selection-browser.json"
    ))?;
    let reports = source["reports"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing source reports"))?;
    ui.wait_for_id("Portal").visible().await?;
    for (policy, command) in [("all", "portal.all"), ("none", "portal.none")] {
        let report = reports
            .iter()
            .find(|result| {
                result["style"] == style && result["mode"] == mode && result["policy"] == policy
            })
            .ok_or_else(|| anyhow::anyhow!("Missing source report for {style}/{mode}/{policy}"))?;
        ui.invoke_command(command).await?;
        ui.render_frame().await?;
        let local = ui.find_by_id("Local").await?.snapshot().await?.bounds;
        let portal = ui.find_by_id("Portal").await?.snapshot().await?.bounds;
        ensure!(
            local.y + local.height < portal.y,
            "Portal overlaps the ordinary document"
        );
        ui.click(
            (local.x + local.width * 0.4, local.y + local.height / 2.),
            MouseButton::Left,
        )
        .await?;
        copied(&ui, report, "owner").await?;
        let y = portal.y + portal.height / 2.;
        ui.drag(
            (portal.x + portal.width * 0.28, y),
            (portal.x + portal.width * 0.67, y),
            8,
        )
        .await?;
        copied(&ui, report, "detached").await?;

        ui.invoke_command("portal.text").await?;
        ui.render_frame().await?;
        chord(&ui, "a").await?;
        copied(&ui, report, "order").await?;
        ui.invoke_command("portal.reorder").await?;
        ui.render_frame().await?;
        chord(&ui, "a").await?;
        copied(&ui, report, "reordered").await?;
    }
    println!("Matched native Badge Portal clipboard for {style}/{mode}, All and None.");
    Ok(())
}

fn main() -> Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Badge selection across Portals".into(),
        width: 550,
        height: 300,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("badge-portal-selection")
                .step("Physical source order and inherited policy", run),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
