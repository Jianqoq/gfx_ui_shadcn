use gfx_ui_shadcn::{
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::Rect,
        input::{Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

const TIMES: [u64; 3] = [0, 75, 150];

#[component(hierarchy:root {subject after}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    subject: Checkbox,
    #[child]
    after: Checkbox,
    #[default(Rc::default())]
    seek: Rc<Cell<Option<u64>>>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        if let Some(ms) = self.seek.take() {
            ctx.motion_manager.update_animations()?;
            for id in ctx
                .motion_manager
                .get_component_animations(&self.subject.id())
            {
                let track = ctx.motion_manager.get(id).unwrap();
                let duration = track.duration;
                if duration.is_zero() || track.is_completed() {
                    continue;
                }
                let time = Duration::from_millis(ms);
                ctx.motion_manager.pause_animation(id);
                ctx.motion_manager.get_mut(id).unwrap().seek(time);
                if time >= duration {
                    // Finish this phase without rewinding its settled tracks in the next one.
                    ctx.motion_manager.resume_animation(id);
                }
            }
            ctx.motion_manager.update_animations()?;
        }
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let theme = Theme::new(mode, style);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        for (checkbox, name, left) in [
            (&mut self.subject, "primary", 56.0),
            (&mut self.after, "after", 184.0),
        ] {
            checkbox.configure(
                ctx,
                &theme,
                &CheckableState::default(),
                CheckboxProps {
                    accessible_name: name,
                    ..Default::default()
                },
                CheckableEvents::default(),
            )?;
            checkbox
                .as_mut()
                .position(absolute())
                .inset_left(px(left))
                .inset_top(px(32.0));
            checkbox.automation_id(name);
        }
        for ms in TIMES {
            let seek = self.seek.clone();
            let redraw = self.root.get_base().get_redraw_signal();
            ctx.register_command(
                self.id(),
                &Command::new(
                    format!("seek-{ms}"),
                    "Seek the Checkbox's native Motion tracks",
                    move |_| {
                        seek.set(Some(ms));
                        redraw.set(true);
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(
        std::env::var_os("SHADCN_CHECKBOX_MOTION_ARTIFACTS")
            .ok_or_else(|| anyhow::anyhow!("expected SHADCN_CHECKBOX_MOTION_ARTIFACTS"))?,
    );
    let timeout = Duration::from_secs(4);
    ui.wait_for_id("primary").visible().await?;
    for phase in ["toggle", "focus"] {
        if phase == "toggle" {
            ui.click((64.0, 40.0), MouseButton::Left).await?;
        } else {
            ui.find_by_id("after").await?.focus().await?;
            ui.set_modifiers(ModifiersState::SHIFT).await?;
            ui.press_key(Key::Named(NamedKey::Tab)).await?;
            ui.set_modifiers(ModifiersState::empty()).await?;
        }
        for ms in TIMES {
            ui.invoke_command(format!("seek-{ms}")).await?;
            ui.wait_until_idle(timeout).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let node = snapshot.unique_node_by_automation_id("primary").unwrap();
            assert_eq!(node.checked, Some(true));
            assert!(node.focused);
            let bounds = node.bounds;
            assert_eq!(
                (bounds.x, bounds.y, bounds.width, bounds.height),
                (56.0, 32.0, 16.0, 16.0)
            );
            ui.screenshot_logical((52, 28, 24, 24))
                .await?
                .save(output.join(format!("native-{phase}-{ms}.png")))?;
        }
    }
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Checkbox motion".into(),
        width: 240,
        height: 132,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("checkbox-motion").step("Capture projected paint", capture),
    );
    AppRunner::new(App { window }).run(())
}
