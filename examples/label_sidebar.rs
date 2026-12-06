//! Actual Sidebar label clicks and focus on the Windows renderer.
use anyhow::Context;
use gfx_ui_shadcn::{
    button::ButtonEvents,
    field::{FieldSet, GroupKind},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        errors::Result,
        ids::ElementId,
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticValue},
        var::{State, StateCell},
    },
    label::{Label, LabelProps},
    sidebar::{
        Sidebar, SidebarActionProps, SidebarCollapsible, SidebarGroupAction, SidebarMenuAction,
        SidebarMenuButton, SidebarMenuButtonProps, SidebarMenuItem, SidebarMenuSubButton,
        SidebarMenuSubButtonProps, SidebarPanelContext, SidebarProps, SidebarProvider,
        SidebarProviderEvents, SidebarProviderProps, SidebarRail, SidebarTooltip, SidebarTrigger,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, time::Duration};

const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12h14M12 5v14"/></svg>"#;
const MORE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/></svg>"#;

type Counts = State<BTreeMap<&'static str, u32>>;

fn count(id: &'static str, counts: &Counts) -> ButtonEvents {
    let counts = counts.clone();
    ButtonEvents::new(move |_| {
        counts.update(|counts| *counts.entry(id).or_default() += 1);
        Ok(())
    })
}

fn caption(
    ctx: &mut BuildContext,
    theme: &Theme,
    label: &mut Label,
    id: &str,
    text: &str,
    target: Option<ElementId>,
) -> Result<()> {
    label.configure(
        ctx,
        theme,
        LabelProps {
            text,
            target,
            has_custom_content: target.is_none(),
            ..Default::default()
        },
    )?;
    label.text.automation_id(format!("caption-{id}"));
    Ok(())
}

#[component(hierarchy:row {label action})]
struct GroupRow {
    #[child]
    row: Rect,
    #[child]
    label: Label,
    #[child]
    action: SidebarGroupAction,
}

#[derive(Clone, Copy)]
struct GroupCase {
    id: &'static str,
    text: &'static str,
    name: &'static str,
    disabled: bool,
}

impl GroupRow {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        case: GroupCase,
        counts: &Counts,
    ) -> Result<()> {
        self.row.width(px(282.)).height(px(32.));
        let disabled = StateCell::new(case.disabled);
        self.action.configure(
            ctx,
            theme,
            SidebarActionProps {
                label: case.name,
                icon: Some(PLUS),
                disabled: Some(&disabled),
                ..Default::default()
            },
            count(case.id, counts),
        )?;
        self.action.automation_id(case.id);
        caption(
            ctx,
            theme,
            self.label.as_mut(),
            case.id,
            case.text,
            Some(self.action.id()),
        )
    }
}

#[component(hierarchy:root {label rail})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    rail: SidebarRail,
}

impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        panel: &SidebarPanelContext,
    ) -> Result<()> {
        self.root.pad(px(24.)).align_items(align_start());
        self.rail.configure(ctx, theme, panel)?;
        self.rail.button_mut().automation_id("rail");
        let id = self.rail.button_mut().id();
        caption(
            ctx,
            theme,
            self.label.as_mut(),
            "rail",
            "Sidebar rail",
            Some(id),
        )
    }
}

#[component(hierarchy:root {panel controls {group menu_row {menu_label {menu}} authored disabled field_row {field_label {fieldset}} primary_row {primary_label primary} link_row {link_label link} sub_row {sub_label sub} trigger_row {trigger_label trigger}}})]
struct Body {
    #[child]
    root: Rect,
    #[child]
    panel: Sidebar<Panel>,
    #[child]
    controls: Rect,
    #[child]
    group: GroupRow,
    #[child]
    menu_row: SidebarMenuItem<Rect>,
    #[child]
    menu_label: Label,
    #[child]
    menu: SidebarMenuAction,
    #[child]
    authored: GroupRow,
    #[child]
    disabled: GroupRow,
    #[child]
    field_row: Rect,
    #[child]
    field_label: Label,
    #[child]
    fieldset: FieldSet,
    #[child]
    primary_row: Rect,
    #[child]
    primary_label: Label,
    #[child]
    primary: SidebarMenuButton,
    #[child]
    link_row: Rect,
    #[child]
    link_label: Label,
    #[child]
    link: SidebarMenuButton,
    #[child]
    sub_row: Rect,
    #[child]
    sub_label: Label,
    #[child]
    sub: SidebarMenuSubButton,
    #[child]
    trigger_row: Rect,
    #[child]
    trigger_label: Label,
    #[child]
    trigger: SidebarTrigger,
}

