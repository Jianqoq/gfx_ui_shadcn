use gfx_ui_shadcn::{
    breadcrumb::{
        Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbLinkEvents, BreadcrumbLinkProps,
        BreadcrumbList, BreadcrumbPage, BreadcrumbPageProps,
    },
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    theme::Theme,
};

#[component(hierarchy:root {list {item {part}}})]
pub struct Trail<W: Widget + StyleExt + 'static> {
    #[child]
    pub root: Breadcrumb,
    #[child]
    pub list: BreadcrumbList,
    #[child]
    pub item: BreadcrumbItem,
    #[child]
    pub part: W,
}

impl<W: Widget + StyleExt + 'static> Trail<W> {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.root.configure(None);
        self.root.flex_shrink(0.0);
        self.list.configure(ctx, theme)?;
        self.item.configure(theme);
        self.item.min_width(px(0.));
        Ok(())
    }
}

#[component(hierarchy:root {link page})]
pub struct Trails {
    #[child]
    pub root: Rect,
    #[child]
    pub link: Trail<BreadcrumbLink>,
    #[child]
    pub page: Trail<BreadcrumbPage>,
}

impl Trails {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        text: &str,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(8.));
        theme.provide_text_style(ctx, self.id())?;
        self.link.configure(ctx, theme)?;
        self.link.part.configure(
            ctx,
            theme,
            BreadcrumbLinkProps {
                label: text,
                href: Some("#document"),
                ..Default::default()
            },
            BreadcrumbLinkEvents::new(|_, _| Ok(())),
        )?;
        self.page.configure(ctx, theme)?;
        self.page.part.configure(
            ctx,
            theme,
            BreadcrumbPageProps {
                label: text,
                ..Default::default()
            },
        )?;
        // Keep the authored CSS min-width override after the part's defaults.
        self.link.part.min_width(px(0.));
        self.page.part.min_width(px(0.));
        Ok(())
    }
}
