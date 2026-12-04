use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps},
    button::{Button, ButtonEvents, ButtonProps, ButtonSize},
    card::{Card, CardDescription, CardHeader, CardProps, CardSectionProps, CardTitle},
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::{State, StateCell},
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    prose::{InlineContent, InlineLink, InlineNode, InlineText, InlineWidget, TextLinkEvents},
    theme::Theme,
};

#[component(hierarchy:root {card {header {title {heading} description {summary}}}})]
pub struct InlineCard {
    #[child]
    pub root: LayoutDirectionProvider<Rect>,
    #[child]
    card: Card,
    #[child]
    header: CardHeader,
    #[child]
    title: CardTitle,
    #[child]
    description: CardDescription,
    #[child]
    heading: InlineText,
    #[child]
    summary: InlineText,
    #[default(StateCell::new(0))]
    activations: StateCell<u32>,
    #[default(State::new("0".to_owned()))]
    activation_label: State<String>,
}

fn link(id: &str, label: &str) -> InlineNode {
    InlineNode::Link(InlineLink {
        id: id.to_owned(),
        href: Some(format!("#{id}")),
        accessible_name: None,
        children: vec![InlineNode::text(label)],
    })
}

impl InlineCard {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        direction: LayoutDirection,
        links: bool,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        theme.provide_window_text_style(ctx)?;
        self.root.configure(ctx, direction)?;
        self.root.width(pct(100.)).pad(px(24.));
        self.root
            .automation_id("counter")
            .semantic_value(&self.activation_label);
        self.card.configure(ctx, theme, CardProps::default())?;
        self.card.width(pct(100.)).automation_id("card");
        self.header
            .configure(ctx, theme, CardSectionProps::default())?;
        self.title.configure(ctx, theme)?;
        self.title.automation_id("title");
        self.description.configure(ctx, theme)?;
        self.description.automation_id("description");

        let badge_theme = theme.clone();
        self.heading.configure_with_widgets(
            ctx,
            theme,
            None,
            InlineContent::new([
                InlineNode::text("Market is "),
                InlineNode::Widget("badge".into()),
                InlineNode::text(" and updating"),
            ])?,
            TextLinkEvents::default(),
            [InlineWidget::with_text_baseline::<Badge, _>(
                "badge",
                move |badge, _| {
                    badge.configure(
                        &badge_theme,
                        BadgeProps {
                            label: "Active",
                            ..Default::default()
                        },
                    )?;
                    badge.automation_id("badge");
                    Ok(())
                },
                |badge| Some(badge.label.as_ref()),
            )],
        )?;

        let mut nodes = Vec::new();
        if links {
            nodes.extend([link("before", "Before"), InlineNode::text(" ")]);
        }
        nodes.extend([
            InlineNode::text("Choose "),
            InlineNode::Widget("apply".into()),
            InlineNode::text(" to continue"),
        ]);
        if links {
            nodes.extend([InlineNode::text(" "), link("after", "After")]);
        }
        let button_theme = theme.clone();
        let count = self.activations.clone();
        let label = self.activation_label.clone();
        self.summary.configure_with_widgets(
            ctx,
            theme,
            None,
            InlineContent::new(nodes)?,
            TextLinkEvents::new(|_, _| Ok(())),
            [InlineWidget::with_text_baseline::<Button, _>(
                "apply",
                move |button, ctx| {
                    button.configure(
                        ctx,
                        &button_theme,
                        ButtonProps {
                            label: "Apply",
                            size: ButtonSize::Xs,
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            let next = count.get_val() + 1;
                            count.set_if_changed(next);
                            label.set_if_changed(next.to_string());
                            Ok(())
                        }),
                    )?;
                    button.automation_id("apply");
                    Ok(())
                },
                |button| Some(button.label.as_ref()),
            )],
        )?;
        Ok(())
    }
}
