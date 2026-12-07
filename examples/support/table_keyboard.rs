use gfx_ui_shadcn::gfx_ui::{
    automation::UiAutomation,
    input::{Key, ModifiersState, NamedKey},
    semantics::{AutomationNode, AutomationSnapshot},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};

const VIEWPORTS: [&str; 4] = ["passive", "rtl", "controls", "fit"];
const FIRST: &str = "controls-body-cell-0-0-control";
const MIDDLE: &str = "controls-body-cell-0-2-control";
const LAST: &str = "controls-body-cell-0-4-control";

struct Trace<'a> {
    ui: &'a UiAutomation,
    prefix: String,
    origins: BTreeMap<&'static str, f32>,
    steps: Vec<Value>,
}

impl Trace<'_> {
    fn id(&self, part: &str) -> String {
        format!("{}-{part}", self.prefix)
    }

    async fn press(&self, key: NamedKey) -> anyhow::Result<()> {
        Ok(self.ui.press_key(Key::Named(key)).await?)
    }

    async fn focus(&self, part: &str) -> anyhow::Result<()> {
        Ok(self.ui.find_by_id(&self.id(part)).await?.focus().await?)
    }

    async fn check(
        &mut self,
        name: &str,
        focus: &str,
        viewport: &str,
        expected: Option<f32>,
    ) -> anyhow::Result<f32> {
        self.ui.wait_for_id(self.id(focus)).focused(true).await?;
        self.ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = self.ui.semantics_snapshot().await?;
        let table = find(&snapshot, &self.id(&format!("{viewport}-table")))?;
        let offset = self.origins[viewport] - table.bounds.x;
        if let Some(expected) = expected {
            anyhow::ensure!(
                (offset - expected).abs() <= 0.5,
                "{} {name}: expected offset {expected}, got {offset}",
                self.prefix
            );
        }
        self.steps
            .push(json!({ "name": name, "focus": focus, "offset": offset }));
        Ok(offset)
    }
}

fn find<'a>(snapshot: &'a AutomationSnapshot, id: &str) -> anyhow::Result<&'a AutomationNode> {
    let mut nodes = snapshot
        .nodes
        .iter()
        .filter(|node| node.automation_id.as_deref() == Some(id));
    let node = nodes
        .next()
        .ok_or_else(|| anyhow::anyhow!("Table keyboard fixture is missing {id}"))?;
    anyhow::ensure!(
        nodes.next().is_none(),
        "Repeated Table keyboard fixture id {id}"
    );
    Ok(node)
}

pub async fn run(ui: &UiAutomation, style: &str) -> anyhow::Result<()> {
    let mut themes = serde_json::Map::new();
    for mode in ["light", "dark"] {
        let prefix = format!("{mode}-keyboard");
        let initial = ui.semantics_snapshot().await?;
        let mut origins = BTreeMap::new();
        for viewport in VIEWPORTS {
            let stem = format!("{prefix}-{viewport}");
            let wrapper = find(&initial, &format!("{stem}-viewport"))?;
            let table = find(&initial, &format!("{stem}-table"))?;
            assert_eq!(wrapper.focusable, matches!(viewport, "passive" | "rtl"));
            assert!(!wrapper.invokable && !table.focusable && !table.invokable);
            origins.insert(viewport, table.bounds.x);
        }
        let mut trace = Trace {
            ui,
            prefix,
            origins,
            steps: Vec::new(),
        };
        trace.focus("before").await?;
        trace.press(NamedKey::Tab).await?;
        trace
            .check("passive-tab", "passive-viewport", "passive", Some(0.0))
            .await?;
        for key in [NamedKey::ArrowRight, NamedKey::ArrowRight, NamedKey::End] {
            trace.press(key).await?;
        }
        trace
            .check("passive-right", "passive-viewport", "passive", Some(80.0))
            .await?;
        let snapshot = ui.semantics_snapshot().await?;
        let clip = find(&snapshot, &trace.id("passive-viewport"))?.bounds;
        trace.steps.last_mut().unwrap()["clip"] =
            json!({"x": clip.x, "y": clip.y, "width": clip.width, "height": clip.height});
        ui.screenshot_full().await?.save(format!(
            "artifacts/native-table-keyboard-{style}-{mode}.png"
        ))?;
        let passive = ui.find_by_id(&trace.id("passive-viewport")).await?;
        passive.scroll(0.0, -1.0).await?;
        trace
            .check("vertical-wheel", "passive-viewport", "passive", Some(80.0))
            .await?;
        ui.set_modifiers(ModifiersState::SHIFT).await?;
        let result = passive.scroll(0.0, -1.0).await;
        ui.set_modifiers(ModifiersState::empty()).await?;
        result?;
        trace
            .check("shift-wheel", "passive-viewport", "passive", Some(120.0))
            .await?;
        ui.move_mouse((1000.0, 1050.0)).await?;
        trace.press(NamedKey::Tab).await?;
        trace
            .check("rtl-tab", "rtl-viewport", "rtl", Some(0.0))
            .await?;
        trace.press(NamedKey::ArrowLeft).await?;
        trace
            .check("rtl-left", "rtl-viewport", "rtl", Some(-40.0))
            .await?;

        trace.press(NamedKey::Tab).await?;
        trace
            .check("first-tab", FIRST, "controls", Some(0.0))
            .await?;
        trace.press(NamedKey::ArrowRight).await?;
        trace
            .check("inside-right", FIRST, "controls", Some(40.0))
            .await?;
        trace.focus("before").await?;
        trace.focus(FIRST).await?;
        trace
            .check("partially-visible", FIRST, "controls", Some(40.0))
            .await?;
        trace.press(NamedKey::Tab).await?;
        let middle = trace.check("middle-tab", MIDDLE, "controls", None).await?;
        let shown = ui.semantics_snapshot().await?;
        let item = find(&shown, &trace.id(MIDDLE))?.bounds;
        let clip = find(&shown, &trace.id("controls-viewport"))?.bounds;
        let center = item.x + item.width / 2.0 - clip.x - clip.width / 2.0;
        assert!(center.abs() <= 0.5 && middle > 40.0);

        ui.set_modifiers(ModifiersState::SHIFT).await?;
        let result = trace.press(NamedKey::Tab).await;
        ui.set_modifiers(ModifiersState::empty()).await?;
        result?;
        trace
            .check("first-back", FIRST, "controls", Some(0.0))
            .await?;
        trace.press(NamedKey::Tab).await?;
        trace
            .check("middle-again", MIDDLE, "controls", Some(middle))
            .await?;
        trace.press(NamedKey::Tab).await?;
        let end = trace.check("last-tab", LAST, "controls", None).await?;
        let settled = ui.semantics_snapshot().await?;
        let grid = find(&settled, &trace.id("controls-table"))?.bounds;
        assert!(end > middle && (grid.x + grid.width - clip.x - clip.width).abs() <= 0.5);
        trace.press(NamedKey::Space).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let activated = ui.semantics_snapshot().await?;
        let last = find(&activated, &trace.id(LAST))?;
        assert_eq!(last.expanded, Some(true));
        assert_eq!(last.id, find(&initial, &trace.id(LAST))?.id);
        trace.press(NamedKey::Tab).await?;
        trace
            .check("skip-fitting-viewport", "after", "fit", Some(0.0))
            .await?;
        themes.insert(mode.to_owned(), Value::Array(trace.steps));
    }
    std::fs::write(
        format!("artifacts/native-table-keyboard-{style}.json"),
        serde_json::to_string_pretty(&themes)?,
    )?;
    Ok(())
}
