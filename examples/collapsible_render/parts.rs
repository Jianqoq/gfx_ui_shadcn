use gfx_ui_shadcn::{
    collapsible::{
        CollapsibleContentProps, CollapsibleContentRender, CollapsibleContentRenderProps,
        CollapsiblePanelSurface, CollapsibleRender, CollapsibleState, CollapsibleTrigger,
        CollapsibleTriggerProps,
    },
    data::Attributes,
    gfx_ui::{
        Color, Command,
        automation::UiAutomation,
        build::{BuildContext, Widget},
        elements::{DynSlot, Rect},
        input::MouseButton,
        layout::StyleExt,
        lib::taffy::Dimension,
        macros::component,
        prelude::*,
        semantics::{AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
};
use serde_json::{Value, json};
use std::time::Duration;

#[component(hierarchy:slot)]
struct PanelSurface {
    #[child]
    slot: DynSlot,
}

impl CollapsiblePanelSurface for PanelSurface {
    fn collapsible_slot_mut(&mut self) -> &mut DynSlot {
        &mut self.slot
    }
}

#[component(hierarchy:root {trigger panel})]
pub(super) struct Disclosure {
    #[child]
    root: CollapsibleRender<Rect>,
    #[child]
    trigger: CollapsibleTrigger,
    #[child]
    panel: CollapsibleContentRender<PanelSurface>,
}

impl Disclosure {
    pub(super) fn configure(
        &mut self,
        ctx: &mut BuildContext,
        scenario: &str,
    ) -> anyhow::Result<()> {
        let mounts = StateCell::new(0i32);
        let report = mounts.clone();
        self.root
            .root
            .flex_direction(flex_row())
            .align_items(align_start())
            .gap(px(12.0))
            .semantic_role(SemanticRole::Region)
            .automation_id("root")
            .accessible_name("Disclosure")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(report.get_val().to_string())
            }));
        let attributes = State::new(Attributes::default().with("slot", "authored-root"));
        self.root.configure(
            ctx,
            &CollapsibleState::new(scenario != "parts-dimensions"),
            Default::default(),
            Some(&attributes),
        )?;
        let root = self.root.context();
        self.trigger.configure(
            ctx,
            &root,
            CollapsibleTriggerProps {
                accessible_name: Some("Toggle details"),
                ..Default::default()
            },
        )?;
        self.trigger
            .width(px(108.0))
            .height(px(36.0))
            .automation_id("toggle");
        self.trigger
            .content_mut()
            .surface_mut()
            .color(Color::rgb(220, 230, 244));

        self.panel
            .content_mut()
            .slot
            .width(px(176.0))
            .pad(px(8.0))
            .flex_direction(flex_column())
            .automation_id("panel")
            .semantic_role(SemanticRole::Region)
            .accessible_name("Panel");
        self.panel
            .content_mut()
            .slot
            .surface_mut()
            .color(Color::rgb(220, 230, 244));
        let attributes = State::new(Attributes::default().with("slot", "authored-panel"));
        let body_height =
            (scenario == "parts-dimensions").then(|| StateCell::new(Dimension::length(32.0)));
        let resized = body_height.clone();
        self.panel.configure::<Rect, _>(
            ctx,
            &root,
            CollapsibleContentRenderProps {
                panel: CollapsibleContentProps {
                    keep_mounted: scenario == "parts-retained" || body_height.is_some(),
                    hidden_until_found: scenario == "parts-found",
                    ..Default::default()
                },
                attributes: Some(&attributes),
            },
            move |body, _| {
                mounts.set(mounts.get_val() + 1);
                body.height(px(32.0)).color(Color::rgb(182, 208, 237));
                if let Some(height) = &resized {
                    body.height(height).flex_shrink(0.0);
                }
                Ok(())
            },
        )?;
        if scenario == "parts-keyframes" {
            let panel = self.panel.context();
            let owner = self.id();
            super::keyframes::configure(ctx, owner, &mut self.panel.content_mut().slot, &panel)?;
        }
        if let Some(body_height) = body_height {
            let panel = self.panel.context();
            let owner = self.id();
            super::dimensions::configure(
                ctx,
                owner,
                &mut self.panel.content_mut().slot,
                &panel,
                body_height,
            )?;
        }
        let reveal = self.panel.context();
        ctx.register_command(
            self.id(),
            &Command::new("collapsible.reveal", "Reveal Panel", move |_| {
                anyhow::ensure!(
                    reveal.reveal()?,
                    "Expected the find action to open the authored Panel"
                );
                Ok(())
            }),
        )?;
        Ok(())
    }
}

