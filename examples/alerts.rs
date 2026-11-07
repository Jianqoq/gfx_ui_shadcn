//! Native light/dark Alert acceptance against the pinned official browser scene.
use gfx_ui_shadcn::{
    alert::{
        Alert, AlertAction, AlertDescription, AlertProps, AlertState, AlertTitle, AlertVariant,
    },
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynSlot, Rect, Svg, Text},
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        text::TextWeight,
        var::{StateCell, batch},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use std::time::Duration;
const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 9v4m0 4h.01M10.3 3.86 1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.7 3.86a2 2 0 0 0-3.4 0Z"/></svg>"#;
#[component(hierarchy:root {button})]
struct ActionButton {
    #[child]
    root: AlertAction,
    #[child]
    button: Button,
}
#[component(hierarchy:root {title description slot})]
struct Notice {
    #[child]
    root: Alert,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
    #[child]
    slot: DynSlot,
}
impl Notice {
    #[allow(clippy::too_many_arguments)]
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        state: &AlertState,
        title: &str,
        description: &str,
        icon: bool,
        action: bool,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.configure(
            theme,
            state,
            AlertProps {
                icon: icon.then_some(ICON),
                ..Default::default()
            },
        )?;
        self.root.automation_id(prefix);
        let scope = self.root.context().clone();
        self.title.configure(ctx, &scope, title)?;
        self.title.visible(!title.is_empty());
        self.title.automation_id(format!("{prefix}-title").as_str());
        self.description.configure(ctx, &scope, description)?;
        self.description.visible(!description.is_empty());
        self.slot.position(absolute()).inset(px(0.0));
        if action {
            let t = theme.clone();
            let handle = self.slot.handle();
            let remove = handle.clone();
            let id = format!("{}-dismiss", prefix);
            handle.set_with::<ActionButton, _>(move |part, c| {
                part.root.configure(c, &scope)?;
                part.button.configure(
                    c,
                    &t,
                    ButtonProps {
                        label: "Undo",
                        size: ButtonSize::Xs,
                        variant: ButtonVariant::Outline,
                        ..Default::default()
                    },
                    ButtonEvents::new(move |_| {
                        remove.clear()?;
                        Ok(())
                    }),
                )?;
                part.button.automation_id(id.as_str());
                Ok(())
            })?;
        }
        Ok(())
    }
}
#[component(hierarchy:root {artwork title description})]
struct AuthoredNotice {
    #[child]
    root: Alert,
    #[child]
    artwork: Svg,
    #[child]
    title: AlertTitle,
    #[child]
    description: AlertDescription,
}
impl AuthoredNotice {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root
            .configure(theme, &AlertState::default(), AlertProps::default())?;
        self.root
            .automation_id(format!("{prefix}-alert-icon").as_str());
        self.artwork.data(ICON)?;
        self.artwork
            .automation_id(format!("{prefix}-alert-icon-artwork").as_str());
        let scope = self.root.context().clone();
        self.title
            .configure(ctx, &scope, "Scheduled report ready")?;
        self.title
            .automation_id(format!("{prefix}-alert-icon-title").as_str());
        self.description
            .configure(ctx, &scope, "Your report is ready to download.")?;
        Ok(())
    }
}

