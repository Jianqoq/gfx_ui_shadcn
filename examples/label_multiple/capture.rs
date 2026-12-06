use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, NamedKey},
    semantics::AutomationValue,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::Duration;
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    let original = ui.find_by_id("input").await?.snapshot().await?.id;
    let mut phases = Vec::new();
    for phase in ["initial", "first_click", "typed", "second_click", "tab"] {
        match phase {
            "first_click" => ui.find_by_id("first").await?.click().await?,
            "typed" => ui.type_text("Alice").await?,
            "second_click" => {
                ui.find_by_id("other").await?.click().await?;
                ui.find_by_id("second").await?.click().await?;
            }
            "tab" => ui.press_key(Key::Named(NamedKey::Tab)).await?,
            _ => {}
        }
        let expected_value = if phase == "initial" || phase == "first_click" {
            ""
        } else {
            "Alice"
        };
        if phase == "initial" {
            ui.wait_until_idle(Duration::from_secs(4)).await?;
        } else {
            ui.wait_for_id(if phase == "tab" { "other" } else { "input" })
                .focused(true)
                .await?;
            ui.wait_for_id("input").value(expected_value).await?;
        }
        let snapshot = ui.semantics_snapshot().await?;
        let input = snapshot.unique_node_by_automation_id("input").unwrap();
        let Some(AutomationValue::Number(font_size)) = &snapshot
            .unique_node_by_automation_id("metrics")
            .unwrap()
            .value
        else {
            anyhow::bail!("Actual native input font metrics were not published");
        };
        anyhow::ensure!(input.id == original, "Label interaction replaced the input");
        let mut labels = Vec::new();
        let mut label_names = Vec::new();
        for id in &input.labelled_by {
            let label = snapshot.node(*id).unwrap();
            labels.push(label.automation_id.clone().unwrap());
            label_names.push(label.name.clone().unwrap());
        }
        let focused = snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.clone());
        let Some(AutomationValue::Text(value)) = &input.value else {
            anyhow::bail!("The editable control did not publish its actual text value");
        };
        anyhow::ensure!(
            labels == ["first", "second"],
            "A label was overwritten or ordered by registration"
        );
        let expected_focus = match phase {
            "initial" => None,
            "tab" => Some("other"),
            _ => Some("input"),
        };
        anyhow::ensure!(
            focused.as_deref() == expected_focus,
            "{phase}: unexpected focus"
        );
        anyhow::ensure!(
            value
                == if phase == "initial" || phase == "first_click" {
                    ""
                } else {
                    "Alice"
                }
        );
        phases.push(json!({"phase":phase,"labels":labels,"label_names":label_names,"focused":focused,"value":value,"font_size":font_size}));
        if phase == "initial" || phase == "typed" {
            // Caret blink intentionally repeats; wait only for the finite color/ring transition.
            gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep(Duration::from_millis(220)).await;
            ui.screenshot_full().await?.save(format!(
                "artifacts/native-label-multiple-{style}-{mode}-{phase}.png"
            ))?;
        }
    }
    let declared_name = ui.find_by_id("input").await?.snapshot().await?.name;
    let wrapped = ui.find_by_id("other").await?.snapshot().await?.bounds;
    let wrapped_input_box = [wrapped.x, wrapped.y, wrapped.width, wrapped.height];
    std::fs::write(
        format!("artifacts/native-label-multiple-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({"style":style,"mode":mode,"phases":phases,
         "native_declared_name":declared_name,"capture_completed":true,
         "wrapped_input_box":wrapped_input_box,
         "reference_sha256":format!("{:x}",Sha256::digest(include_bytes!("../../tests/fixtures/label-multiple-browser.json")))
        }))?,
    )?;
    println!(
        "Native multiple labels, actual pointer/typing/Tab and retained input verified for {style}/{mode}."
    );
    Ok(())
}