pub(super) async fn capture(ui: UiAutomation, scenario: &str) -> anyhow::Result<()> {
    let browser: Value =
        serde_json::from_slice(&std::fs::read("artifacts/browser-collapsible-parts.json")?)?;
    let reference = match scenario {
        "parts-mounted" => "parts-unmount",
        "parts-mounted-retained" => "parts-retained",
        "parts-mounted-found" => "parts-found",
        other => other,
    };
    let expected = browser[reference].as_array().unwrap();
    ui.wait_for_id("panel").visible().await?;
    let trigger = ui.find_by_id("toggle").await?;
    let identity = ui.find_by_id("root").await?.snapshot().await?.id;
    let first_panel = ui.find_by_id("panel").await?.snapshot().await?.id;
    for step in expected {
        let action = step["action"].as_str().unwrap();
        if action == "reopen" && reference == "parts-found" {
            ui.invoke_command("collapsible.reveal").await?;
        } else if action != "open" {
            let position = trigger.snapshot().await?.bounds.center().unwrap();
            ui.click(position, MouseButton::Left).await?;
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let root = snapshot.unique_node_by_automation_id("root").unwrap();
        anyhow::ensure!(
            root.id == identity
                && root.role == SemanticRole::Region
                && root.name.as_deref() == Some("Disclosure")
        );
        let owner = snapshot.unique_node_by_automation_id("toggle").unwrap();
        let panel = snapshot.unique_node_by_automation_id("panel");
        if scenario.starts_with("parts-mounted") {
            if action == "close" && reference == "parts-unmount" {
                anyhow::ensure!(panel.is_none(), "The old Panel survived full unmount");
            }
            if action == "reopen" {
                anyhow::ensure!(
                    (panel.unwrap().id == first_panel) == (reference != "parts-unmount"),
                    "Unexpected surface identity after reopening {scenario}"
                );
            }
        }
        let panel = panel.filter(|node| node.visible);
        if let Some(panel) = panel {
            anyhow::ensure!(
                panel.parent == Some(root.id)
                    && panel.role == SemanticRole::Region
                    && panel.name.as_deref() == Some("Panel")
            );
            if owner.expanded == Some(true) {
                anyhow::ensure!(owner.controls == [panel.id]);
            }
        }
        let Some(AutomationValue::Text(mounts)) = &root.value else {
            anyhow::bail!("Missing authored body mount count");
        };
        let bounds = panel.map(|panel| panel.bounds);
        let actual = json!({
            "action": action,
            "expanded": owner.expanded,
            "x": bounds.map(|b| b.x), "y": bounds.map(|b| b.y),
            "width": bounds.map(|b| b.width), "height": bounds.map(|b| b.height),
            "mounts": mounts.parse::<u32>()?,
        });
        for (key, value) in actual.as_object().unwrap() {
            let expected = &step[key];
            let equal = match (value.as_f64(), expected.as_f64()) {
                (Some(actual), Some(expected))
                    if matches!(key.as_str(), "x" | "y" | "width" | "height") =>
                {
                    (actual - expected).abs() < 0.03
                }
                _ => value == expected,
            };
            anyhow::ensure!(
                equal,
                "{scenario}/{action} {key}: native {value}, Chromium {expected}"
            );
        }
        if action == "open" && scenario == "parts-unmount" {
            ui.screenshot_full()
                .await?
                .save("artifacts/native-collapsible-parts.png")?;
        }
        if action == "open" && scenario == "parts-mounted" {
            ui.screenshot_full()
                .await?
                .save("artifacts/native-collapsible-presence.png")?;
        }
    }
    println!(
        "{scenario}: {} authored Root/Panel states match Chromium",
        expected.len()
    );
    Ok(())
}
