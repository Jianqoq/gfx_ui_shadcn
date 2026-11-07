//! One authored hierarchy shared by public semantic tests and the real native acceptance window.
use gfx_ui_shadcn::{
    breadcrumb::*,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{TextWeight, TextWrap},
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, Mode, Theme},
};
#[component(hierarchy:root {list {first {home} sep1 collapsed {more} sep2 middle {docs} sep3 last {page}}})]
pub struct Trail {
    #[child]
    pub root: Breadcrumb,
    #[child]
    pub list: BreadcrumbList,
    #[child]
    pub first: BreadcrumbItem,
    #[child]
    pub home: BreadcrumbLink,
    #[child]
    pub sep1: BreadcrumbSeparator,
    #[child]
    pub collapsed: BreadcrumbItem,
    #[child]
    pub more: BreadcrumbEllipsis,
    #[child]
    pub sep2: BreadcrumbSeparator,
    #[child]
    pub middle: BreadcrumbItem,
    #[child]
    pub docs: BreadcrumbLink,
    #[child]
    pub sep3: BreadcrumbSeparator,
    #[child]
    pub last: BreadcrumbItem,
    #[child]
    pub page: BreadcrumbPage,
}
impl Trail {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        events: &State<String>,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(None);
        self.root.width(pct(100.0)).automation_id("breadcrumb");
        self.list.configure(ctx, theme)?;
        self.list.width(pct(100.0)).automation_id("list");
        if std::env::var_os("SHADCN_CUSTOM_COLOR").is_some() {
            ctx.provide_text_style(
                self.list.id(),
                gfx_ui::text::TextStyle {
                    color: Some(gfx_ui::Brush::Solid(gfx_ui::Color::rgb(180, 35, 24))),
                    ..Default::default()
                },
            )?;
        }
        for (part, id) in [
            (&mut self.first, "first"),
            (&mut self.collapsed, "collapsed"),
            (&mut self.middle, "middle"),
            (&mut self.last, "last"),
        ] {
            part.configure(theme);
            part.automation_id(id);
        }
        for (part, id, label, href) in [
            (&mut self.home, "home", "Home", "#home"),
            (&mut self.docs, "docs", "Components", "#components"),
        ] {
            let output = events.clone();
            part.configure(
                ctx,
                theme,
                BreadcrumbLinkProps {
                    label,
                    href: Some(href),
                    ..Default::default()
                },
                BreadcrumbLinkEvents::new(move |href, _| {
                    output.set(format!("{}{href};", output.get_ref()));
                    Ok(())
                }),
            )?;
            part.automation_id(id);
        }
        for part in [&mut self.sep1, &mut self.sep2, &mut self.sep3] {
            part.configure(ctx)?;
        }
        self.sep1.automation_id("sep1");
        self.sep2.automation_id("sep2");
        self.sep3.automation_id("sep3");
        self.more.configure(ctx)?;
        self.more.automation_id("more");
        self.page.configure(
            ctx,
            theme,
            BreadcrumbPageProps {
                label: "Breadcrumb",
                ..Default::default()
            },
        )?;
        self.page.automation_id("page");
        Ok(())
    }
}
#[component(hierarchy:root {list {first {placeholder} separator last {page}}})]
pub struct Custom {
    #[child]
    pub root: Breadcrumb,
    #[child]
    pub list: BreadcrumbList,
    #[child]
    pub first: BreadcrumbItem,
    #[child]
    pub placeholder: BreadcrumbLink,
    #[child]
    pub separator: BreadcrumbSeparator<Text>,
    #[child]
    pub last: BreadcrumbItem,
    #[child]
    pub page: BreadcrumbPage,
}
impl Custom {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(Some("Library location"));
        self.root.width(pct(100.0)).automation_id("custom");
        self.list.configure(ctx, theme)?;
        self.list.width(pct(100.0)).automation_id("custom-list");
        self.first.configure(theme);
        self.last.configure(theme);
        self.placeholder.configure(
            ctx,
            theme,
            BreadcrumbLinkProps {
                label: "Library",
                ..Default::default()
            },
            Default::default(),
        )?;
        self.placeholder.automation_id("placeholder");
        self.separator.configure_custom();
        self.separator.content.text("/".to_owned());
        self.page.configure(
            ctx,
            theme,
            BreadcrumbPageProps {
                label: "Documentation",
                ..Default::default()
            },
        )?;
        self.page.automation_id("custom-page");
        Ok(())
    }
}
#[component(hierarchy:root {heading trail custom status}, initialize:initialize)]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    pub heading: Text,
    #[child]
    pub trail: Trail,
    #[child]
    pub custom: Custom,
    #[child]
    pub status: Text,
    #[default(State::new(String::new()))]
    pub events: State<String>,
}
impl Scene {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.configure(ctx, &theme)
    }
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui::errors::Result<()> {
        // Match the browser fixture's explicit body declarations; Rect's native default row
        // and Text's primitive defaults are not the authored HTML column/14px body styles.
        let tokens = theme.tokens.clone();
        ctx.provide_text_style(
            self.id(),
            gfx_ui::var::Derived::computed_eq([tokens.dependency()], move || {
                gfx_ui::text::TextStyle {
                    family: Some(FONT_FAMILY),
                    font_size: Some(14.0),
                    line_height: Some(20.0.into()),
                    color: Some(gfx_ui::Brush::Solid(tokens.get_val().foreground)),
                    ..Default::default()
                }
            }),
        )?;
        self.root
            .flex_direction(flex_column())
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(24.0))
            .color(theme.tokens.get_val().background)
            .align_items(align_start());
        self.heading
            .text("Breadcrumb".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .automation_id("heading");
        self.heading.wrap(TextWrap::None);
        self.trail.width(pct(100.0));
        self.trail.configure(ctx, theme, &self.events)?;
        self.custom.width(pct(100.0));
        self.custom.configure(ctx, theme)?;
        self.status
            .text("Ready".to_owned())
            .automation_id("status")
            .semantic_value(&self.events);
        Ok(())
    }
}

impl gfx_ui::build::WidgetInit for Scene {
    type Args<'a> = ();
}
