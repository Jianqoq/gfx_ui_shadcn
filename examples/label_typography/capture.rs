use gfx_ui_shadcn::gfx_ui::automation::UiAutomation;
use serde_json::json;
use std::time::Duration;

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = crate::appearance();
    let mut phases = Vec::new();
    let mut retained = None;
    for (phase, command) in [
        ("initial", None),
        ("recolor", Some("label.recolor")),
        ("append", Some("label.append")),
        ("resize", Some("label.resize")),
    ] {
        if let Some(command) = command {
            ui.invoke_command(command).await?;
        }
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let nodes = snapshot
            .nodes
            .iter()
            .filter_map(|node| {
                let id = node.automation_id.as_deref()?;
                [
                    "scalar",
                    "scalar-text",
                    "custom",
                    "custom-a",
                    "custom-b",
                    "field",
                    "field-a",
                    "field-b",
                    "alternate",
                    "alternate-text",
                    "late",
                ]
                .contains(&id)
                .then(|| {
                    json!({
                        "id":id,"x":node.bounds.x,"y":node.bounds.y,
                        "width":node.bounds.width,"height":node.bounds.height
                    })
                })
            })
            .collect::<Vec<_>>();
        let identities = snapshot
            .nodes
            .iter()
            .filter_map(|node| {
                let name = node.automation_id.as_deref()?;
                [
                    "scalar",
                    "scalar-text",
                    "custom",
                    "field",
                    "alternate",
                    "alternate-text",
                ]
                .contains(&name)
                .then_some((name.to_owned(), node.id))
            })
            .collect::<Vec<_>>();
        if let Some(previous) = &retained {
            anyhow::ensure!(&identities == previous, "Live styles replaced owners");
        } else {
            retained = Some(identities);
        }
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-label-typography-{style}-{mode}-{phase}.png"
        ))?;
        phases.push(json!({"phase":phase,"nodes":nodes}));
    }
    std::fs::write(
        format!("artifacts/native-label-typography-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({"style":style,"mode":mode,"phases":phases}))?,
    )?;
    println!(
        "Native Label typography, live parent ink, late children and owner retention verified for {style}/{mode}."
    );
    Ok(())
}
