use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{Card, CardProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        var::State,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};

#[component(hierarchy:root {heading caption variants {primary outline secondary ghost destructive link} sizes {xs sm default_size lg} badges {badge secondary_badge outline_badge destructive_badge} card status},initialize:initialize)]
struct Showcase {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    caption: Text,
    #[child]
    variants: Rect,
    #[child]
    primary: Button,
    #[child]
    outline: Button,
    #[child]
    secondary: Button,
    #[child]
    ghost: Button,
    #[child]
    destructive: Button,
    #[child]
    link: Button,
    #[child]
    sizes: Rect,
    #[child]
    xs: Button,
    #[child]
    sm: Button,
    #[child]
    default_size: Button,
    #[child]
    lg: Button,
    #[child]
    badges: Rect,
    #[child]
    badge: Badge,
    #[child]
    secondary_badge: Badge,
    #[child]
    outline_badge: Badge,
    #[child]
    destructive_badge: Badge,
    #[child]
    card: Card,
    #[child]
    status: Text,
    #[default(Theme::default())]
    theme: Theme,
    #[default(State::new("Ready".to_owned()))]
    status_copy: State<String>,
}
impl Showcase {
    fn initialize(&mut self, _: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        Ok(())
    }
}
impl WidgetInit for Showcase {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .pad(px(32.0))
            .gap(px(24.0))
            .color(gfx_ui::Color::WHITE);
        self.heading
            .text("shadcn/ui · Native Base components".to_owned())
            .color(self.theme.tokens.get_val().foreground)
            .font_size(24.0)
            .line_height(32.0)
            .weight(gfx_ui::text::TextWeight::SEMIBOLD)
            .family(FONT_FAMILY);
        self.caption
            .text("Nova · Neutral · Inter · Built directly on gfx_ui".to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(self.theme.tokens.get_val().muted_foreground);
        for row in [&mut self.variants, &mut self.sizes, &mut self.badges] {
            row.flex_direction(flex_row())
                .gap(px(12.0))
                .align_items(align_center());
        }
        for (button, label, variant) in [
            (&mut self.primary, "Default", ButtonVariant::Default),
            (&mut self.outline, "Outline", ButtonVariant::Outline),
            (&mut self.secondary, "Secondary", ButtonVariant::Secondary),
            (&mut self.ghost, "Ghost", ButtonVariant::Ghost),
            (
                &mut self.destructive,
                "Destructive",
                ButtonVariant::Destructive,
            ),
            (&mut self.link, "Link", ButtonVariant::Link),
        ] {
            let state = self.status_copy.clone();
            button.configure(
                ctx,
                &self.theme,
                ButtonProps {
                    label,
                    variant,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    state.set(format!("Activated {label}"));
                    Ok(())
                }),
            )?;
            button.automation_id(format!("button-{label}"));
        }
        for (button, label, size) in [
            (&mut self.xs, "Extra small", ButtonSize::Xs),
            (&mut self.sm, "Small", ButtonSize::Sm),
            (&mut self.default_size, "Default size", ButtonSize::Default),
            (&mut self.lg, "Large", ButtonSize::Lg),
        ] {
            button.configure(
                ctx,
                &self.theme,
                ButtonProps {
                    label,
                    size,
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
        }
        for (badge, label, variant) in [
            (&mut self.badge, "Badge", BadgeVariant::Default),
            (
                &mut self.secondary_badge,
                "Secondary",
                BadgeVariant::Secondary,
            ),
            (&mut self.outline_badge, "Outline", BadgeVariant::Outline),
            (
                &mut self.destructive_badge,
                "Destructive",
                BadgeVariant::Destructive,
            ),
        ] {
            badge.configure(
                &self.theme,
                BadgeProps {
                    label,
                    variant,
                    ..Default::default()
                },
            )?;
        }
        self.card.configure(
            &self.theme,
            CardProps {
                title: "Scheduled reports",
                description: "Weekly snapshots. No more manual exports.",
                footer: true,
                ..Default::default()
            },
        )?;
        self.card.width(px(400.0));
        let foreground = self.theme.tokens.get_val().foreground;
        self.card.content.body.handle().push_with::<Text,_>(move |text,_| {
            text.text("Choose a schedule.\nSend to channels or teammates.\nInclude charts, tables and key metrics.".to_owned())
                .color(foreground).font_size(14.0).line_height(24.0).family(FONT_FAMILY);
            Ok(())
        })?;
        let theme = self.theme.clone();
        self.card
            .footer
            .body
            .handle()
            .push_with::<Button, _>(move |button, ctx| {
                button.configure(
                    ctx,
                    &theme,
                    ButtonProps {
                        label: "Set up scheduled reports",
                        ..Default::default()
                    },
                    ButtonEvents::default(),
                )?;
                Ok(())
            })?;
        self.status
            .text(&self.status_copy)
            .color(self.theme.tokens.get_val().foreground)
            .semantic_value(&self.status_copy)
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .automation_id("showcase-status");
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct ShowcaseApp {
    window: Window<Showcase>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "gfx_ui_shadcn · Native showcase".into(),
        width: 1000,
        height: 760,
        pixel_align: true,
        flags: gfx_ui::app::WindowFlags::default() | gfx_ui::app::WindowFlags::OPEN_ON_START,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-foundation").step(
                "Button activation and native paint",
                |ui| async move {
                    ui.wait_for_id("button-Default")
                        .visible()
                        .await?
                        .click()
                        .await?;
                    ui.wait_for_id("showcase-status")
                        .value_contains("Activated Default")
                        .await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-foundation.png")?;
                    ui.find_by_id("button-Outline").await?.click().await?;
                    ui.wait_for_id("showcase-status")
                        .value_contains("Activated Outline")
                        .await?;
                    ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Tab))
                        .await?;
                    ui.press_key(gfx_ui::input::Key::Named(gfx_ui::input::NamedKey::Enter))
                        .await?;
                    ui.wait_for_id("showcase-status")
                        .value_contains("Activated Secondary")
                        .await?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(ShowcaseApp { window }).run(())
}
