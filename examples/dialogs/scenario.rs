//! Real native interaction scenarios, separate from the scene's authored form and layout.
#[path = "../support/popup_trigger.rs"]
mod popup_trigger;
use gfx_ui_shadcn::{
    dialog::DialogModal,
    gfx_ui::{
        automation::{AutomationScenario, UiAutomation},
        input::{Key, ModifiersState, MouseButton, NamedKey},
    },
};
use popup_trigger::assert_trigger;
use std::time::Duration;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    Modal,
    NonModal,
    Trap,
    NoOutside,
    TrapNoOutside,
    NonModalNoOutside,
    Veto,
    Controlled,
    Reentrant,
    NoClose,
    FooterClose,
    NoInitial,
    InitialTarget,
    NoFinal,
    FinalTarget,
    Held,
    ForceOpen,
    NonModalFocusOut,
    NonModalFocusOutDisabled,
    NonModalTriggerFocus,
    NonModalVetoFocusOut,
    NonModalLive,
    TrapFocusOut,
    ModalFocusOut,
}
impl Case {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(
            match std::env::var("SHADCN_DIALOG_KIND")
                .as_deref()
                .unwrap_or("modal")
            {
                "modal" => Self::Modal,
                "nonmodal" => Self::NonModal,
                "trap" => Self::Trap,
                "no-outside" => Self::NoOutside,
                "trap-no-outside" => Self::TrapNoOutside,
                "nonmodal-no-outside" => Self::NonModalNoOutside,
                "veto" => Self::Veto,
                "controlled" => Self::Controlled,
                "reentrant" => Self::Reentrant,
                "no-close" => Self::NoClose,
                "footer-close" => Self::FooterClose,
                "no-initial" => Self::NoInitial,
                "initial-target" => Self::InitialTarget,
                "no-final" => Self::NoFinal,
                "final-target" => Self::FinalTarget,
                "held" => Self::Held,
                "force-open" => Self::ForceOpen,
                "nonmodal-focus-out" => Self::NonModalFocusOut,
                "nonmodal-focus-out-disabled" => Self::NonModalFocusOutDisabled,
                "nonmodal-trigger-focus" => Self::NonModalTriggerFocus,
                "nonmodal-veto-focus-out" => Self::NonModalVetoFocusOut,
                "nonmodal-live" => Self::NonModalLive,
                "trap-focus-out" => Self::TrapFocusOut,
                "modal-focus-out" => Self::ModalFocusOut,
                unknown => anyhow::bail!("Unknown Dialog scenario: {unknown}"),
            },
        )
    }
    pub fn modal(self) -> DialogModal {
        match self {
            Self::NonModal
            | Self::NonModalNoOutside
            | Self::NonModalFocusOut
            | Self::NonModalFocusOutDisabled
            | Self::NonModalTriggerFocus
            | Self::NonModalVetoFocusOut
            | Self::NonModalLive => DialogModal::NonModal,
            Self::Trap | Self::TrapNoOutside | Self::TrapFocusOut => DialogModal::TrapFocus,
            _ => DialogModal::Modal,
        }
    }
    fn focus_out(self) -> bool {
        matches!(
            self,
            Self::NonModalFocusOut
                | Self::NonModalFocusOutDisabled
                | Self::NonModalTriggerFocus
                | Self::NonModalVetoFocusOut
                | Self::NonModalLive
                | Self::TrapFocusOut
                | Self::ModalFocusOut
        )
    }
    pub fn no_outside(self) -> bool {
        matches!(
            self,
            Self::NoOutside
                | Self::TrapNoOutside
                | Self::NonModalNoOutside
                | Self::NonModalFocusOutDisabled
                | Self::NonModalLive
        )
    }
}
pub fn build(
    width: u32,
    style: &'static str,
    mode: &'static str,
    case: Case,
) -> AutomationScenario {
    AutomationScenario::new(format!("native-dialogs-{case:?}")).step(
        "native focus, proposals, dismissal and mount lifetime",
        move |ui| async move { run(&ui, width, style, mode, case).await },
    )
}
async fn run(
    ui: &UiAutomation,
    width: u32,
    style: &str,
    mode: &str,
    case: Case,
) -> anyhow::Result<()> {
    ui.wait_for_id("trigger").visible().await?;
    assert_trigger(&ui.semantics_snapshot().await?, "trigger", None);
    ui.find_by_id("trigger").await?.focus().await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    if matches!(case, Case::Controlled | Case::Reentrant) {
        ui.wait_for_id("outside-log")
            .value("open:trigger-press;")
            .await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        assert!(snapshot.unique_node_by_automation_id("content").is_none());
        assert_trigger(&snapshot, "trigger", None);
        ui.wait_for_id("trigger").focused(true).await?;
        return record(ui, case).await;
    }
    if case != Case::NoInitial {
        ui.wait_for_id(if case == Case::InitialTarget {
            "save"
        } else {
            "name"
        })
        .focused(true)
        .await?;
    }
    let mut expected = "open:trigger-press;complete:true;".to_owned();
    ui.wait_for_id("inside-log").value(expected.clone()).await?;
    let opened = ui.semantics_snapshot().await?;
    if case.modal() == DialogModal::NonModal {
        assert_trigger(&opened, "trigger", Some("content"));
    } else {
        assert!(opened.unique_node_by_automation_id("trigger").is_none());
    }
    if !matches!(case, Case::Modal | Case::Held) {
        return matrix(ui, case, expected).await;
    }
    // Wait beyond the source's 100ms enter animation and focus transition, without waiting for
    // an actively focused editor's infinite caret timer to become globally idle.
    gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep(Duration::from_millis(160)).await;
    ui.move_mouse((width as f32 - 10.0, 710.0)).await?;
    ui.render_frame().await?;
    let snapshot = ui.semantics_snapshot().await?;
    let first_input = snapshot.unique_node_by_automation_id("name").unwrap().id;
    let ids = [
        "content",
        "header",
        "title",
        "description",
        "name",
        "nested-trigger",
        "footer",
        "cancel",
        "save",
    ];
    let nodes = snapshot.nodes.iter().filter_map(|n| n.automation_id.as_ref()
        .filter(|id| ids.contains(&id.as_str())).map(|id| {
            let b = n.bounds;
            serde_json::json!({"id":id,"x":b.x,"y":b.y,"width":b.width,"height":b.height,"heading_level":n.heading_level})
        })).collect::<Vec<_>>();
    assert_eq!(nodes.len(), 9);
    let suffix = if width < 640 { "-narrow" } else { "" };
    ui.screenshot_full().await?.save(format!(
        "artifacts/native-dialogs-{style}-{mode}{suffix}.png"
    ))?;
    std::fs::write(
        format!("artifacts/native-dialogs-{style}-{mode}{suffix}.json"),
        serde_json::to_string_pretty(&nodes)?,
    )?;
    if case == Case::Held {
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        gfx_ui_shadcn::gfx_ui::lib::tokio::time::sleep(Duration::from_millis(160)).await;
        ui.render_frame().await?;
        expected.push_str("close:escape-key;");
        ui.wait_for_id("outside-log")
            .value(expected.clone())
            .await?;
        ui.wait_for_id("name").focused(true).await?;
        assert!(
            ui.semantics_snapshot()
                .await?
                .unique_node_by_automation_id("content")
                .is_some()
        );
        ui.invoke_command("dialog.unmount").await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        expected.push_str("final-focus;complete:false;");
        ui.wait_for_id("outside-log").value(expected).await?;
        assert!(
            ui.semantics_snapshot()
                .await?
                .unique_node_by_automation_id("content")
                .is_none()
        );
        return record(ui, case).await;
    }
    for _ in 0..5 {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
    }
    ui.wait_for_id("name").focused(true).await?;
    ui.find_by_id("nested-trigger").await?.click().await?;
    ui.wait_for_id("nested-close").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.wait_for_id("nested-trigger").focused(true).await?;
    let snapshot = ui.semantics_snapshot().await?;
    assert!(
        snapshot
            .unique_node_by_automation_id("nested-content")
            .is_none()
    );
    assert!(snapshot.unique_node_by_automation_id("content").is_some());
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.wait_for_id("trigger").focused(true).await?;
    expected.push_str("close:escape-key;complete:false;");
    ui.wait_for_id("outside-log")
        .value(expected.clone())
        .await?;
    let closed = ui.semantics_snapshot().await?;
    assert!(closed.unique_node_by_automation_id("name").is_none());
    assert_trigger(&closed, "trigger", None);
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("name").focused(true).await?;
    expected.push_str("open:trigger-press;complete:true;");
    ui.wait_for_id("inside-log").value(expected.clone()).await?;
    ui.wait_for_id("name").value("Ada Lovelace").await?;
    let reopened = ui
        .semantics_snapshot()
        .await?
        .unique_node_by_automation_id("name")
        .unwrap()
        .id;
    assert_ne!(
        first_input, reopened,
        "default closing must unmount, not cache a hidden form"
    );
    ui.set_modifiers(ModifiersState::CONTROL).await?;
    ui.press_key(Key::Character("a".to_owned())).await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    ui.type_text("Grace Hopper").await?;
    ui.wait_for_id("name").value("Grace Hopper").await?;
    ui.find_by_id("cancel").await?.click().await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    expected.push_str("close:close-press;complete:false;");
    ui.wait_for_id("outside-log")
        .value(expected.clone())
        .await?;
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("name").value("Ada Lovelace").await?;
    ui.wait_for_id("name").focused(true).await?;
    expected.push_str("open:trigger-press;complete:true;");
    ui.wait_for_id("inside-log").value(expected.clone()).await?;
    ui.press_key(Key::Named(NamedKey::Escape)).await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    expected.push_str("close:escape-key;complete:false;");
    ui.wait_for_id("outside-log")
        .value(expected.clone())
        .await?;
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("name").focused(true).await?;
    expected.push_str("open:trigger-press;complete:true;");
    ui.wait_for_id("inside-log").value(expected.clone()).await?;
    ui.click((10.0, 10.0), gfx_ui::input::MouseButton::Left)
        .await?;
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    expected.push_str("close:outside-press;complete:false;");
    ui.wait_for_id("outside-log")
        .value(expected.clone())
        .await?;
    ui.wait_for_id("trigger").focused(true).await?;
    std::fs::write(
        format!("artifacts/native-dialogs-{style}-{mode}{suffix}-events.txt"),
        expected,
    )?;

    Ok(())
}
async fn matrix(ui: &UiAutomation, case: Case, mut expected: String) -> anyhow::Result<()> {
    if case.focus_out() {
        return focus_out(ui, case, expected).await;
    }
    if case == Case::ForceOpen {
        let first = ui
            .semantics_snapshot()
            .await?
            .unique_node_by_automation_id("name")
            .unwrap()
            .id;
        ui.set_modifiers(ModifiersState::CONTROL).await?;
        ui.press_key(Key::Character("a".to_owned())).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.type_text("Grace Hopper").await?;
        ui.wait_for_id("name").value("Grace Hopper").await?;
        ui.invoke_command("dialog.unmount").await?;
        expected.push_str("complete:false;");
        ui.wait_for_id("inside-log").value(expected.clone()).await?;
        ui.wait_for_id("name").value("Ada Lovelace").await?;
        ui.wait_for_id("name").focused(true).await?;
        assert_ne!(
            ui.semantics_snapshot()
                .await?
                .unique_node_by_automation_id("name")
                .unwrap()
                .id,
            first
        );
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        ui.wait_until_idle(Duration::from_secs(2)).await?;
        expected.push_str("close:escape-key;complete:false;");
        ui.wait_for_id("outside-log").value(expected).await?;
        ui.wait_for_id("trigger").focused(true).await?;
        return record(ui, case).await;
    }
    let snapshot = ui.semantics_snapshot().await?;
    let close_count = snapshot
        .nodes
        .iter()
        .filter(|n| n.name.as_deref() == Some("Close"))
        .count();
    assert_eq!(
        close_count,
        if case == Case::NoClose {
            0
        } else if case == Case::FooterClose {
            2
        } else {
            1
        }
    );
    assert_eq!(
        snapshot.unique_node_by_automation_id("outside").is_some(),
        case.modal() == DialogModal::NonModal
    );
    if matches!(
        case,
        Case::NoInitial | Case::InitialTarget | Case::NoFinal | Case::FinalTarget
    ) {
        if case == Case::NoInitial {
            assert!(snapshot.nodes.iter().all(|n| !n.focused));
        }
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        expected.push_str("close:escape-key;complete:false;");
    } else {
        ui.click((10.0, 10.0), MouseButton::Left).await?;
        if case.no_outside() {
            ui.wait_for_id("inside-log").value(expected.clone()).await?;
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
            expected.push_str("close:escape-key;complete:false;");
        } else if case == Case::Veto {
            expected.push_str("close:outside-press;");
            ui.wait_for_id("inside-log").value(expected.clone()).await?;
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
            expected.push_str("close:escape-key;");
            ui.wait_for_id("inside-log").value(expected.clone()).await?;
            ui.find_by_id("cancel").await?.click().await?;
            expected.push_str("close:close-press;");
            ui.wait_for_id("inside-log").value(expected.clone()).await?;
            // All three proposals are vetoed; the official popup remains mounted and open.
            return record(ui, case).await;
        } else {
            expected.push_str("close:outside-press;complete:false;");
        }
    }
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.wait_for_id("outside-log").value(expected).await?;
    let snapshot = ui.semantics_snapshot().await?;
    assert!(snapshot.unique_node_by_automation_id("content").is_none());
    assert_trigger(&snapshot, "trigger", None);
    if case == Case::NoFinal {
        assert!(snapshot.nodes.iter().all(|n| !n.focused));
    } else {
        ui.wait_for_id(if case == Case::FinalTarget {
            "outside"
        } else {
            "trigger"
        })
        .focused(true)
        .await?;
    }
    record(ui, case).await
}
async fn record(ui: &UiAutomation, case: Case) -> anyhow::Result<()> {
    let snapshot = ui.semantics_snapshot().await?;
    let nodes = snapshot
        .nodes
        .iter()
        .map(|n| {
            serde_json::json!({
                "id": n.automation_id, "name": n.name, "focused":n.focused,
                "expanded":n.expanded, "value":format!("{:?}",n.value)
            })
        })
        .collect::<Vec<_>>();
    std::fs::write(
        format!("artifacts/native-dialog-case-{case:?}.json"),
        serde_json::to_string_pretty(&nodes)?,
    )?;
    Ok(())
}

