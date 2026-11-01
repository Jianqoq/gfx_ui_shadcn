pub fn metrics(snapshot: &gfx_ui::semantics::AutomationSnapshot) -> Vec<serde_json::Value> {
    snapshot
        .nodes
        .iter()
        .filter_map(|node| {
            node.automation_id.as_ref().map(|id| {
                let bounds = node.bounds;
                serde_json::json!({
                    "id": id,
                    "box": {
                        "x": bounds.x, "y": bounds.y,
                        "width": bounds.width, "height": bounds.height,
                    },
                    "heading": node.heading_level,
                    "focusable": node.focusable,
                    "invokable": node.invokable,
                })
            })
        })
        .collect()
}
