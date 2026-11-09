use gfx_ui_shadcn::gfx_ui::{
    automation::AutomationScenario,
    input::{Key, NamedKey},
};
use std::time::Duration;
pub fn acceptance() -> AutomationScenario {
    AutomationScenario::new("native-accordion-direction").step("live direction, override and ordinary keyboard order",|ui|async move{
        let style=if std::env::var("SHADCN_STYLE").as_deref()==Ok("vega"){"vega"}else{"nova"};
        let mode=if std::env::var("SHADCN_MODE").as_deref()==Ok("dark"){"dark"}else{"light"};
        let phases=[
            ("rtl-auto",None,"rtl / auto / vertical",true,"Context rtl"),
            ("ltr-auto",Some("context"),"ltr / auto / vertical",false,"Context ltr"),
            ("ltr-explicit",Some("override"),"ltr / ltr / vertical",false,"Context ltr"),
            ("rtl-context-ltr-layout",Some("context"),"rtl / ltr / vertical",false,"Context rtl"),
            ("rtl-explicit",Some("override"),"rtl / rtl / vertical",true,"Context rtl"),
            ("horizontal",Some("orientation"),"rtl / rtl / horizontal",true,"Context rtl"),
            ("horizontal-auto",Some("override"),"rtl / auto / horizontal",true,"Context rtl"),
        ];
        std::fs::create_dir_all("artifacts")?;
        let mut evidence=Vec::new();
        for(phase,action,status,rtl,context)in phases {
            if let Some(action)=action {ui.find_by_id(action).await?.click().await?;}
            ui.wait_for_id("status").value(status).await?;
            ui.wait_for_id("context-probe").value(context).await?;
            ui.move_mouse((630.0,610.0)).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            let snapshot=ui.semantics_snapshot().await?;
            let a=snapshot.unique_node_by_automation_id("alpha").unwrap();
            let b=snapshot.unique_node_by_automation_id("beta").unwrap();
            assert_eq!(a.bounds.x>b.bounds.x,rtl,"{phase}: panel inline flow");
            let boxes=super::capture::metrics(&snapshot);
            ui.find_by_id("trigger-first").await?.focus().await?;
            for key in [NamedKey::ArrowRight,NamedKey::ArrowLeft,NamedKey::ArrowDown,NamedKey::ArrowUp,NamedKey::Home,NamedKey::End] {
                ui.press_key(Key::Named(key)).await?;
                ui.wait_for_id("trigger-first").focused(true).await?;
            }
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            ui.wait_for_id("trigger-second").focused(true).await?;
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            ui.wait_for_id("trigger-disabled").focused(true).await?;
            ui.press_key(Key::Named(NamedKey::Space)).await?;
            assert_eq!(ui.semantics_snapshot().await?.unique_node_by_automation_id("trigger-disabled").unwrap().expanded,Some(false));
            // Pointer down on a non-focusable sibling clears the native focus ring.
            ui.click((620.0,600.0),gfx_ui_shadcn::gfx_ui::input::MouseButton::Left).await?;
            ui.wait_until_idle(Duration::from_secs(3)).await?;
            ui.screenshot_full().await?.save(format!("artifacts/native-accordion-direction-{style}-{mode}-{phase}.png"))?;
            evidence.push(serde_json::json!({"phase":phase,"status":status,"boxes":boxes,
                "keys":["ArrowRight","ArrowLeft","ArrowDown","ArrowUp","Home","End","Tab:second","Tab:disabled","Space:disabled-closed"]}));
        }
        std::fs::write(format!("artifacts/native-accordion-direction-{style}-{mode}.json"),serde_json::to_string_pretty(&evidence)?)?;
        Ok(())
    })
}