async fn forward_tab_out(ui: &UiAutomation) -> anyhow::Result<()> {
    ui.find_by_id("name").await?.focus().await?;
    for _ in 0..5 {
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
    }
    ui.wait_for_id("imperative-close").focused(true).await?;
    Ok(())
}
async fn focus_out(ui: &UiAutomation, case: Case, mut expected: String) -> anyhow::Result<()> {
    ui.invoke_command(if case == Case::NonModalTriggerFocus {
        "dialog.focus-trigger"
    } else {
        "dialog.focus-outside"
    })
    .await?;
    ui.wait_for_id("inside-log").value(expected.clone()).await?;
    assert!(
        ui.semantics_snapshot()
            .await?
            .unique_node_by_automation_id("content")
            .is_some()
    );
    let final_target;
    if case == Case::NonModalTriggerFocus {
        ui.wait_for_id("trigger").focused(true).await?;
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.wait_for_id("name").focused(true).await?;
        ui.set_modifiers(ModifiersState::SHIFT).await?;
        ui.press_key(Key::Named(NamedKey::Tab)).await?;
        ui.set_modifiers(ModifiersState::empty()).await?;
        ui.wait_for_id("trigger").focused(true).await?;
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        expected.push_str("close:escape-key;complete:false;");
        final_target = "trigger";
    } else if matches!(case, Case::TrapFocusOut | Case::ModalFocusOut) {
        ui.press_key(Key::Named(NamedKey::Escape)).await?;
        expected.push_str("close:escape-key;complete:false;");
        final_target = "outside";
    } else {
        forward_tab_out(ui).await?;
        final_target = "imperative-close";
        if matches!(case, Case::NonModalFocusOut | Case::NonModalVetoFocusOut) {
            expected.push_str("close:focus-out;");
            if case == Case::NonModalVetoFocusOut {
                ui.wait_for_id("inside-log").value(expected).await?;
                assert!(
                    ui.semantics_snapshot()
                        .await?
                        .unique_node_by_automation_id("content")
                        .is_some()
                );
                return record(ui, case).await;
            }
            expected.push_str("complete:false;");
        } else {
            ui.wait_for_id("inside-log").value(expected.clone()).await?;
            if case == Case::NonModalLive {
                ui.find_by_id("name").await?.focus().await?;
                ui.invoke_command("dialog.enable-focus-out").await?;
                ui.render_frame().await?;
                forward_tab_out(ui).await?;
                expected.push_str("close:focus-out;complete:false;");
            } else {
                ui.press_key(Key::Named(NamedKey::Escape)).await?;
                expected.push_str("close:escape-key;complete:false;");
            }
        }
    }
    ui.wait_until_idle(Duration::from_secs(2)).await?;
    ui.wait_for_id("outside-log").value(expected).await?;
    ui.wait_for_id(final_target).focused(true).await?;
    record(ui, case).await
}
