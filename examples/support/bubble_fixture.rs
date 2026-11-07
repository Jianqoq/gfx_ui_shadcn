//! Shared native Bubble scene: the same authored tree is used in tests and a real window.
use gfx_ui_shadcn::{
    bubble::*,
    gfx_ui::{
        self,
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
        text::{TextStyle, TextWeight},
    },
    style::Style,
    theme::{Mode, Theme},
};
#[component(hierarchy:root {heading group})]
pub struct Scene {
    #[child]
    pub root: Rect,
    #[child]
    heading: Text,
    #[child]
    pub group: BubbleGroup,
}
#[component(hierarchy:root {content {label} reactions {reaction_label}})]
pub struct Row {
    #[child]
    pub root: Bubble,
    #[child]
    pub content: BubbleContent,
    #[child]
    label: Text,
    #[child]
    pub reactions: BubbleReactions,
    #[child]
    reaction_label: Text,
}
pub const VARIANTS: [(BubbleVariant, &str); 7] = [
    (BubbleVariant::Default, "default"),
    (BubbleVariant::Secondary, "secondary"),
    (BubbleVariant::Muted, "muted"),
    (BubbleVariant::Tinted, "tinted"),
    (BubbleVariant::Outline, "outline"),
    (BubbleVariant::Ghost, "ghost"),
    (BubbleVariant::Destructive, "destructive"),
];
impl Scene {
    pub fn configure(
        &mut self,
        ctx: &mut BuildContext,
        style: Style,
        mode: Mode,
    ) -> gfx_ui::errors::Result<()> {
        let theme = Theme::new(mode, style);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start());
        self.root.color(
            theme
                .tokens
                .map_state(|t| gfx_ui::Brush::Solid(t.background)),
        );
        theme.provide_text_style(ctx, self.root.id())?;
        self.heading
            .text("Bubbles".to_owned())
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight(500));
        self.group.configure(ctx)?;
        self.group.width(px(520.0)).automation_id("group");
        for (i, (variant, name)) in VARIANTS.into_iter().enumerate() {
            for (align, align_name) in [(BubbleAlign::Start, "start"), (BubbleAlign::End, "end")] {
                let theme = theme.clone();
                self.group
                    .root
                    .handle()
                    .push_with(move |row: &mut Box<Row>, ctx| {
                        let id = format!("{name}-{align_name}");
                        row.root.configure(
                            ctx,
                            BubbleProps {
                                variant,
                                align,
                                ..Default::default()
                            },
                        )?;
                        row.root.automation_id(&id);
                        row.content.configure(ctx, &theme)?;
                        row.content.automation_id(format!("{id}-content"));
                        row.label.text(format!("{name} / {align_name}"));
                        row.reactions.configure(
                            ctx,
                            &theme,
                            BubbleReactionsProps {
                                side: if i == 0 {
                                    BubbleSide::Top
                                } else {
                                    BubbleSide::Bottom
                                },
                                align,
                                ..Default::default()
                            },
                        )?;
                        row.reactions
                            .visible(i < 2)
                            .automation_id(format!("{id}-reactions"));
                        row.reaction_label.text("+2".to_owned());
                        Ok(())
                    })
                    .map_err(anyhow::Error::from)?;
            }
        }
        // Body metrics are fixture declarations; component Content supplies source text-sm/relaxed.
        ctx.provide_text_style(
            self.root.id(),
            theme.tokens.map_state(|t| TextStyle {
                family: Some(gfx_ui_shadcn::theme::FONT_FAMILY),
                font_size: Some(14.0),
                line_height: Some(20.0.into()),
                color: Some(gfx_ui::Brush::Solid(t.foreground)),
                ..Default::default()
            }),
        )?;
        Ok(())
    }
}
