//! A caller-authored style that reads the nearest named native CardHeader.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    card::{
        Card, CardAction, CardHeader, CardHeaderInlineSize, CardProps, CardSectionProps, CardTitle,
        use_card_header_inline_size,
    },
    gfx_ui::{
        Brush, Color,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        lib::taffy::LengthPercentage,
        macros::component,
        prelude::*,
        var::{Derived, DerivedCell, StateCell},
    },
    theme::Theme,
};
use serde_json::Value;

#[component(hierarchy:root {
    controls { reset compact }
    card { header { title { heading } action { marker } } }
}, prepare:prepare)]
pub(super) struct ContainerDemo {
    #[child]
    root: Rect,
    #[child]
    controls: Rect,
    #[child]
    reset: Button,
    #[child]
    compact: Button,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    heading: Text,
    #[child]
    action: CardAction,
    #[child]
    marker: Rect,
    #[default(None)]
    query: Option<CardHeaderInlineSize>,
    #[default(None)]
    padding: Option<DerivedCell<LengthPercentage>>,
    #[default(None)]
    fill: Option<Derived<Brush>>,
    #[default(None)]
    measured: Option<DerivedCell<f32>>,
}

impl ContainerDemo {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        node: &Value,
        prefix: &str,
    ) -> gfx_ui::errors::Result<()> {
        let id = |name: &str| format!("{prefix}-query-{name}");
        self.root
            .width(px(node["width"].as_f64().unwrap() as f32))
            .flex_direction(flex_column())
            .gap(px(16.0))
            .automation_id(id("scene"));
        self.controls
            .flex_direction(flex_row())
            .gap(px(6.0))
            .automation_id(id("controls"));
        self.card.configure(ctx, theme, CardProps::default())?;
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;
        self.title.configure(ctx, theme)?;
        self.action.configure(ctx, theme)?;
        self.card.automation_id(id("card"));
        self.header.automation_id(id("header"));
        self.title.automation_id(id("title"));
        self.action.automation_id(id("action"));
        self.heading
            .text(node["title"].as_str().unwrap().to_owned());

        let override_padding = StateCell::<Option<f32>>::new(None);
        let normal = self.header.resolved_spacing();
        let source = override_padding.clone();
        let padding =
            DerivedCell::computed_eq([source.dependency(), normal.dependency()], move || {
                LengthPercentage::length(source.get_val().unwrap_or_else(|| normal.get_val()))
            });
        self.header.pad_left(&padding).pad_right(&padding);
        self.padding = Some(padding);

        let query = use_card_header_inline_size(ctx, self.marker.as_ref())?;
        let width = query.source().clone();
        let current = width.clone();
        let breakpoint = node["breakpoint"].as_f64().unwrap() as f32;
        let fill = Derived::computed_eq([width.dependency()], move || {
            Brush::Solid(
                if current.get_val().is_some_and(|width| width >= breakpoint) {
                    Color::rgba(22, 163, 74, 1.0)
                } else {
                    Color::rgba(100, 116, 139, 1.0)
                },
            )
        });
        let measured = DerivedCell::computed_eq([width.dependency()], move || {
            width.get_val().unwrap_or(-1.0)
        });
        self.marker
            .width(px(24.0))
            .height(px(20.0))
            .color(&fill)
            .automation_id(id("marker"))
            .semantic_value(&measured);
        self.query = Some(query);
        self.fill = Some(fill);
        self.measured = Some(measured);

        let value = node["padding"].as_f64().unwrap() as f32;
        for (button, key, label, value) in [
            (&mut self.reset, "theme", "Theme padding".to_owned(), None),
            (
                &mut self.compact,
                "compact",
                format!("{value}px padding"),
                Some(value),
            ),
        ] {
            let state = override_padding.clone();
            button.configure(
                ctx,
                theme,
                ButtonProps {
                    label: &label,
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    ..Default::default()
                },
                ButtonEvents::new(move |_| {
                    state.set_if_changed(value);
                    Ok(())
                }),
            )?;
            button.automation_id(id(key));
        }
        Ok(())
    }

    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui::errors::Result<()> {
        if let Some(query) = &self.query {
            query.prepare(ctx)?;
        }
        Ok(())
    }
}