#[component(hierarchy:root {heading icon plain title description error action wrap toggle})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    icon: AuthoredNotice,
    #[child]
    plain: Notice,
    #[child]
    title: Notice,
    #[child]
    description: Notice,
    #[child]
    error: Notice,
    #[child]
    action: Notice,
    #[child]
    wrap: Notice,
    #[child]
    toggle: Button,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.set_mode(mode);
        theme.motion.set(MotionPolicy::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            theme.style.set(Style::Vega);
        }
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .color(Tokens::neutral(mode).background);
        self.heading
            .text("Alerts".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(Tokens::neutral(mode).foreground);
        let normal = AlertState::default();
        let error = AlertState::default();
        error.variant.set(AlertVariant::Destructive);
        self.icon.configure(ctx, &theme, prefix)?;
        let icon_width = StateCell::new(Dimension::auto());
        let icon_height = StateCell::new(Dimension::auto());
        self.icon.artwork.width(&icon_width).height(&icon_height);
        for (notice, title, description, icon, state, name) in [
            (
                &mut self.plain,
                "Connection restored",
                "All updates are now synchronized.",
                false,
                &normal,
                "plain",
            ),
            (
                &mut self.title,
                "Changes saved",
                "",
                false,
                &normal,
                "title",
            ),
            (
                &mut self.description,
                "",
                "All your changes have been saved.",
                false,
                &normal,
                "description",
            ),
            (
                &mut self.error,
                "Unable to save",
                "Please check your connection and try again.",
                true,
                &error,
                "error",
            ),
            (
                &mut self.action,
                "Item moved",
                "You can restore the previous location.",
                true,
                &normal,
                "action",
            ),
            (
                &mut self.wrap,
                "Check your configuration",
                "The selected history range includes dates without data. Review the configuration before starting a new replay.",
                true,
                &normal,
                "wrap",
            ),
        ] {
            notice.configure(
                ctx,
                &theme,
                state,
                title,
                description,
                icon,
                name == "action",
                &format!("{prefix}-alert-{name}"),
            )?;
        }
        let variant = error.variant.clone();
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle variant",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                batch(|| {
                    let [width, height] = if variant.get_val() == AlertVariant::Destructive {
                        variant.set(AlertVariant::Default);
                        [Dimension::length(20.0), Dimension::length(18.0)]
                    } else {
                        variant.set(AlertVariant::Destructive);
                        [Dimension::auto(), Dimension::auto()]
                    };
                    icon_width.set(width);
                    icon_height.set(height);
                });
                Ok(())
            }),
        )?;
        self.toggle
            .align_self(Some(gfx_ui::lib::taffy::AlignSelf::START))
            .automation_id(format!("{prefix}-alert-toggle").as_str());
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Alerts {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Alerts {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct AlertsApp {
    window: Window<Alerts>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Alert".into(),
        width: 1040,
        height: 740,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let suffix = if std::env::var_os("SHADCN_VEGA").is_some() {
            "-vega"
        } else {
            ""
        };
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-alerts").step(
                "Alert updates preserve composition and action removal restores padding",
                move |ui| async move {
                    ui.wait_for_id("light-alert-action-dismiss")
                        .visible()
                        .await?;
                    ui.move_mouse((1020.0, 720.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let authored = ui.find_by_id("light-alert-icon-artwork").await?;
                    let authored_title = ui.find_by_id("light-alert-icon-title").await?;
                    let owner = ui
                        .find_by_id("light-alert-icon")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    let initial_artwork = authored.snapshot().await?;
                    let initial = initial_artwork.bounds;
                    let nova = suffix.is_empty();
                    assert_eq!(
                        (
                            initial.x - owner.x,
                            initial.y - owner.y,
                            initial.width,
                            initial.height
                        ),
                        if nova {
                            (11.0, 11.0, 16.0, 16.0)
                        } else {
                            (17.0, 15.0, 16.0, 16.0)
                        }
                    );
                    assert_eq!(
                        authored_title.snapshot().await?.bounds.x - owner.x,
                        if nova { 35.0 } else { 43.0 }
                    );
                    let current = ui.find_by_id("light-alert-action-title").await?;
                    let old = current.snapshot().await?;
                    assert_eq!(
                        old.bounds.width,
                        if suffix.is_empty() { 364.0 } else { 356.0 }
                    );
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-alerts{suffix}.png"))?;
                    ui.find_by_id("light-alert-toggle").await?.click().await?;
                    ui.find_by_id("light-alert-action-dismiss")
                        .await?
                        .click()
                        .await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    assert!(ui.find_by_id("light-alert-action-dismiss").await.is_err());
                    let resized = authored.snapshot().await?;
                    assert_eq!(resized.id, initial_artwork.id);
                    assert_eq!((resized.bounds.width, resized.bounds.height), (20.0, 18.0));
                    assert_eq!(
                        authored_title.snapshot().await?.bounds.x - owner.x,
                        if nova { 39.0 } else { 47.0 }
                    );
                    let next = current.snapshot().await?;
                    assert_eq!(old.id, next.id);
                    assert_eq!(
                        next.bounds.width,
                        if suffix.is_empty() { 426.0 } else { 412.0 }
                    );
                    ui.move_mouse((1020.0, 720.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-alerts-updated{suffix}.png"))?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(AlertsApp { window }).run(())
}
