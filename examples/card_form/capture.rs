use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use serde_json::json;
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    let original = ui.semantics_snapshot().await?;
    let ids = ["card", "name", "private", "notifications", "save"];
    let owners = ids
        .iter()
        .map(|id| original.unique_node_by_automation_id(id).unwrap().id)
        .collect::<Vec<_>>();
    let mut phases = Vec::new();
    for phase in [
        "initial",
        "typed",
        "check_label",
        "check_space",
        "check_again",
        "switch_label",
        "switch_enter",
        "switch_again",
        "save",
        "small",
        "theme",
        "default",
        "reset",
    ] {
        match phase {
            "typed" => {
                ui.find_by_id("name-label").await?.click().await?;
                ui.type_text("Atlas").await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
            "check_label" | "check_again" => ui.find_by_id("private-label").await?.click().await?,
            "check_space" => ui.press_key(Key::Named(NamedKey::Space)).await?,
            "switch_label" | "switch_again" => {
                ui.find_by_id("notifications-label").await?.click().await?
            }
            "switch_enter" => ui.press_key(Key::Named(NamedKey::Enter)).await?,
            "small" | "default" => ui.find_by_id("size").await?.click().await?,
            "theme" => ui.find_by_id("mode").await?.click().await?,
            "save" | "reset" => ui.find_by_id(phase).await?.click().await?,
            _ => {}
        }
        ui.move_mouse((540., 500.)).await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        for (id, owner) in ids.iter().zip(&owners) {
            anyhow::ensure!(
                snapshot.unique_node_by_automation_id(id).unwrap().id == *owner,
                "Card remounted {id}"
            );
        }
        let Some(AutomationValue::Text(data)) =
            &snapshot.unique_node_by_automation_id("data").unwrap().value
        else {
            anyhow::bail!("Missing live native form state");
        };
        let data: serde_json::Value = serde_json::from_str(data)?;
        let name = snapshot.unique_node_by_automation_id("name").unwrap();
        let private = snapshot.unique_node_by_automation_id("private").unwrap();
        let notifications = snapshot
            .unique_node_by_automation_id("notifications")
            .unwrap();
        anyhow::ensure!(
            name.value
                == Some(AutomationValue::Text(
                    data["name"].as_str().unwrap().to_owned()
                ))
        );
        anyhow::ensure!(
            private.checked == data["private"].as_bool()
                && notifications.checked == data["notifications"].as_bool()
        );
        let controls=[("name","name-label"),("private","private-label"),("notifications","notifications-label")].into_iter().map(|(control,label)|{
            let node=snapshot.unique_node_by_automation_id(control).unwrap();
            anyhow::ensure!(node.name.is_none()&&node.labelled_by==[snapshot.unique_node_by_automation_id(label).unwrap().id]);
            Ok(json!({"id":control,"label":label,"declared_name":node.name,"disabled":node.disabled}))
        }).collect::<anyhow::Result<Vec<_>>>()?;
        let save = snapshot.unique_node_by_automation_id("save").unwrap();
        let focused = snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.clone());
        let boxes = snapshot
            .nodes
            .iter()
            .filter_map(|node| {
                let id = node.automation_id.as_deref()?;
                if ![
                    "card",
                    "header",
                    "title",
                    "description",
                    "action",
                    "content",
                    "footer",
                    "name",
                    "private",
                    "notifications",
                    "save",
                ]
                .contains(&id)
                {
                    return None;
                }
                let b = node.bounds;
                Some(json!({"id":id,"box":{"x":b.x,"y":b.y,"width":b.width,"height":b.height}}))
            })
            .collect::<Vec<_>>();
        if ["initial", "small", "theme"].contains(&phase) {
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-card-form-{style}-{mode}-{phase}.png"
            ))?;
        }
        phases.push(json!({"phase":phase,"data":data,"controls":controls,"save_disabled":save.disabled,"focused":focused,"boxes":boxes}));
    }
    std::fs::write(
        format!("artifacts/native-card-form-{style}-{mode}.json"),
        serde_json::to_string_pretty(
            &json!({"style":style,"mode":mode,"phases":phases,"capture_completed":true}),
        )?,
    )?;
    println!("Retained Card form interaction verified for {style}/{mode}.");
    Ok(())
}
