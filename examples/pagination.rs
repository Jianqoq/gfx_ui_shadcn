//! Native/browser paired Pagination composition and real keyboard/resizing acceptance.
use gfx_ui_shadcn::{
    button::{ButtonEvents, ButtonRenderLink, ButtonSize},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, FrameWidget, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::{State, StateCell},
    },
    pagination::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
fn item<W: FrameWidget + 'static>(
    content: &mut PaginationContent,
    configure: impl FnOnce(&mut Box<W>, &mut BuildContext) -> gfx_ui::errors::Result<()> + 'static,
) -> gfx_ui::errors::Result<()> {
    content
        .root
        .handle()
        .push_with::<PaginationItem, _>(move |item, _| {
            item.configure();
            item.root
                .handle()
                .push_with::<W, _>(configure)
                .map_err(anyhow::Error::new)?;
            Ok(())
        })
        .map_err(anyhow::Error::new)?;
    Ok(())
}
#[derive(Clone)]
struct Pages {
    page: StateCell<i32>,
    active: [StateCell<bool>; 3],
    count: StateCell<u32>,
    status: State<String>,
}
impl Default for Pages {
    fn default() -> Self {
        Self {
            page: StateCell::new(2),
            active: std::array::from_fn(|n| StateCell::new(n == 1)),
            count: StateCell::new(0),
            status: State::new("Page 2 / 0 activations".to_owned()),
        }
    }
}
impl Pages {
    fn navigate(&self, number: Option<i32>, delta: i32) -> ButtonEvents {
        let state = self.clone();
        ButtonEvents::new(move |_| {
            let page = number.unwrap_or(state.page.get_val() + delta);
            state.page.set(page);
            for (i, active) in state.active.iter().enumerate() {
                active.set(i as i32 + 1 == page);
            }
            let count = state.count.get_val() + 1;
            state.count.set(count);
            state
                .status
                .set(format!("Page {page} / {count} activations"));
            Ok(())
        })
    }
}
#[component(hierarchy:root {heading pages rtl sizes custom status})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    pages: Pagination,
    #[child]
    rtl: Pagination,
    #[child]
    sizes: Pagination,
    #[child]
    custom: Pagination,
    #[child]
    status: Text,
}
impl Panel {
    fn configure(&mut self, mode: Mode, prefix: &str, style: Style) -> anyhow::Result<()> {
        let theme = Theme::new(mode, style);
        theme.motion.set(gfx_ui::motion::MotionPolicy::Instant);
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(24.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Pagination".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        let pages = Pages::default();
        self.status
            .text(&pages.status)
            .accessible_name(&pages.status)
            .semantic_role(gfx_ui::semantics::SemanticRole::Label)
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground)
            .automation_id(format!("{prefix}-status"));
        for (nav, name, rtl) in [
            (&mut self.pages, "pages", false),
            (&mut self.rtl, "rtl", true),
        ] {
            nav.configure(None);
            let theme = theme.clone();
            let state = pages.clone();
            let prefix = prefix.to_owned();
            let rtl = StateCell::new(rtl);
            nav.root
                .handle()
                .push_with::<PaginationContent, _>(move |content, _| {
                    content.configure(&theme, Some(&rtl));
                    let t = theme.clone();
                    let events = state.navigate(None, -1);
                    let id = format!("{prefix}-{name}-previous");
                    let direction = rtl.clone();
                    item::<PaginationPrevious>(content, move |link, ctx| {
                        link.configure(
                            ctx,
                            &t,
                            PaginationDirectionProps {
                                rtl: Some(&direction),
                                ..Default::default()
                            },
                            events,
                        )?;
                        link.automation_id(id);
                        Ok(())
                    })?;
                    for n in 1..=3 {
                        let t = theme.clone();
                        let current = state.active[n - 1].clone();
                        let label = n.to_string();
                        let id = format!("{prefix}-{name}-{n}");
                        let events = state.navigate(Some(n as i32), 0);
                        item::<PaginationLink>(content, move |link, ctx| {
                            link.configure(
                                ctx,
                                &t,
                                PaginationLinkProps {
                                    label: &label,
                                    is_active: Some(&current),
                                    ..Default::default()
                                },
                                events,
                            )?;
                            link.automation_id(id);
                            Ok(())
                        })?;
                    }
                    let t = theme.clone();
                    item::<PaginationEllipsis>(content, move |ellipsis, _| ellipsis.configure(&t))?;
                    let events = state.navigate(None, 1);
                    let id = format!("{prefix}-{name}-next");
                    let t = theme.clone();
                    item::<PaginationNext>(content, move |link, ctx| {
                        link.configure(
                            ctx,
                            &t,
                            PaginationDirectionProps {
                                rtl: Some(&rtl),
                                ..Default::default()
                            },
                            events,
                        )?;
                        link.automation_id(id);
                        Ok(())
                    })?;
                    Ok(())
                })?;
        }
        self.sizes.configure(Some("Page size examples"));
        let t = theme.clone();
        let prefix = prefix.to_owned();
        let id_prefix = prefix.clone();
        let placeholder_status = pages.status.clone();
        self.sizes
            .root
            .handle()
            .push_with::<PaginationContent, _>(move |content, _| {
                content.configure(&t, None);
                for (size, name) in [
                    (ButtonSize::Xs, "xs"),
                    (ButtonSize::Sm, "sm"),
                    (ButtonSize::Default, "default"),
                    (ButtonSize::Lg, "lg"),
                    (ButtonSize::IconXs, "icon-xs"),
                    (ButtonSize::IconSm, "icon-sm"),
                    (ButtonSize::Icon, "icon"),
                    (ButtonSize::IconLg, "icon-lg"),
                ] {
                    let t = t.clone();
                    let id = format!("{id_prefix}-size-{name}");
                    if size == ButtonSize::Icon {
                        let status = placeholder_status.clone();
                        item::<PaginationLinkRender<DynChildren>>(content, move |link, ctx| {
                            link.configure(
                                ctx,
                                &t,
                                PaginationLinkRenderProps {
                                    destination: PaginationDestination::Placeholder,
                                    ..Default::default()
                                },
                                ButtonEvents::new(move |_| {
                                    status.set("Placeholder clicked".to_owned());
                                    Ok(())
                                }),
                            )?;
                            link.root
                                .root
                                .handle()
                                .push_with::<Text, _>(|text, _| {
                                    text.text("8".to_owned());
                                    Ok(())
                                })
                                .map_err(anyhow::Error::new)?;
                            link.automation_id(id);
                            Ok(())
                        })?;
                    } else {
                        item::<PaginationLink>(content, move |link, ctx| {
                            link.configure(
                                ctx,
                                &t,
                                PaginationLinkProps {
                                    label: "8",
                                    size,
                                    ..Default::default()
                                },
                                ButtonEvents::default(),
                            )?;
                            link.automation_id(id);
                            Ok(())
                        })?;
                    }
                }
                Ok(())
            })?;
        self.custom.configure(Some("Custom labels"));
        let blank_labels = std::env::var_os("SHADCN_PAGINATION_BLANK_LABELS").is_some();
        let t = theme.clone();
        self.custom
            .root
            .handle()
            .push_with::<PaginationContent, _>(move |content, _| {
                content.configure(&t, None);
                let theme = t.clone();
                let status = pages.status.clone();
                let previous_id = format!("{prefix}-custom-previous");
                item::<PaginationPrevious>(content, move |link, ctx| {
                    let target = ButtonRenderLink::new("#previous", move |href, _| {
                        status.set(format!("Navigated {href}"));
                        Ok(())
                    });
                    link.configure(
                        ctx,
                        &theme,
                        PaginationDirectionProps {
                            text: Some(if blank_labels { "" } else { "Back" }),
                            destination: PaginationDestination::Link(&target),
                            ..Default::default()
                        },
                        ButtonEvents::default(),
                    )?;
                    link.automation_id(previous_id);
                    Ok(())
                })?;
                item::<PaginationNext>(content, move |link, ctx| {
                    let status = pages.status.clone();
                    let target = ButtonRenderLink::new("#next", move |href, _| {
                        status.set(format!("Navigated {href}"));
                        Ok(())
                    });
                    link.configure(
                        ctx,
                        &t,
                        PaginationDirectionProps {
                            text: Some(if blank_labels { " \t\n " } else { "Forward" }),
                            destination: PaginationDestination::Link(&target),
                            ..Default::default()
                        },
                        ButtonEvents::new(move |event| {
                            event.prevent_default();
                            pages
                                .status
                                .set("Next handler canceled navigation".to_owned());
                            Ok(())
                        }),
                    )?;
                    link.automation_id(format!("{prefix}-custom-next"));
                    Ok(())
                })?;
                Ok(())
            })?;
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Page {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Page {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, _ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        self.light.configure(Mode::Light, "light", style)?;
        self.dark.configure(Mode::Dark, "dark", style)?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct PaginationApp {
    window: Window<Page>,
}
async fn check_blank_directional_labels(
    ui: &gfx_ui::automation::UiAutomation,
    compact_width: f32,
) -> anyhow::Result<()> {
    for mode in ["light", "dark"] {
        let previous_id = format!("{mode}-custom-previous");
        let next_id = format!("{mode}-custom-next");
        let previous = ui.wait_for_id(previous_id.as_str()).visible().await?;
        let next = ui.wait_for_id(next_id.as_str()).visible().await?;
        let ids = (previous.snapshot().await?.id, next.snapshot().await?.id);
        previous.focus().await?;
        for width in [720, 639, 640, 639] {
            ui.resize_logical(width, 440).await?;
            ui.wait_until_idle(Duration::from_secs(5)).await?;
            let expected = compact_width + if width < 640 { 0.0 } else { 6.0 };
            let left = previous.snapshot().await?;
            let right = next.snapshot().await?;
            assert_eq!((left.id, right.id), ids);
            assert!(left.focused);
            for (node, name) in [(left, "Go to previous page"), (right, "Go to next page")] {
                assert_eq!(node.name.as_deref(), Some(name));
                assert_eq!(
                    node.bounds.width, expected,
                    "{mode} at {width}px for {name}"
                );
            }
        }
    }
    println!("Pagination blank labels preserve layout, names and focus");
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui Native Pagination".into(),
        width: 1040,
        height: 440,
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
            gfx_ui::automation::AutomationScenario::new("native-pagination").step(
                "State, Enter-only navigation, focus and compact labels",
                |ui| async move {
                    let timeout = Duration::from_secs(5);
                    let suffix = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                        "-vega"
                    } else {
                        ""
                    };
                    if std::env::var_os("SHADCN_PAGINATION_BLANK_LABELS").is_some() {
                        let compact_width = if suffix.is_empty() { 34.0 } else { 36.0 };
                        return check_blank_directional_labels(&ui, compact_width).await;
                    }
                    let link = ui.wait_for_id("light-pages-2").visible().await?;
                    assert_eq!(link.snapshot().await?.current_page, Some(true));
                    let mut metrics=Vec::new();
                    for id in ["light-pages-previous","light-pages-1","light-pages-2","light-pages-3","light-pages-next","light-size-xs","light-size-sm","light-size-default","light-size-lg","light-size-icon-xs","light-size-icon-sm","light-size-icon","light-size-icon-lg"] {
                        let node=ui.find_by_id(id).await?.snapshot().await?;let b=node.bounds;
                        metrics.push(serde_json::json!({"id":id,"x":b.x,"y":b.y,"width":b.width,"height":b.height,"current":node.current_page,"role":format!("{:?}",node.role)}));
                    }
                    std::fs::write(format!("artifacts/native-pagination{suffix}-metrics.json"),serde_json::to_string_pretty(&metrics)?)?;
                    ui.move_mouse((1020.0, 420.0)).await?;
                    ui.wait_until_idle(timeout).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-pagination{suffix}.png"))?;
                    link.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(
                        ui.find_by_id("light-status")
                            .await?
                            .snapshot()
                            .await?
                            .name
                            .as_deref(),
                        Some("Page 2 / 0 activations")
                    );
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(
                        ui.find_by_id("light-status")
                            .await?
                            .snapshot()
                            .await?
                            .name
                            .as_deref(),
                        Some("Page 2 / 1 activations")
                    );
                    let third = ui.find_by_id("light-pages-3").await?;
                    third.click().await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(third.snapshot().await?.current_page, Some(true));
                    assert_eq!(link.snapshot().await?.current_page, Some(false));
                    assert!(third.snapshot().await?.focused);
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    assert!(
                        ui.find_by_id("light-pages-next")
                            .await?
                            .snapshot()
                            .await?
                            .focused
                    );
                    ui.set_modifiers(gfx_ui::input::ModifiersState::SHIFT).await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.set_modifiers(gfx_ui::input::ModifiersState::empty()).await?;
                    assert!(third.snapshot().await?.focused);
                    ui.resize_logical(600, 440).await?;
                    ui.move_mouse((590.0, 430.0)).await?;
                    ui.wait_until_idle(timeout).await?;
                    let previous = ui
                        .find_by_id("light-pages-previous")
                        .await?
                        .snapshot()
                        .await?;
                    let expected = if suffix.is_empty() { 34.0 } else { 36.0 };
                    assert!((previous.bounds.width - expected).abs() < 0.01);
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-pagination-narrow{suffix}.png"))?;
                    ui.resize_logical(640, 440).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert!(
                        ui.find_by_id("light-pages-previous")
                            .await?
                            .snapshot()
                            .await?
                            .bounds
                            .width
                            > 90.0
                    );
                    let status = ui.find_by_id("light-status").await?;
                    let placeholder = ui.find_by_id("light-size-icon").await?;
                    placeholder.focus().await?;
                    for key in [NamedKey::Space, NamedKey::Enter] {
                        ui.press_key(Key::Named(key)).await?;
                    }
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(status.snapshot().await?.name.as_deref(), Some("Page 3 / 2 activations"));
                    placeholder.click().await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(status.snapshot().await?.name.as_deref(), Some("Placeholder clicked"));
                    let previous = ui.find_by_id("light-custom-previous").await?;
                    assert_eq!(previous.snapshot().await?.name.as_deref(), Some("Go to previous page"));
                    previous.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    assert_eq!(status.snapshot().await?.name.as_deref(), Some("Placeholder clicked"));
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(status.snapshot().await?.name.as_deref(), Some("Navigated #previous"));
                    let next = ui.find_by_id("light-custom-next").await?;
                    next.click().await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(status.snapshot().await?.name.as_deref(), Some("Next handler canceled navigation"));
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(PaginationApp { window }).run(())
}
