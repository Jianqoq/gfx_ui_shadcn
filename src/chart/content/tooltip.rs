use super::{
    ChartIndicator, ChartTooltipData, ChartTooltipOptions,
    payload::{Marker, Row, tooltip},
};
use crate::{
    bindings::Bindings,
    chart::ChartStyle,
    retained_collection::{CollectionItem, RetainedCollection},
    theme::{FONT_FAMILY, Theme, alpha},
};
use gfx_ui::{
    Brush, Color,
    build::{BuildContext, Widget},
    elements::{DynChildren, Rect, Svg, SvgDocument, Text},
    interaction::PointerEvents,
    layout::StyleExt,
    lib::taffy::{Dimension, Display, LengthPercentageAuto},
    macros::component,
    prelude::*,
    props::{BorderRadius, BorderStyle, BorderWidths, RectShadow, RectShadowLayer},
    semantics::SemanticRole,
    text::{Family, TextWeight, TextWrap},
    var::{Derived, State},
};

#[component(hierarchy:root {content})]
pub struct ChartTooltip {
    #[child]
    pub root: Rect,
    #[child]
    pub content: ChartTooltipContent,
}

impl ChartTooltip {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: &ChartStyle,
        data: &State<ChartTooltipData>,
        options: ChartTooltipOptions,
    ) -> gfx_ui::errors::Result<()> {
        self.root.set_pointer_events(PointerEvents::None);
        self.root
            .flex_direction(flex_column())
            .align_items(align_start());
        self.content.configure(ctx, style, data, options)
    }
}

#[component(hierarchy:root {heading rows},initialize:initialize)]
pub struct ChartTooltipContent {
    #[child]
    pub root: Rect,
    #[child]
    pub heading: Text,
    #[child]
    pub rows: DynChildren,
    #[default(Bindings::default())]
    bindings: Bindings,
    #[default(None)]
    collection: Option<RetainedCollection<Row>>,
}

impl ChartTooltipContent {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: &ChartStyle,
        data: &State<ChartTooltipData>,
        options: ChartTooltipOptions,
    ) -> gfx_ui::errors::Result<()> {
        ctx.validate_owner(self.id())?;
        self.bindings.clear();
        let input = data.clone();
        let config = style.config.clone();
        let b = &self.bindings;
        let model = b.value([input.dependency(), config.dependency()], move || {
            tooltip(&config.get_ref(), &input.get_ref(), &options)
        });
        let m = model.clone();
        let visible = b.cell([m.dependency()], move || m.get().visible);
        let m = model.clone();
        let accessibility = b.value([m.dependency()], move || m.get().text());
        let tokens = style.theme.tokens.clone();
        let bg = tokens.clone();
        let border = tokens.clone();
        self.root
            .visible(&visible)
            .display(&b.cell([visible.dependency()], move || {
                if visible.get_val() {
                    flex()
                } else {
                    Display::None
                }
            }))
            .flex_direction(flex_column())
            .align_items(align_stretch())
            .min_width(px(128.0))
            .pad_left(px(10.0))
            .pad_right(px(10.0))
            .pad_top(px(6.0))
            .pad_bottom(px(6.0))
            .gap(px(6.0))
            .color(b.value([bg.dependency()], move || {
                Brush::Solid(bg.get_val().background)
            }))
            .border_color(b.value([border.dependency()], move || {
                Brush::Solid(alpha(border.get_val().border, 0.5))
            }))
            .border_widths(BorderWidths::all(1.0))
            .border_radius(BorderRadius::all(8.0))
            .shadows(vec![
                RectShadowLayer::new(
                    RectShadow::new(0.0, 8.0, 5.0).outer().spread(-6.0),
                    Color::rgba(0, 0, 0, 0.10),
                ),
                RectShadowLayer::new(
                    RectShadow::new(0.0, 20.0, 12.5).outer().spread(-5.0),
                    Color::rgba(0, 0, 0, 0.10),
                ),
            ])
            .semantic_role(SemanticRole::Group)
            .accessible_name("Chart tooltip")
            .semantic_value(&accessibility);
        let m = model.clone();
        let heading = b.value([m.dependency()], move || m.get().heading.clone());
        let text_color = b.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().foreground)
        });
        label(
            &mut self.heading,
            b,
            heading.as_state(),
            &text_color,
            TextWeight::MEDIUM,
            16.0,
        );
        self.rows
            .flex_direction(flex_column())
            .align_items(align_stretch())
            .gap(px(6.0));
        let items = b.value([model.dependency()], move || model.get().rows.clone());
        self.collection.take();
        let theme = style.theme.clone();
        self.collection = Some(RetainedCollection::mount::<TooltipRow>(
            ctx,
            &mut self.rows,
            items.as_state().clone(),
            std::rc::Rc::new(|left, right| left.icon() == right.icon()),
            move |row, _, item| row.bind(&theme, item),
        )?);
        Ok(())
    }
}

#[component(hierarchy:root {indicator icon text {name_group {heading name} value}},initialize:initialize)]
struct TooltipRow {
    #[child]
    root: Rect,
    #[child]
    indicator: Rect,
    #[child]
    icon: Svg,
    #[child]
    text: Rect,
    #[child]
    name_group: Rect,
    #[child]
    heading: Text,
    #[child]
    name: Text,
    #[child]
    value: Text,
    #[default(Bindings::default())]
    bindings: Bindings,
}

impl TooltipRow {
    fn initialize(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        self.bindings.attach(ctx, self.id())
    }

