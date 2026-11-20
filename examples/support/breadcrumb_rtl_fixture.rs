//! Shared native scene for visual and layout checks of CSS direction inheritance.
use gfx_ui_shadcn::{
    breadcrumb::{
        Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbLinkRenderProps, BreadcrumbList,
        BreadcrumbPage, BreadcrumbSeparator,
    },
    data::SourceElement,
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        self, Color,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Svg, SvgDocument},
        ids::ElementId,
        interaction::ActivationKeys,
        layout::StyleExt,
        macros::component,
        prelude::*,
        props::BorderRadius,
        semantics::SemanticRole,
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{Mode, Theme},
};

const CUSTOM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 14 14"><rect x="2" y="3" width="3" height="8" fill="#157b53"/></svg>"##;

#[component(hierarchy:root {list {item {first second} separator custom last {page}}})]
pub struct Trail {
    #[child]
    root: Breadcrumb,
    #[child]
    pub list: BreadcrumbList,
    #[child]
    item: BreadcrumbItem,
    #[child]
    first: BreadcrumbLink<Rect>,
    #[child]
    second: BreadcrumbLink<Rect>,
    #[child]
    separator: BreadcrumbSeparator,
    #[child]
    custom: BreadcrumbSeparator<Svg>,
    #[child]
    last: BreadcrumbItem,
    #[child]
    page: BreadcrumbPage<Rect>,
}

impl Trail {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        name: &str,
        width: f32,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(Some(name));
        self.root.width(px(width)).automation_id(name);
        self.list.configure(ctx, theme)?;
        self.list.width(pct(100.0));
        self.item.configure(theme);
        self.last.configure(theme);
        for (link, width, color, label) in [
            (&mut self.first, 25.0, Color::rgb(180, 35, 24), "first"),
            (&mut self.second, 27.0, Color::rgb(23, 92, 211), "second"),
        ] {
            let name = format!("{name} {label}");
            link.root
                .width(px(width))
                .height(px(20.0))
                .color(color)
                .border_radius(BorderRadius::all(2.0))
                .semantic_role(SemanticRole::Link)
                .semantic_url(format!("#{label}"))
                .accessible_name(name.clone())
                .automation_id(name);
            link.root
                .interaction_handle()
                .set_activation_keys(ActivationKeys::Enter);
            link.root.on_activated(ctx, |_| Ok(()));
            link.configure_render(
                ctx,
                theme,
                BreadcrumbLinkRenderProps {
                    element: Some(SourceElement::Link),
                    ..Default::default()
                },
            )?;
        }
        self.separator.configure(ctx)?;
        self.custom.configure_custom();
        self.custom
            .content
            .document(SvgDocument::parse(CUSTOM, Color::BLACK)?)
            .width(px(14.0))
            .height(px(14.0));
        self.page
            .configure_custom(ctx, theme, format!("{name} current"))?;
        self.page
            .width(px(44.0))
            .height(px(20.0))
            .automation_id(format!("{name} current"));
        self.page
            .content
            .width(pct(100.0))
            .height(pct(100.0))
            .color(Color::rgb(101, 117, 139))
            .border_radius(BorderRadius::all(2.0));
        Ok(())
    }

    pub fn probes(&self) -> [(&'static str, ElementId); 8] {
        [
            ("list", self.list.id()),
            ("item", self.item.id()),
            ("first", self.first.id()),
            ("second", self.second.id()),
            ("default", self.separator.id()),
            ("custom", self.custom.id()),
            ("last", self.last.id()),
            ("page", self.page.id()),
        ]
    }
}

#[component(hierarchy:root {inherited nested}, initialize:initialize)]
pub struct Scene {
    #[child]
    root: LayoutDirectionProvider<DirectionProvider<Rect>>,
    #[child]
    pub inherited: Trail,
    #[child]
    pub nested: LayoutDirectionProvider<Trail>,
    #[default(StateCell::new(LayoutDirection::Ltr))]
    pub css: StateCell<LayoutDirection>,
    #[default(StateCell::new(Direction::Ltr))]
    pub context: StateCell<Direction>,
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
        let width = std::env::var("SHADCN_TRAIL_WIDTH")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(168.0);
        if std::env::var("SHADCN_DIRECTION").as_deref() == Ok("rtl") {
            self.css.set(LayoutDirection::Rtl);
        }
        self.configure(ctx, &theme, width)
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        trail_width: f32,
    ) -> gfx_ui::errors::Result<()> {
        self.root.configure(ctx, &self.css)?;
        self.root.root.configure(ctx, Some(&self.context))?;
        self.root
            .root
            .root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .pad(px(20.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.inherited
            .configure(ctx, theme, "inherited", trail_width)?;
        self.nested.configure(ctx, LayoutDirection::Ltr)?;
        self.nested
            .root
            .configure(ctx, theme, "nested-ltr", trail_width)?;
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
}
