//! Actual native Avatar render targets, pointer input and media lifetimes.
use gfx_ui_shadcn::{
    avatar::*,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, KeyInput, NamedKey},
        interaction::ActivationKeys,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        utils::brush::ImageBrush,
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn profile() -> (&'static str, &'static str, Theme) {
    let (style_name, style) = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        ("vega", Style::Vega)
    } else {
        ("nova", Style::Nova)
    };
    let (mode_name, mode) = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        ("dark", Mode::Dark)
    } else {
        ("light", Mode::Light)
    };
    (style_name, mode_name, Theme::new(mode, style))
}

#[component(hierarchy: host)]
struct AuthoredRoot {
    #[child]
    host: DynChildren,
}

impl AvatarContainer for AuthoredRoot {
    fn avatar_children(&self) -> &DynChildren {
        &self.host
    }

    fn avatar_children_mut(&mut self) -> &mut DynChildren {
        &mut self.host
    }
}

impl AvatarImageSurface for AuthoredRoot {
    fn avatar_image_surface_mut(&mut self) -> &mut Rect {
        self.host.surface_mut()
    }
}

#[component(hierarchy:root { group { profile { fallback image } sibling count } })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: AvatarGroup,
    #[child]
    profile: AvatarRender<AuthoredRoot>,
    #[child]
    fallback: AvatarFallbackRender<AuthoredRoot>,
    #[child]
    image: AvatarImageRender<AuthoredRoot>,
    #[child]
    sibling: Avatar,
    #[child]
    count: AvatarGroupCount,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = profile();
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        self.group.configure(ctx, &theme)?;
        self.profile.configure(
            ctx,
            &theme,
            AvatarProps {
                size: AvatarSize::Lg,
                ..Default::default()
            },
        )?;
        self.sibling
            .configure(ctx, &theme, AvatarProps::default())?;
        self.sibling.automation_id("render-sibling");
        self.count.configure(ctx, &theme)?;
        self.count.automation_id("render-count");
        self.count.root.handle().push_with::<Text, _>(|text, _| {
            text.text("+2".to_owned());
            Ok(())
        })?;

        let source = AvatarImageState::default();
        let context = self.profile.context();
        self.fallback.configure(
            ctx,
            &context,
            &theme,
            AvatarFallbackProps {
                automation_id: Some("fallback"),
                ..Default::default()
            },
            |root, _| {
                root.host.accessible_name("Profile initials");
                root.host
                    .handle()
                    .push_with::<Text, _>(|text, _| {
                        text.text("AL".to_owned());
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
                Ok(())
            },
        )?;
        self.image.configure_render(
            ctx,
            &context,
            &source,
            AvatarImageProps {
                alt: Some("Test portrait"),
                automation_id: Some("image"),
            },
            AvatarImageEvents::default(),
            |root, _| {
                root.host.semantic_url("/profiles/portrait");
                Ok(())
            },
        )?;

        let active = State::new(String::from("0"));
        let presses = Rc::new(Cell::new(0));
        let button = &mut self.profile.root.host;
        button
            .automation_id("profile")
            .semantic_role(SemanticRole::Button)
            .accessible_name("Open profile")
            .semantic_value(&active);
        button.interaction_handle().set_focus_target(true);
        button
            .interaction_handle()
            .set_activation_keys(ActivationKeys::EnterAndSpace);
        button.on_activated(ctx, move |_| {
            let count = presses.get() + 1;
            presses.set(count);
            active.set(count.to_string());
            source.source.set(if count % 2 == 1 {
                AvatarImageSource::Ready(ImageBrush::new("assets/avatar-portrait.png"))
            } else {
                AvatarImageSource::Missing
            });
            Ok(())
        });
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn accept(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.wait_for_id("fallback").visible().await?;
    let before = ui.semantics_snapshot().await?;
    let root = before.unique_node_by_automation_id("profile").unwrap();
    let sibling = before
        .unique_node_by_automation_id("render-sibling")
        .unwrap();
    let count = before.unique_node_by_automation_id("render-count").unwrap();
    let fallback = before.unique_node_by_automation_id("fallback").unwrap();
    assert_eq!(root.role, SemanticRole::Button);
    assert_eq!(root.name.as_deref(), Some("Open profile"));
    assert!(root.focusable && root.invokable);
    assert_eq!(root.bounds.width, 40.0);
    assert_eq!(sibling.bounds.x - root.bounds.x, 32.0);
    assert_eq!(count.bounds.width, 40.0);
    assert_eq!(fallback.name.as_deref(), Some("Profile initials"));

    let (style, mode, _) = profile();
    let output = format!("artifacts/avatar-loading/native-authored-{style}-{mode}");
    ui.screenshot_full()
        .await?
        .save(format!("{output}-fallback.png"))?;
    let target = ui.wait_for_id("profile").visible().await?;
    target.click().await?;
    ui.wait_for_id("profile").value("1").await?;
    ui.wait_for_id("image").visible().await?;
    let ready = ui.semantics_snapshot().await?;
    assert!(ready.unique_node_by_automation_id("fallback").is_none());
    let image = ready.unique_node_by_automation_id("image").unwrap();
    assert_eq!(image.role, SemanticRole::Image);
    assert_eq!(image.name.as_deref(), Some("Test portrait"));
    assert_eq!(image.url.as_deref(), Some("/profiles/portrait"));
    assert_eq!(image.bounds.width, 40.0);
    assert_eq!(
        ready.unique_node_by_automation_id("profile").unwrap().id,
        root.id
    );
    ui.screenshot_full()
        .await?
        .save(format!("{output}-image.png"))?;

    ui.key(KeyInput::pressed(Key::Named(NamedKey::Enter)))
        .await?;
    ui.key(KeyInput::released(Key::Named(NamedKey::Enter)))
        .await?;
    ui.wait_for_id("profile").value("2").await?;
    ui.wait_for_id("fallback").visible().await?;
    let restored = ui.semantics_snapshot().await?;
    assert!(restored.unique_node_by_automation_id("image").is_none());
    assert_eq!(
        restored.unique_node_by_automation_id("profile").unwrap().id,
        root.id
    );
    assert_ne!(
        restored
            .unique_node_by_automation_id("fallback")
            .unwrap()
            .id,
        fallback.id
    );
    println!(
        "Avatar authored roots {style}/{mode}: pointer, Enter, group geometry, image and fallback passed"
    );
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let (_, _, theme) = profile();
    std::fs::create_dir_all("artifacts/avatar-loading")?;
    let scenario = AutomationScenario::new("avatar-authored-roots").step(
        "profile activation and authored media",
        |ui| async move {
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            accept(&ui).await
        },
    );
    let window = Window::new(WindowConfig {
        title: "Avatar authored roots".into(),
        width: 360,
        height: 160,
        default_font: Some(FONT_FAMILY),
        base_color: theme.tokens.get_val().background,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(1, scenario);
    AppRunner::new(Demo { window }).run(())
}
