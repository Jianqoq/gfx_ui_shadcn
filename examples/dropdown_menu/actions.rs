//! Native counterpart of reference/menu-actions.tsx. The first authored handler
//! predates both configurations. A second handler is attached to the retained row.
use super::scene::{EVENTS, note};
use gfx_ui_shadcn::{
    checkable::{ChangeDecision, CheckableEvents},
    dropdown_menu::*,
    gfx_ui::{
        automation::UiAutomation,
        build::Widget,
        input::{Key, NamedKey},
        layout::StyleExt,
        var::StateCell,
    },
    theme::Theme,
};
use std::time::Duration;

pub fn enabled() -> bool {
    std::env::var_os("SHADCN_MENU_ACTIONS").is_some()
}

pub fn rows(
    popup: &mut DropdownMenuContent,
    theme: &Theme,
    menu: &DropdownMenuContext,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let rows = popup.body();
    let (t, m) = (theme.clone(), menu.clone());
    rows.push_with::<DropdownMenuItem, _>(move |row, ctx| {
        row.automation_id("command");
        row.on_activated(ctx, |_| {
            note("before");
            Ok(())
        });
        for name in ["stale", "command"] {
            row.configure(
                ctx,
                &t,
                &m,
                DropdownMenuItemProps::new("Save"),
                DropdownMenuItemEvents::new(move |_| {
                    note(name);
                    Ok(ChangeDecision::Accept)
                }),
            )?;
        }
        let first = StateCell::new(true);
        row.on_activated(ctx, move |e| {
            note("after");
            if first.get_val() {
                first.set(false);
                e.prevent_component_action();
            }
            Ok(())
        });
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let (t, m) = (theme.clone(), menu.clone());
    rows.push_with::<DropdownMenuItem, _>(move |row, ctx| {
        row.configure(
            ctx,
            &t,
            &m,
            DropdownMenuItemProps::new("Show guides"),
            Default::default(),
        )?;
        row.automation_id("hidden").visible(false);
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let (t, m) = (theme.clone(), menu.clone());
    rows.push_with::<DropdownMenuCheckboxItem, _>(move |row, ctx| {
        row.automation_id("grid");
        let first = StateCell::new(true);
        row.on_activated(ctx, move |e| {
            note("grid-press");
            if first.get_val() {
                first.set(false);
                e.prevent_component_action();
            } else {
                e.prevent_default();
            }
            Ok(())
        });
        row.configure(
            ctx,
            &t,
            &m,
            DropdownMenuItemProps::new("Show grid"),
            &DropdownMenuCheckboxState::new(false),
            CheckableEvents::new(|value, _| {
                note(format!("grid:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let (t, m) = (theme.clone(), menu.clone());
    rows.push_with::<DropdownMenuRadioGroup<&'static str>, _>(move |group, ctx| {
        group.configure(
            ctx,
            &m,
            &DropdownMenuRadioState::new(Some("name")),
            DropdownMenuRadioEvents::new(|value, _| {
                note(format!("sort:{value}"));
                Ok(ChangeDecision::Accept)
            }),
        )?;
        for id in ["name", "date"] {
            let (t, context) = (t.clone(), group.context());
            group
                .body()
                .push_with::<DropdownMenuRadioItem, _>(move |item, ctx| {
                    item.automation_id(id);
                    item.configure(ctx, &t, &context, id, DropdownMenuItemProps::new(id))?;
                    item.on_activated(ctx, move |_| {
                        note(format!("press:{id}"));
                        Ok(())
                    });
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let (t, m) = (theme.clone(), menu.clone());
    rows.push_with::<DropdownMenuRadioGroup<&'static str>, _>(move |group, ctx| {
        let locked = DropdownMenuRadioState::new(Some("red"));
        locked.disabled.set(true);
        group.configure(
            ctx,
            &m,
            &locked,
            DropdownMenuRadioEvents::new(|_, _| {
                note("disabled-change");
                Ok(ChangeDecision::Accept)
            }),
        )?;
        let (t, context) = (t.clone(), group.context());
        group
            .body()
            .push_with::<DropdownMenuRadioItem, _>(move |item, ctx| {
                item.automation_id("red");
                item.configure(ctx, &t, &context, "red", DropdownMenuItemProps::new("Red"))?;
                item.on_activated(ctx, |_| {
                    note("disabled-press");
                    Ok(())
                });
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    let (t, m) = (theme.clone(), menu.clone());
    rows.push_with::<DropdownMenuCheckboxItem, _>(move |item, ctx| {
        item.automation_id("reject");
        item.configure(
            ctx,
            &t,
            &m,
            DropdownMenuItemProps {
                close_on_click: Some(true),
                ..DropdownMenuItemProps::new("Show labels")
            },
            &DropdownMenuCheckboxState::default(),
            CheckableEvents::new(|_, _| {
                note("rejected");
                Ok(ChangeDecision::Cancel)
            }),
        )?;
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

async fn check(ui: &UiAutomation, events: &[&str], grid: bool, date: bool) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    let log = std::mem::take(&mut *EVENTS.lock().unwrap());
    anyhow::ensure!(log == events, "expected {events:?}, got {log:?}");
    let tree = ui.semantics_snapshot().await?;
    for (id, value) in [("grid", grid), ("date", date), ("name", !date)] {
        let row = tree.unique_node_by_automation_id(id).unwrap();
        anyhow::ensure!(
            row.checked == Some(value),
            "{id} expected {value}, got {:?}",
            row.checked
        );
    }
    Ok(())
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    ui.find_by_id("trigger").await?.click().await?;
    ui.wait_for_id("command").visible().await?;
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    EVENTS.lock().unwrap().clear();
    ui.find_by_id("command").await?.click().await?;
    check(&ui, &["before", "after"], false, false).await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("grid").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::ArrowUp)).await?;
    ui.wait_for_id("command").focused(true).await?;
    for c in ["s", "h", "o", "w"] {
        ui.press_key(Key::Character(c.into())).await?;
    }
    ui.wait_for_id("grid").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    ui.press_key(Key::Character("l".into())).await?;
    check(&ui, &[], false, false).await?;
    ui.wait_for_id("reject").focused(true).await?;
    // A failed match ends the session. A fresh Space must still press the row.
    ui.press_key(Key::Character("x".into())).await?;
    ui.find_by_id("grid").await?.hover().await?;
    ui.wait_for_id("grid").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Space)).await?;
    check(&ui, &["grid-press"], false, false).await?;
    ui.find_by_id("grid").await?.click().await?;
    check(&ui, &["grid-press", "grid:true"], true, false).await?;
    ui.find_by_id("name").await?.click().await?;
    check(&ui, &["press:name", "sort:name"], true, false).await?;
    ui.find_by_id("date").await?.click().await?;
    check(&ui, &["press:date", "sort:date"], true, true).await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("red").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    check(&ui, &[], true, true).await?;
    ui.press_key(Key::Named(NamedKey::Home)).await?;
    ui.wait_for_id("command").focused(true).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    ui.wait_for_id("trigger").focused(true).await?;
    let log = std::mem::take(&mut *EVENTS.lock().unwrap());
    anyhow::ensure!(
        log == ["before", "after", "command", "root:false:item-press"],
        "unexpected activation {log:?}"
    );
    ui.find_by_id("trigger").await?.click().await?;
    let reject = ui.wait_for_id("reject").visible().await?;
    EVENTS.lock().unwrap().clear();
    reject.click().await?;
    ui.wait_for_id("trigger").focused(true).await?;
    let log = EVENTS.lock().unwrap();
    anyhow::ensure!(
        *log == ["rejected", "root:false:item-press"],
        "unexpected rejected action {log:?}"
    );
    Ok(())
}
