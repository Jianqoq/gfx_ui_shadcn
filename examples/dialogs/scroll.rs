//! Actual wheel/semantic scroll acceptance. This is fixture plumbing, not a ScrollArea port.
use super::scenario::Case;
use gfx_ui_shadcn::{
    gfx_ui::{
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::{peniko::kurbo::Affine, taffy::Overflow},
        macros::component,
        prelude::*,
        var::{State, StateCell, batch},
    },
    theme::{FONT_FAMILY, Theme},
};
use std::{cell::Cell, rc::Rc, time::Duration};

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_DIALOG_SCROLL").is_some()
}
#[derive(Clone)]
pub struct Probe {
    offset: Rc<Cell<f32>>,
    max: f32,
    pub transform: StateCell<Affine>,
    pub value: State<String>,
}
impl Probe {
    pub fn new(initial: f32, max: f32) -> Self {
        Self {
            offset: Rc::new(Cell::new(initial)),
            max,
            transform: StateCell::new(Affine::translate((0.0, -f64::from(initial)))),
            value: State::new(format!("{initial}")),
        }
    }
    fn apply(&self, delta: f32) -> f32 {
        let old = self.offset.get();
        let new = (old - delta).clamp(0.0, self.max);
        if new != old {
            batch(|| {
                self.offset.set(new);
                self.transform
                    .set(Affine::translate((0.0, -f64::from(new))));
                self.value.set(format!("{new}"));
            });
        }
        old - new
    }
    pub fn bind(&self, rect: &mut Rect, ctx: &mut BuildContext) {
        let probe = self.clone();
        rect.on_wheel(ctx, move |e| {
            let consumed = probe.apply(e.remaining_delta().1);
            e.consume_delta(0.0, consumed);
            Ok(())
        });
        let probe = self.clone();
        rect.on_scroll_by(ctx, move |e| {
            let consumed = probe.apply(e.remaining_delta().1);
            e.consume_delta(0.0, consumed);
            Ok(())
        });
    }
}
pub fn document() -> Probe {
    Probe::new(if enabled() { 50.0 } else { 0.0 }, 880.0)
}
#[component(hierarchy:root {content {label}})]
pub struct PopupViewport {
    #[child]
    #[clip]
    root: Rect,
    #[child]
    #[view_transform]
    content: Rect,
    #[child]
    label: Text,
    #[default(Probe::new(0.0, 260.0))]
    probe: Probe,
}
impl PopupViewport {
    pub fn configure(&mut self, ctx: &mut BuildContext, theme: &Theme) {
        if !enabled() {
            self.root
                .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::None);
            return;
        }
        self.root
            .width(pct(100.0))
            .height(px(100.0))
            .flex_shrink(0.0)
            .overflow_x(Overflow::Clip)
            .overflow_y(Overflow::Clip)
            .automation_id("scroll-viewport")
            .semantic_value(&self.probe.value);
        self.content
            .width(pct(100.0))
            .height(px(360.0))
            .flex_shrink(0.0)
            .translate(&self.probe.transform)
            .pad(px(8.0))
            .color(theme.tokens.get_val().muted);
        self.label
            .text("Scrollable dialog content".to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(theme.tokens.get_val().foreground);
        self.probe.bind(&mut self.root, ctx);
    }
}
async fn outside_wheel(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.move_mouse((10.0, 650.0)).await?;
    ui.scroll(0.0, -80.0).await?;
    ui.render_frame().await?;
    Ok(())
}
async fn document_value(ui: &UiAutomation, inside: bool, value: u32) -> anyhow::Result<()> {
    ui.wait_for_id(if inside {
        "inside-document-offset"
    } else {
        "document-offset"
    })
    .value(value.to_string())
    .await?;
    Ok(())
}
async fn checkpoint(ui: &UiAutomation, label: &str) -> anyhow::Result<serde_json::Value> {
    let snapshot = ui.semantics_snapshot().await?;
    let value = |id: &str| {
        snapshot
            .unique_node_by_automation_id(id)
            .map(|node| format!("{:?}", node.value))
    };
    let popup = snapshot.unique_node_by_automation_id("content").map(|n| {
        serde_json::json!({"x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height})
    });
    Ok(
        serde_json::json!({"label":label,"document":value("inside-document-offset")
        .or_else(||value("document-offset")),"inner":value("scroll-viewport"),"popup":popup}),
    )
}
pub fn scenario(case: Case) -> AutomationScenario {
    AutomationScenario::new(format!("native-dialog-scroll-{case:?}")).step(
        "physical document and inner scrolling across popup lifetime",
        move |ui| async move {
            let mut points = Vec::new();
            let locked = !matches!(case, Case::NonModal | Case::Trap);
            ui.wait_for_id("trigger").visible().await?;
            ui.find_by_id("trigger").await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::Enter)).await?;
            ui.wait_for_id("name").focused(true).await?;
            ui.wait_for_id("inside-log").value("open:trigger-press;complete:true;").await?;
            document_value(&ui, true, 50).await?;
            outside_wheel(&ui).await?;
            let mut doc = if locked { 50 } else { 130 };
            document_value(&ui, true, doc).await?;
            points.push(checkpoint(&ui,"outside").await?);
            let image = ui.screenshot_full().await?;
            image.save(format!("artifacts/native-dialog-scroll-{case:?}.png"))?;
            // Layout overflow alone does not install the native hierarchy's paint/hit clip.
            // Compare the same blank background row, without hard-coding a theme color.
            let row = image.height() as usize * 9 / 10;
            let pixel = |x: usize| {
                let start = (row * image.width() as usize + x) * 4;
                &image.rgba8()[start..start + 4]
            };
            let below_popup = pixel(image.width() as usize / 2).to_vec();
            let background = pixel(10).to_vec();
            assert!(below_popup.iter().zip(&background).all(|(a,b)| a.abs_diff(*b) <= 1),
                "scroll content leaked below its viewport: {below_popup:?} vs {background:?}");
            for (delta, expected) in [(-80.0, "80"), (-180.0, "260")] {
                ui.find_by_id("scroll-viewport")
                    .await?
                    .scroll(0.0, delta)
                    .await?;
                ui.wait_for_id("scroll-viewport").value(expected).await?;
                document_value(&ui, true, doc).await?;
                if expected == "80" { points.push(checkpoint(&ui,"inside").await?); }
            }
            ui.find_by_id("scroll-viewport")
                .await?
                .scroll(0.0, -80.0)
                .await?;
            if !locked {
                doc += 80;
            }
            document_value(&ui, true, doc).await?;
            points.push(checkpoint(&ui,"edge").await?);
            // A nested modal owns a second lock; closing it preserves its parent's policy.
            ui.find_by_id("nested-trigger").await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::Enter)).await?;
            ui.wait_for_id("nested-close").focused(true).await?;
            outside_wheel(&ui).await?;
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
            ui.wait_for_id("nested-trigger").focused(true).await?;
            document_value(&ui, true, doc).await?;
            outside_wheel(&ui).await?;
            if !locked {
                doc += 80;
            }
            document_value(&ui, true, doc).await?;
            points.push(checkpoint(&ui,"nested-lock-retired").await?);
            if case == Case::Modal {
                for (command, label, unlocked) in [("dialog.mode-nonmodal", "live-nonmodal", true),
                    ("dialog.mode-trap", "live-trap", true), ("dialog.mode-modal", "live-modal", false)] {
                    ui.invoke_command(command).await?;
                    ui.render_frame().await?;
                    outside_wheel(&ui).await?;
                    if unlocked { doc += 80; }
                    document_value(&ui,true,doc).await?;
                    points.push(checkpoint(&ui,label).await?);
                }
            }
            if case == Case::ForceOpen {
                ui.invoke_command("dialog.unmount").await?;
                ui.wait_for_id("scroll-viewport").value("0").await?;
                gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep(Duration::from_millis(120)).await;
                outside_wheel(&ui).await?;
                document_value(&ui, true, doc).await?;
                points.push(checkpoint(&ui,"force-open-remount").await?);
            }
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
            if case == Case::Held {
                ui.render_frame().await?;
                outside_wheel(&ui).await?;
                doc += 80;
                document_value(&ui, true, doc).await?;
                points.push(checkpoint(&ui,"held-unlocked").await?);
                ui.find_by_id("name").await?.focus().await?;
                ui.invoke_command("dialog.unmount").await?;
            }
            ui.wait_until_idle(Duration::from_secs(2)).await?;
            outside_wheel(&ui).await?;
            doc += 80;
            document_value(&ui, false, doc).await?;
            let snapshot = ui.semantics_snapshot().await?;
            std::fs::write(
                format!("artifacts/native-dialog-scroll-{case:?}.json"),
                serde_json::to_string_pretty(&serde_json::json!({"case":format!("{case:?}"),
                    "documentOffset":doc,"points":points,"belowPopupRgba":below_popup,"backgroundRgba":background,"nodes":snapshot.nodes.iter().map(|n|serde_json::json!({
                    "id":n.automation_id,"value":format!("{:?}",n.value),"focused":n.focused
                })).collect::<Vec<_>>()}))?,
            )?;
            Ok(())
        },
    )
}