#[component(hierarchy:main {provider})]
struct Scene {
    #[child]
    main: Rect,
    #[child]
    provider: SidebarProvider<Body>,
}

impl WidgetInit for Scene {
    type Args<'a> = Theme;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, theme: Theme) -> anyhow::Result<()> {
        self.main
            .color(theme.tokens.get_val().background)
            .width(pct(100.))
            .height(pct(100.));
        theme.provide_text_style(ctx, self.id())?;
        self.provider.configure(
            ctx,
            &theme,
            SidebarProviderProps::default(),
            SidebarProviderEvents::default(),
        )?;
        let sidebar = self.provider.context();
        let view = &mut self.provider.content;
        view.root.flex_direction(flex_row());
        let skin = theme.clone();
        view.panel.configure(
            ctx,
            &theme,
            &sidebar,
            SidebarProps {
                collapsible: SidebarCollapsible::Icon,
                ..Default::default()
            },
            move |body, ctx, panel| body.configure(ctx, &skin, panel),
        )?;
        let counts = Counts::default();
        view.controls
            .flex_direction(flex_column())
            .gap(px(12.))
            .width(px(330.))
            .pad(px(24.));
        let read_counts = counts.clone();
        let provider = sidebar.clone();
        view.controls.automation_id("state").semantic_value(SemanticValue::computed(move || {
            AutomationValue::Text(json!({"open":provider.open().unwrap_or_default(), "counts": &*read_counts.get_ref()}).to_string())
        }));
        for (row, case) in [
            (
                &mut view.group,
                GroupCase {
                    id: "group",
                    text: "Add project",
                    name: "",
                    disabled: false,
                },
            ),
            (
                &mut view.authored,
                GroupCase {
                    id: "authored",
                    text: "Archive caption",
                    name: "Archive projects",
                    disabled: false,
                },
            ),
            (
                &mut view.disabled,
                GroupCase {
                    id: "disabled",
                    text: "Disabled action",
                    name: "",
                    disabled: true,
                },
            ),
        ] {
            row.configure(ctx, &theme, case, &counts)?;
        }
        view.menu_row.configure(ctx, &theme)?;
        view.menu_row.width(px(282.)).height(px(32.));
        view.menu.configure(
            ctx,
            &theme,
            SidebarActionProps {
                icon: Some(MORE),
                show_on_hover: true,
                ..Default::default()
            },
            count("menu", &counts),
        )?;
        view.menu.automation_id("menu");
        caption(
            ctx,
            &theme,
            view.menu_label.as_mut(),
            "menu",
            "Project options",
            None,
        )?;
        view.field_row.width(px(282.)).height(px(32.));
        view.fieldset
            .configure(&theme, Some(&StateCell::new(true)), GroupKind::Default);
        let skin = theme.clone();
        let field_counts = counts.clone();
        view.fieldset
            .content
            .handle()
            .push_with::<SidebarGroupAction, _>(move |action, ctx| {
                action.configure(
                    ctx,
                    &skin,
                    SidebarActionProps {
                        icon: Some(PLUS),
                        ..Default::default()
                    },
                    count("fieldset", &field_counts),
                )?;
                action.automation_id("fieldset");
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        caption(
            ctx,
            &theme,
            view.field_label.as_mut(),
            "fieldset",
            "FieldSet action",
            None,
        )?;
        for row in [
            &mut view.primary_row,
            &mut view.link_row,
            &mut view.sub_row,
            &mut view.trigger_row,
        ] {
            row.flex_direction(flex_row())
                .align_items(align_center())
                .gap(px(8.));
        }
        view.primary.configure(
            ctx,
            &theme,
            SidebarMenuButtonProps {
                label: "Settings",
                tooltip: Some(SidebarTooltip::new("Settings help")),
                provider: Some(&sidebar),
                ..Default::default()
            },
            count("primary", &counts),
        )?;
        view.link.configure(
            ctx,
            &theme,
            SidebarMenuButtonProps {
                label: "Project page",
                href: Some("#page"),
                ..Default::default()
            },
            count("primary-link", &counts),
        )?;
        view.sub.configure(
            ctx,
            &theme,
            SidebarMenuSubButtonProps {
                label: "Child page",
                href: Some("#child"),
                ..Default::default()
            },
            count("sub-link", &counts),
        )?;
        view.primary
            .width(Dimension::fit_content())
            .automation_id("primary");
        view.link
            .width(Dimension::fit_content())
            .automation_id("primary-link");
        view.sub
            .width(Dimension::fit_content())
            .automation_id("sub-link");
        for (label, id, title, target) in [
            (
                &mut view.primary_label,
                "primary",
                "Project settings",
                view.primary.id(),
            ),
            (
                &mut view.link_label,
                "primary-link",
                "Page caption",
                view.link.id(),
            ),
            (
                &mut view.sub_label,
                "sub-link",
                "Child caption",
                view.sub.id(),
            ),
        ] {
            caption(ctx, &theme, label.as_mut(), id, title, Some(target))?;
        }
        view.trigger
            .configure(ctx, &theme, &sidebar, count("trigger", &counts))?;
        view.trigger.automation_id("trigger");
        caption(
            ctx,
            &theme,
            view.trigger_label.as_mut(),
            "trigger",
            "Toggle projects",
            Some(view.trigger.id()),
        )?;
        Ok(())
    }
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
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        theme.motion.set(MotionPolicy::Instant);
    }
    (style, mode, theme)
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let bytes = std::fs::read("tests/fixtures/label-sidebar-browser.json")?;
    let oracle: Value = serde_json::from_slice(&bytes)?;
    let profile = oracle["reports"]
        .as_array()
        .context("missing Sidebar profiles")?
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .context("missing Sidebar profile")?;
    let timeout = Duration::from_secs(4);
    ui.wait_until_idle(timeout).await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-label-sidebar-{style}-{mode}.png"))?;
    let mut phases = Vec::new();
    for expected in profile["phases"]
        .as_array()
        .context("missing Sidebar phases")?
    {
        let id = expected["id"].as_str().context("missing button id")?;
        let bounds = ui
            .find_by_id(format!("caption-{id}"))
            .await?
            .snapshot()
            .await?
            .bounds;
        ui.click(
            bounds.center().context("missing Sidebar caption bounds")?,
            MouseButton::Left,
        )
        .await?;
        ui.wait_until_idle(timeout).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let button = snapshot
            .unique_node_by_automation_id(id)
            .with_context(|| format!("missing Sidebar control {id}"))?;
        let counter = snapshot
            .unique_node_by_automation_id("state")
            .context("missing Sidebar state")?;
        let Some(AutomationValue::Text(value)) = &counter.value else {
            anyhow::bail!("missing Sidebar counters");
        };
        let state: Value = serde_json::from_str(value)?;
        let focus = snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.as_deref());
        phases.push(json!({"id":id, "focus":focus, "open":state["open"],
            "clicks":state["counts"][id].as_u64().unwrap_or_default(), "disabled":button.disabled}));
    }
    std::fs::write(
        format!("artifacts/native-label-sidebar-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({"style":style,"mode":mode,"phases":phases,
            "reference_sha256":format!("{:x}",Sha256::digest(&bytes))}))?,
    )?;
    for (actual, expected) in phases.iter().zip(profile["phases"].as_array().unwrap()) {
        anyhow::ensure!(actual == expected, "actual {actual}, expected {expected}");
    }
    Ok(())
}

#[app(hierarchy:window,args:Theme)]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let (_, _, theme) = appearance();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui — Sidebar labels".into(),
        width: 960,
        height: 410,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("sidebar-labels").step("Click Sidebar captions", capture),
        );
    }
    AppRunner::new(Demo { window }).run(theme)
}
