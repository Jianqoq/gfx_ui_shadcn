//! Sample the real native popup timelines at the Chromium fixture's authored times.
use super::Case;
use gfx_ui_shadcn::gfx_ui::{
    Command,
    automation::UiAutomation,
    build::{BuildContext, Widget},
    ids::ElementId,
    input::{Key, NamedKey},
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{cell::Cell, rc::Rc, time::Duration};

#[derive(Default)]
pub struct Capture {
    pub file: Cell<Option<ElementId>>,
    pub export: Cell<Option<ElementId>>,
    request: Cell<Option<Seek>>,
}

#[derive(Clone, Copy)]
struct Seek {
    nested: bool,
    time: Duration,
    deferred: bool,
}

impl Capture {
    pub fn install(
        self: &Rc<Self>,
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        for (nested, name) in [(false, "file"), (true, "export")] {
            for ms in [0, 50, 100] {
                let capture = self.clone();
                let redraw = owner.get_base().get_redraw_signal();
                ctx.register_command(
                    owner.id(),
                    &Command::new(
                        format!("menubar.{name}.{ms}"),
                        "Seek menu Motion",
                        move |_| {
                            capture.request.set(Some(Seek {
                                nested,
                                time: Duration::from_millis(ms),
                                deferred: false,
                            }));
                            redraw.set(true);
                            Ok(())
                        },
                    ),
                )?;
            }
        }
        Ok(())
    }

    pub fn prepare(
        &self,
        ctx: &mut BuildContext,
        owner: &impl Widget,
    ) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let Some(seek) = self.request.take() else {
            return Ok(());
        };
        let menu = if seek.nested {
            self.export.get()
        } else {
            self.file.get()
        }
        .ok_or_else(|| anyhow::anyhow!("Missing motion fixture popup owner"))?;
        ctx.motion_manager.update_animations()?;
        let track = ctx
            .motion_manager
            .get_component_animations(&menu)
            .into_iter()
            .find(|id| {
                ctx.motion_manager
                    .get(*id)
                    .is_some_and(|track| !track.is_completed())
            });
        let Some(track) = track else {
            // Scene prepares before its popup children. Escape can commit the close before
            // that child's next prepare starts the exit timeline.
            if seek.deferred {
                return Err(anyhow::anyhow!("Missing active fixture popup timeline").into());
            }
            self.request.set(Some(Seek {
                deferred: true,
                ..seek
            }));
            owner.get_base().get_redraw_signal().set(true);
            return Ok(());
        };
        ctx.motion_manager.pause_animation(track);
        let duration = ctx.motion_manager.get(track).unwrap().duration;
        assert_eq!(duration, Duration::from_millis(100));
        ctx.motion_manager.get_mut(track).unwrap().seek(seek.time);
        if seek.time >= duration {
            ctx.motion_manager.resume_animation(track);
        }
        ctx.motion_manager.update_animations()?;
        Ok(())
    }
}

pub async fn run(ui: UiAutomation) -> anyhow::Result<()> {
    let case = Case::current();
    ui.wait_for_id("file").visible().await?.focus().await?;
    let mut phases = Vec::new();
    for (phase, name, key) in [
        ("enter", "file", NamedKey::ArrowDown),
        ("enter", "export", NamedKey::ArrowRight),
        ("exit", "export", NamedKey::Escape),
        ("exit", "file", NamedKey::Escape),
    ] {
        let id = format!("{name}-menu");
        if phase == "enter" && name == "export" {
            ui.press_key(Key::Named(NamedKey::End)).await?;
        }
        ui.press_key(Key::Named(key)).await?;
        if phase == "enter" {
            ui.wait_for_id(&id).visible().await?;
        }
        let mut frames = Vec::new();
        for ms in [0, 50, 100] {
            ui.invoke_command(format!("menubar.{name}.{ms}")).await?;
            ui.wait_until_idle(Duration::from_secs(4)).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let popup = snapshot.unique_node_by_automation_id(&id);
            if phase == "exit" && ms == 100 {
                assert!(
                    popup.is_none_or(|node| !node.visible),
                    "{id} should have retired"
                );
                continue;
            }
            let bounds = popup
                .ok_or_else(|| anyhow::anyhow!("Missing {phase} {id} at {ms} ms"))?
                .bounds;
            frames.push(json!({"ms": ms, "x": bounds.x, "y": bounds.y,
                "width": bounds.width, "height": bounds.height}));
        }
        phases.push(json!({"id": id, "phase": phase, "frames": frames}));
    }
    let executable = std::fs::read(std::env::current_exe()?)?;
    std::fs::write(
        format!(
            "artifacts/native-menubar-motion-{}-{}.json",
            case.style, case.mode
        ),
        serde_json::to_vec_pretty(&json!({
            "executable": format!("{:x}", Sha256::digest(executable)),
            "phases": phases,
        }))?,
    )?;
    Ok(())
}
