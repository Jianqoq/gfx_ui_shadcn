//! In-window sizing check for the actual native reaction and button roots.
use super::fixture;
use gfx_ui_shadcn::{
    bubble::{Bubble, BubbleContent, BubbleProps, BubbleReactions, BubbleReactionsProps},
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        automation::AutomationScenario,
        build::{BuildContext, Widget},
        elements::{DynChildren, Text},
        layout::StyleExt,
        macros::component,
        prelude::*,
    },
    style::Style,
    theme::{Mode, Theme},
};
use std::time::Duration;

#[component(hierarchy: root {content {text} reactions {wrapper}})]
struct Row {
    #[child]
    root: Bubble,
    #[child]
    content: BubbleContent,
    #[child]
    text: Text,
    #[child]
    reactions: BubbleReactions,
    #[child]
    wrapper: DynChildren,
}

pub fn requested() -> bool {
    std::env::var_os("SHADCN_CAPTURE_BUBBLE_REACTION_PADDING").is_some()
}

pub fn configure(
    scene: &mut fixture::Scene,
    ctx: &mut BuildContext,
    style: Style,
    mode: Mode,
) -> gfx_ui::errors::Result<()> {
    let theme = Theme::new(mode, style);
    scene
        .root
        .width(pct(100.))
        .height(pct(100.))
        .pad(px(32.))
        .flex_direction(flex_column())
        .align_items(align_start());
    theme.provide_text_style(ctx, scene.root.id())?;
    scene.root.color(
        theme
            .tokens
            .map_state(|t| gfx_ui::Brush::Solid(t.background)),
    );
    scene.group.configure(ctx)?;
    scene.group.width(px(260.)).gap(px(48.));
    for (has_button, id) in [(false, "passive-reaction"), (true, "button-reaction")] {
        let theme = theme.clone();
        scene
            .group
            .root
            .handle()
            .push_with::<Row, _>(move |row, ctx| {
                row.root.configure(ctx, BubbleProps::default())?;
                row.content.configure(ctx, &theme)?;
                row.text.text("Reply to a message".to_owned());
                row.reactions
                    .configure(ctx, &theme, BubbleReactionsProps::default())?;
                row.reactions.automation_id(id);
                row.wrapper.width(px(36.)).height(px(24.));
                let children = row.wrapper.handle();
                if has_button {
                    children
                        .push_with::<Button, _>(move |button, ctx| {
                            button.configure(
                                ctx,
                                &theme,
                                ButtonProps {
                                    label: "Like",
                                    ..Default::default()
                                },
                                ButtonEvents::default(),
                            )?;
                            button.width(px(36.)).height(px(24.));
                            button.automation_id("reaction-button");
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                } else {
                    children
                        .push_with::<Text, _>(|text, _| {
                            text.text("+2".to_owned());
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

pub fn scenario(path: String) -> AutomationScenario {
    AutomationScenario::new("native-bubble-reaction-padding").step(
        "Compare passive and interactive reaction bounds",
        move |ui| {
            let path = path.clone();
            async move {
                ui.wait_for_id("reaction-button").visible().await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                let node = |id| {
                    snapshot
                        .unique_node_by_automation_id(id)
                        .ok_or_else(|| anyhow::anyhow!("Missing {id}"))
                };
                let passive = node("passive-reaction")?.bounds;
                let active = node("button-reaction")?.bounds;
                let button = node("reaction-button")?;
                assert_eq!((passive.width, passive.height), (48., 28.));
                assert_eq!((active.width, active.height), (36., 24.));
                assert!(button.focusable && button.invokable);
                std::fs::create_dir_all("artifacts")?;
                ui.screenshot_full().await?.save(&path)?;
                Ok(())
            }
        },
    )
}