    fn bind(&mut self, theme: &Theme, item: CollectionItem<Row>) -> gfx_ui::errors::Result<()> {
        let row = item.value;
        let b = &self.bindings;
        let v = row.clone();
        let nested = b.cell([v.dependency()], move || v.get_ref().nested);
        let v = row.clone();
        let swatch = b.cell([v.dependency()], move || match v.get_ref().marker {
            Some(Marker::Swatch(kind, color)) => Some((kind, color)),
            _ => None,
        });
        let kind = {
            let s = swatch.clone();
            b.cell([s.dependency()], move || s.get_val().map(|(kind, _)| kind))
        };
        let v = kind.clone();
        self.root
            .flex_direction(flex_row())
            .align_items(&b.cell([v.dependency()], move || {
                if v.get_val().unwrap_or_default() == ChartIndicator::Dot {
                    align_center()
                } else {
                    align_stretch()
                }
            }))
            .gap(px(8.0));
        let v = kind.clone();
        let pad = nested.clone();
        let margin = b.cell([v.dependency(), pad.dependency()], move || {
            if v.get_val() == Some(ChartIndicator::Dashed) && pad.get_val() {
                LengthPercentageAuto::length(2.0)
            } else {
                LengthPercentageAuto::length(0.0)
            }
        });
        let v = kind.clone();
        let s = swatch.clone();
        let color = b.value([s.dependency()], move || {
            Brush::Solid(s.get_val().map_or(Color::TRANSPARENT, |(_, c)| c))
        });
        let s = swatch.clone();
        self.indicator
            .display(&b.cell([v.dependency()], move || {
                if v.get_val().is_some() {
                    flex()
                } else {
                    Display::None
                }
            }))
            .color(b.value([s.dependency()], move || {
                Brush::Solid(match s.get_val() {
                    Some((ChartIndicator::Dot | ChartIndicator::Line, color)) => color,
                    _ => Color::TRANSPARENT,
                })
            }))
            .border_color(&color)
            .border_radius(BorderRadius::all(2.0))
            .flex_shrink(0.0)
            .margin_top(&margin)
            .margin_bottom(&margin);
        let v = kind.clone();
        self.indicator
            .width(&b.cell([v.dependency()], move || {
                Dimension::length(match v.get_val() {
                    Some(ChartIndicator::Line) => 4.0,
                    Some(ChartIndicator::Dashed) => 2.0,
                    _ => 10.0,
                })
            }))
            .border_style(BorderStyle::Dashed);
        let v = kind.clone();
        self.indicator
            .border_widths(&b.cell([v.dependency()], move || {
                BorderWidths::all(if v.get_val() == Some(ChartIndicator::Dashed) {
                    1.0
                } else {
                    0.0
                })
            }));
        let v = kind.clone();
        self.indicator.height(&b.cell([v.dependency()], move || {
            if v.get_val() == Some(ChartIndicator::Dot) {
                Dimension::length(10.0)
            } else {
                Dimension::auto()
            }
        }));
        self.indicator.exclude_from_semantics();
        let tokens = theme.tokens.clone();
        let t = tokens.clone();
        let foreground = b.cell([t.dependency()], move || t.get_val().muted_foreground);
        let image = row
            .get_ref()
            .icon()
            .map(|svg| SvgDocument::parse(svg, foreground.get_val()))
            .transpose()?;
        self.icon
            .display(if image.is_some() {
                flex()
            } else {
                Display::None
            })
            .current_color(&foreground)
            .width(px(10.0))
            .height(px(10.0))
            .flex_shrink(0.0);
        if let Some(image) = image {
            self.icon.document(image);
        }
        self.icon.exclude_from_semantics();
        self.text
            .flex_grow(1.0)
            .align_self(Some(align_stretch()))
            .flex_direction(flex_row())
            .justify_content(justify_space_between())
            .align_items(&b.cell([nested.dependency()], move || {
                if nested.get_val() {
                    align_end()
                } else {
                    align_center()
                }
            }));
        self.name_group.flex_direction(flex_column()).gap(px(6.0));
        let t = foreground.clone();
        let muted = b.value([t.dependency()], move || Brush::Solid(t.get_val()));
        let normal = b.value([tokens.dependency()], move || {
            Brush::Solid(tokens.get_val().foreground)
        });
        let field = |pick: fn(&Row) -> &Option<String>| {
            let v = row.clone();
            b.value([v.dependency()], move || pick(&v.get_ref()).clone())
        };
        label(
            &mut self.heading,
            b,
            field(|row| &row.heading).as_state(),
            &normal,
            TextWeight::MEDIUM,
            12.0,
        );
        label(
            &mut self.name,
            b,
            field(|row| &row.name).as_state(),
            &muted,
            TextWeight::NORMAL,
            12.0,
        );
        label(
            &mut self.value,
            b,
            field(|row| &row.value).as_state(),
            &normal,
            TextWeight::MEDIUM,
            12.0,
        );
        self.value.family(Family::Monospace);
        Ok(())
    }
}

fn label(
    text: &mut Text,
    bindings: &Bindings,
    source: &State<Option<String>>,
    color: &Derived<Brush>,
    weight: TextWeight,
    line_height: f32,
) {
    let s = source.clone();
    let value = source.clone();
    text.display(&bindings.cell([s.dependency()], move || {
        if s.get_ref().is_some() {
            flex()
        } else {
            Display::None
        }
    }))
    .text(bindings.value([value.dependency()], move || {
        value.get_ref().clone().unwrap_or_default()
    }))
    .color(color)
    .family(FONT_FAMILY)
    .font_size(12.0)
    .line_height(line_height)
    .weight(weight)
    .wrap(TextWrap::None);
}
