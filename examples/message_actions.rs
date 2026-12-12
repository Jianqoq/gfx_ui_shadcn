//! Authored actions inside the passive Message parts, exercised in a real native window.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    data::{Attributes, DataAttributes},
    dialog::DialogPortal,
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        var::{State, StateCell},
    },
    message::{
        Message, MessageAlign, MessageAvatar, MessageContent, MessageFooter, MessageGroup,
        MessageHeader, MessageProps,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{sync::Mutex, time::Duration};

static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

fn profile() -> (String, String) {
    (
        std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into()),
        std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into()),
    )
}

#[component(hierarchy:root {avatar {face {initial}} content {header {author} body footer {reply}}})]
struct Quote {
    #[child]
    root: Message,
    #[child]
    avatar: MessageAvatar,
    #[child]
    face: Rect,
    #[child]
    initial: Text,
    #[child]
    content: MessageContent,
    #[child]
    header: MessageHeader,
    #[child]
    author: Text,
    #[child]
    body: Text,
    #[child]
    footer: DataAttributes<MessageFooter>,
    #[child]
    reply: Button,
}

impl Quote {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        align: &StateCell<MessageAlign>,
    ) -> anyhow::Result<()> {
        self.root.configure(
            ctx,
            theme,
            MessageProps {
                align_source: Some(align),
                ..Default::default()
            },
        )?;
        self.root
            .position(absolute())
            .inset_top(px(208.))
            .inset_left(px(24.))
            .width(px(360.))
            .height(gfx_ui::lib::taffy::Dimension::auto())
            .automation_id("quote");
        self.avatar.configure(ctx, theme)?;
        self.avatar.automation_id("quote-avatar");
        self.face
            .width(px(32.))
            .height(px(32.))
            .display(flex())
            .align_items(align_center())
            .justify_content(justify_center());
        self.initial.text("L".to_owned());
        self.content.configure(ctx, theme)?;
        self.content.automation_id("quote-content");
        self.header.configure(ctx, theme)?;
        self.header.automation_id("quote-header");
        self.author.text("Lin".to_owned());
        self.body
            .height(px(40.))
            .text("Original note.".to_owned())
            .automation_id("quote-body");
        self.footer.root.configure(ctx, theme)?;
        self.footer.configure(
            ctx,
            &State::new(Attributes::default().with("slot", "metadata")),
        )?;
        self.footer.width(pct(100.)).automation_id("quote-footer");
        Ok(())
    }
}

