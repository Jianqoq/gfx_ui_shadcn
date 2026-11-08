use super::Case;
use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    semantics::{AutomationBounds, AutomationSnapshot},
};
use serde_json::{Value, json};
use std::time::Duration;
fn bounds(b: AutomationBounds) -> Value {
    json!({"x":b.x,"y":b.y,"width":b.width,"height":b.height})
}
fn node<'a>(
    tree: &'a AutomationSnapshot,
    id: &str,
) -> &'a gfx_ui_shadcn::gfx_ui::semantics::AutomationNode {
    tree.nodes
        .iter()
        .find(|node| node.automation_id.as_deref() == Some(id))
        .unwrap_or_else(|| panic!("missing actual native node {id}"))
}
async fn save(
    ui: &UiAutomation,
    case: &Case,
    phase: &str,
    ids: &[&str],
    expanded: bool,
) -> anyhow::Result<Value> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    let tree = ui.semantics_snapshot().await?;
    let mut rows = Vec::new();
    let front = node(&tree, &format!("sonner-{}", ids[0]));
    let front_text = node(&tree, &format!("caption-{}", ids[0]));
    for (index, id) in ids.iter().enumerate() {
        let row = node(&tree, &format!("sonner-{id}"));
        let child = node(&tree, &format!("custom-{id}"));
        let mark = node(&tree, &format!("mark-{id}"));
        let caption = node(&tree, &format!("caption-{id}"));
        let scale = if expanded {
            1.
        } else {
            1. - 0.05 * index as f32
        };
        let near = |a: f32, b: f32| -> anyhow::Result<()> {
            anyhow::ensure!((a - b).abs() < 0.035, "{phase}/{id}: {a} != {b}");
            Ok(())
        };
        near(row.bounds.width, front.bounds.width * scale)?;
        for (a, b) in [
            (child.bounds.x, row.bounds.x),
            (child.bounds.y, row.bounds.y),
            (child.bounds.width, row.bounds.width),
            (child.bounds.height, row.bounds.height),
            (mark.bounds.width, 20. * scale),
            (mark.bounds.height, 32. * scale),
            (mark.bounds.x, row.bounds.x + 12. * scale),
            (mark.bounds.y, row.bounds.y + 16. * scale),
            (caption.bounds.width, front_text.bounds.width * scale),
            (caption.bounds.height, front_text.bounds.height * scale),
        ] {
            near(a, b)?;
        }
        rows.push(json!({"id":id,"owner":format!("{:?}",row.id),"child_owner":format!("{:?}",child.id),
            "caption_owner":format!("{:?}",caption.id),"scale":scale,"row":bounds(row.bounds),
            "child":bounds(child.bounds),"mark":bounds(mark.bounds),"caption":bounds(caption.bounds)}));
    }
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-sonner-custom-{}-{phase}.png",
        case.name
    ))?;
    Ok(json!({"phase":phase,"rows":rows}))
}
pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    ui.move_mouse((0., 0.)).await?;
    ui.invoke_command("sonner-custom.add").await?;
    ui.wait_for_id("custom-c").visible().await?;
    let mut frames = Vec::new();
    frames.push(save(&ui, &case, "collapsed", &["c", "b", "a"], false).await?);
    let front = node(&ui.semantics_snapshot().await?, "sonner-c").bounds;
    ui.move_mouse((front.x + front.width / 2., front.y + front.height / 2.))
        .await?;
    frames.push(save(&ui, &case, "expanded", &["c", "b", "a"], true).await?);
    ui.move_mouse((0., 0.)).await?;
    frames.push(save(&ui, &case, "collapsed-again", &["c", "b", "a"], false).await?);
    ui.invoke_command("sonner-custom.dismiss").await?;
    ui.wait_for_id_absent("sonner-c").await?;
    frames.push(save(&ui, &case, "promoted", &["b", "a"], false).await?);
    for frame in &frames[1..] {
        for row in frame["rows"].as_array().unwrap() {
            let initial = frames[0]["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|first| first["id"] == row["id"])
                .unwrap();
            for field in ["owner", "child_owner", "caption_owner"] {
                anyhow::ensure!(row[field] == initial[field]);
            }
        }
    }
    std::fs::write(
        format!("artifacts/native-sonner-custom-{}.json", case.name),
        serde_json::to_vec_pretty(&json!({"profile":case.name,"frames":frames}))?,
    )?;
    Ok(())
}
