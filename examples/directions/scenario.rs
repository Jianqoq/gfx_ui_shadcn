use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, NamedKey},
};
use std::time::Duration;

pub fn acceptance(style: &'static str, mode: &'static str, fragment: bool) -> AutomationScenario {
    let fixture = if fragment {
        "directions-fragment"
    } else {
        "directions"
    };
    AutomationScenario::new("native-direction").step(
        "context, portal, nested defaults and live keyboard navigation",
        move |ui| async move {
            std::fs::create_dir_all("artifacts")?;
            for (id, value) in [
                ("outside", "ltr"),
                ("inherited", "rtl"),
                ("nested", "ltr"),
                ("portal", "rtl"),
                ("sibling", "rtl"),
            ] {
                ui.wait_for_id(id).value(value).await?;
            }
            ui.move_mouse((630.0, 610.0)).await?;
            ui.wait_until_idle(Duration::from_secs(2)).await?;
            let a = ui.find_by_id("toggle-a").await?.snapshot().await?;
            let b = ui.find_by_id("toggle-b").await?.snapshot().await?;
            assert!(a.bounds.x < b.bounds.x);
            let initial = ui.semantics_snapshot().await?;
            ui.screenshot_full()
                .await?
                .save(format!("artifacts/native-{fixture}-{style}-{mode}-rtl.png"))?;

            ui.find_by_id("toggle-b").await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            ui.wait_for_id("toggle-a").focused(true).await?;
            ui.find_by_id("radio-b").await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            ui.wait_for_id("radio-a").checked(true).await?;

            ui.find_by_id("toggle").await?.click().await?;
            for (id, value) in [
                ("outside", "ltr"),
                ("inherited", "ltr"),
                ("nested", "ltr"),
                ("portal", "ltr"),
                ("sibling", "rtl"),
            ] {
                ui.wait_for_id(id).value(value).await?;
            }
            ui.find_by_id("toggle-b").await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            ui.wait_for_id("toggle-c").focused(true).await?;
            ui.find_by_id("radio-b").await?.focus().await?;
            ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
            ui.wait_for_id("radio-c").checked(true).await?;

            ui.find_by_id("toggle").await?.click().await?;
            ui.find_by_id("toggle").await?.click().await?;
            ui.move_mouse((630.0, 610.0)).await?;
            ui.wait_until_idle(Duration::from_secs(2)).await?;
            ui.screenshot_full()
                .await?
                .save(format!("artifacts/native-{fixture}-{style}-{mode}-ltr.png"))?;
            let end = ui.semantics_snapshot().await?;
            let evidence = serde_json::json!({
                "initial": super::capture::metrics(&initial),
                "final": super::capture::metrics(&end),
                "steps": [
                    "rtl:toggle-b->toggle-a",
                    "rtl:radio-b->radio-a",
                    "ltr:toggle-b->toggle-c",
                    "ltr:radio-b->radio-c",
                ]
            });
            std::fs::write(
                format!("artifacts/native-{fixture}-{style}-{mode}.json"),
                serde_json::to_string_pretty(&evidence)?,
            )?;
            Ok(())
        },
    )
}