#[component(hierarchy:root {group {message {avatar {profile} content {header {author} body footer {copy retry} portal}}} after})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: MessageGroup,
    #[child]
    message: Message,
    #[child]
    avatar: MessageAvatar,
    #[child]
    profile: Button,
    #[child]
    content: MessageContent,
    #[child]
    header: MessageHeader,
    #[child]
    author: Text,
    #[child]
    body: Text,
    #[child]
    footer: MessageFooter,
    #[child]
    copy: Button,
    #[child]
    retry: Button,
    #[child]
    portal: DialogPortal<Quote>,
    #[child]
    after: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode) = profile();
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
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .display(flex())
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_window_text_style(ctx)?;
        self.group.configure(ctx, &theme)?;
        self.group.root.width(px(360.));
        let align = StateCell::new(MessageAlign::Start);
        let footer = StateCell::new(true);
        let disabled = StateCell::new(false);
        self.message.configure(
            ctx,
            &theme,
            MessageProps {
                align_source: Some(&align),
                ..Default::default()
            },
        )?;
        self.message.root.automation_id("message");
        self.avatar.configure(ctx, &theme)?;
        self.avatar.root.automation_id("avatar");
        self.content.configure(ctx, &theme)?;
        self.content.root.automation_id("content");
        self.header.configure(ctx, &theme)?;
        self.header.root.automation_id("header");
        self.author.text("Ada".to_owned());
        self.body
            .height(px(40.))
            .text("See the attached note.".to_owned())
            .automation_id("body");
        self.footer.configure(ctx, &theme)?;
        self.footer.root.visible(&footer).automation_id("footer");
        let quote_align = StateCell::new(MessageAlign::Start);
        let quote_open = StateCell::new(false);
        self.portal.content.configure(ctx, &theme, &quote_align)?;
        self.portal.root.visible(&quote_open);
        for (button, id, label, size, variant, name) in [
            (
                &mut self.portal.content.reply,
                "reply",
                "Reply",
                ButtonSize::Sm,
                ButtonVariant::Outline,
                None,
            ),
            (
                &mut self.profile,
                "profile",
                "A",
                ButtonSize::IconSm,
                ButtonVariant::Ghost,
                Some("Open profile"),
            ),
            (
                &mut self.copy,
                "copy",
                "Copy",
                ButtonSize::Sm,
                ButtonVariant::Ghost,
                None,
            ),
            (
                &mut self.retry,
                "retry",
                "Retry",
                ButtonSize::Sm,
                ButtonVariant::Ghost,
                None,
            ),
            (
                &mut self.after,
                "after",
                "After",
                ButtonSize::Default,
                ButtonVariant::Outline,
                None,
            ),
        ] {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    size,
                    variant,
                    accessible_name: name,
                    disabled: (id == "retry").then_some(&disabled),
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    EVENTS.lock().unwrap().push(id);
                    Ok(())
                }),
            )?;
            button.automation_id(id);
        }
        for (action, source, target) in [
            ("end", align.clone(), MessageAlign::End),
            ("host-start", align, MessageAlign::Start),
            ("quote-start", quote_align.clone(), MessageAlign::Start),
            ("quote-end", quote_align, MessageAlign::End),
        ] {
            let open = quote_open.clone();
            ctx.register_command(
                self.id(),
                &Command::new(action, "Align message", move |_| {
                    if action == "quote-start" {
                        open.set(true);
                    }
                    source.set(target);
                    Ok(())
                }),
            )?;
        }
        let hidden = footer.clone();
        ctx.register_command(
            self.id(),
            &Command::new("hide", "Hide footer", move |_| {
                hidden.set(false);
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("show", "Show footer with Retry disabled", move |_| {
                footer.set(true);
                disabled.set(true);
                Ok(())
            }),
        )?;
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode) = profile();
    ui.wait_for_id("profile").visible().await?;
    let mut phases = Vec::new();
    for (phase, key, shift) in [
        ("first-tab", Some(NamedKey::Tab), false),
        ("copy-tab", Some(NamedKey::Tab), false),
        ("copy-enter", Some(NamedKey::Enter), false),
        ("end", None, false),
        ("profile-back", Some(NamedKey::Tab), true),
        ("profile-space", Some(NamedKey::Space), false),
        ("profile-click", None, false),
        ("footer-hidden", None, false),
        ("profile-hidden-click", None, false),
        ("past-hidden", Some(NamedKey::Tab), false),
        ("footer-disabled", None, false),
        ("skip-disabled", Some(NamedKey::Tab), true),
        ("copy-again", Some(NamedKey::Enter), false),
        ("quote-start", None, false),
        ("quote-click", None, false),
        ("quote-end", None, false),
        ("host-start", None, false),
        ("quote-enter", Some(NamedKey::Enter), false),
    ] {
        if let Some(key) = key {
            if shift {
                ui.set_modifiers(ModifiersState::SHIFT).await?;
            }
            ui.press_key(Key::Named(key)).await?;
            if shift {
                ui.set_modifiers(ModifiersState::empty()).await?;
            }
        } else {
            match phase {
                "end" | "quote-start" | "quote-end" | "host-start" => {
                    ui.invoke_command(phase).await?
                }
                "footer-hidden" => ui.invoke_command("hide").await?,
                "footer-disabled" => ui.invoke_command("show").await?,
                "profile-click" | "profile-hidden-click" | "quote-click" => {
                    let point = ui
                        .find_by_id(if phase == "quote-click" {
                            "reply"
                        } else {
                            "profile"
                        })
                        .await?
                        .snapshot()
                        .await?
                        .bounds
                        .center()
                        .expect("visible action bounds");
                    ui.click(point, MouseButton::Left).await?
                }
                _ => anyhow::bail!("Unknown Message action {phase}"),
            }
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let profile = snapshot.unique_node_by_automation_id("profile").unwrap();
        assert_eq!(profile.role, SemanticRole::Button);
        assert_eq!(profile.name.as_deref(), Some("Open profile"));
        let copy = snapshot.unique_node_by_automation_id("copy");
        if let Some(copy) = copy.filter(|node| node.visible) {
            assert_eq!(copy.role, SemanticRole::Button);
            assert_eq!(copy.name.as_deref(), Some("Copy"));
        }
        let focus = snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.as_deref());
        let boxes = snapshot
            .nodes
            .iter()
            .filter(|node| node.visible)
            .filter_map(|node| {
                let id = node.automation_id.as_deref()?;
                let b = node.bounds;
                Some((
                    id.to_owned(),
                    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height}),
                ))
            })
            .collect::<serde_json::Map<_, _>>();
        let retry_enabled = snapshot
            .unique_node_by_automation_id("retry")
            .is_none_or(|node| !node.disabled);
        phases.push(
            json!({"phase":phase,"focus":focus,"events":EVENTS.lock().unwrap().clone(),
            "boxes":boxes,"retryEnabled":retry_enabled}),
        );
        if phase == "end" {
            ui.screenshot_logical((16, 16, 376, 180))
                .await?
                .save(format!(
                    "artifacts/native-message-actions-{style}-{mode}.png"
                ))?;
        }
        if phase == "quote-start" {
            ui.screenshot_logical((16, 16, 376, 308))
                .await?
                .save(format!(
                    "artifacts/native-message-actions-{style}-{mode}-portal.png"
                ))?;
        }
    }
    let executable = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!("artifacts/native-message-actions-{style}-{mode}.json"),
        serde_json::to_vec_pretty(&json!({"style":style,"mode":mode,"phases":phases,
            "executable":format!("{:x}", Sha256::digest(executable))}))?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    std::fs::create_dir_all("artifacts")?;
    let window = Window::new(WindowConfig {
        title: "Message actions".into(),
        width: 520,
        height: 360,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("message-actions").step("Caller-owned Message actions", capture),
    );
    AppRunner::new(App { window }).run(())
}
