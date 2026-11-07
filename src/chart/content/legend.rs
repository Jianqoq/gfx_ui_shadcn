use super::{
    ChartLegendOptions, ChartPayload,
    payload::{Marker, Row, legend_rows},
};
use crate::{
    bindings::Bindings,
    chart::ChartStyle,
    retained_collection::{CollectionItem, RetainedCollection},
    theme::FONT_FAMILY,
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    layout::StyleExt,
    lib::taffy::Display,
    macros::component,
    prelude::*,
    props::BorderRadius,
    semantics::SemanticRole,
    var::State,
};

#[component(hierarchy:root {content})]
pub struct ChartLegend {
    #[child]
    pub root: Rect,
    #[child]
    pub content: ChartLegendContent,
}

impl ChartLegend {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: &ChartStyle,
        payload: &State<Vec<ChartPayload>>,
        options: ChartLegendOptions,
    ) -> gfx_ui::errors::Result<()> {
        self.root.width(pct(100.0)).flex_direction(flex_column());
        self.content.configure(ctx, style, payload, options)
    }
}

#[component(hierarchy:root {items},initialize:initialize)]
pub struct ChartLegendContent {
    #[child]
    pub root: Rect,
    #[child]
    pub items: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    rows: Option<RetainedCollection<Row>>,
}

impl ChartLegendContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: &ChartStyle,
        payload: &State<Vec<ChartPayload>>,
        options: ChartLegendOptions,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        self.bindings.clear();
        let top = options.at_top;
        let config = style.config.clone();
        let entries = payload.clone();
        let rows = self
            .bindings
            .value([config.dependency(), entries.dependency()], move || {
                legend_rows(&config.get_ref(), &entries.get_ref(), &options)
            });
        let source = payload.clone();
        self.root
            .width(pct(100.0))
            .display(&self.bindings.cell([source.dependency()], move || {
                if source.get_ref().is_empty() {
                    Display::None
                } else {
                    flex()
                }
            }))
            .pad_top(px(if top { 0.0 } else { 12.0 }))
            .pad_bottom(px(if top { 12.0 } else { 0.0 }))
            .semantic_role(SemanticRole::Group)
            .accessible_name("Chart legend");
        self.items
            .width(pct(100.0))
            .flex_direction(flex_row())
            .justify_content(justify_center())
            .align_items(align_center())
            .gap(px(16.0));
        self.rows.take();
        let theme = style.theme.clone();
        self.rows = Some(RetainedCollection::mount::<LegendRow>(
            ctx,
            &mut self.items,
            rows.as_state().clone(),
            std::rc::Rc::new(|left, right| left.icon() == right.icon()),
            move |row, _, item| row.bind(&theme, item),
        )?);
        Ok(())
    }
}

#[component(hierarchy:root {swatch icon label},initialize:initialize)]
struct LegendRow {
    #[child]
    root: Rect,
    #[child]
    swatch: Rect,
    #[child]
    icon: Svg,
    #[child]
    label: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl LegendRow {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    fn bind(
        &mut self,
        theme: &crate::theme::Theme,
        item: CollectionItem<Row>,
    ) -> gfx_ui::errors::Result<()> {
        let row = item.value;
        let b = &self.bindings;
        let v = row.clone();
        let color = b.value([v.dependency()], move || {
            Brush::Solid(match v.get_ref().marker {
                Some(Marker::Swatch(_, color)) => color,
                _ => Color::TRANSPARENT,
            })
        });
        let tokens = theme.tokens.clone();
        let foreground = b.cell([tokens.dependency()], move || {
            tokens.get_val().muted_foreground
        });
        let image = row
            .get_ref()
            .icon()
            .map(|svg| SvgDocument::parse(svg, foreground.get_val()))
            .transpose()?;
        let use_icon = image.is_some();
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(6.0));
        self.swatch
            .display(if use_icon { Display::None } else { flex() })
            .width(px(8.0))
            .height(px(8.0))
            .flex_shrink(0.0)
            .color(&color)
            .border_radius(BorderRadius::all(2.0));
        self.swatch.exclude_from_semantics();
        self.icon
            .display(if use_icon { flex() } else { Display::None })
            .width(px(12.0))
            .height(px(12.0))
            .flex_shrink(0.0)
            .current_color(&foreground);
        if let Some(image) = image {
            self.icon.document(image);
        }
        self.icon.exclude_from_semantics();
        let tokens = theme.tokens.clone();
        let label_color = b.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().foreground)
        });
        let v = row.clone();
        self.label
            .display(&b.cell([v.dependency()], move || {
                if v.get_ref().name.is_some() {
                    flex()
                } else {
                    Display::None
                }
            }))
            .text(b.value([row.dependency()], move || {
                row.get_ref().name.clone().unwrap_or_default()
            }))
            .color(&label_color)
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(16.0);
        Ok(())
    }
}
