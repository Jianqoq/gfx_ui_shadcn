//! Capture the real Windows Item at the source transition's authored sample times.
use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
    },
    item::{Item, ItemContent, ItemEvents, ItemProps, ItemRender, ItemTitle, ItemVariant},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

const TIMES: [u64; 3] = [0, 50, 100];
const CLIP: (u32, u32, u32, u32) = (28, 28, 232, 64);

#[component(hierarchy:root {subject {content {title {text}}} after}, prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    subject: Item,
    #[child]
    content: ItemContent,
    #[child]
    title: ItemTitle,
    #[child]
    text: Text,
    #[child]
    after: Rect,
    #[default(Rc::default())]
    seek: Rc<Cell<Option<u64>>>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        let Some(ms) = self.seek.take() else {
            return Ok(());
        };
        let time = Duration::from_millis(ms);
        ctx.motion_manager.update_animations()?;
        for track in ctx
            .motion_manager
            .get_component_animations(&self.subject.id())
        {
            let animation = ctx.motion_manager.get(track).unwrap();
            let duration = animation.duration;
            if duration.is_zero() || animation.is_completed() {
                continue;
            }
            ctx.motion_manager.pause_animation(track);
            ctx.motion_manager.get_mut(track).unwrap().seek(time);
            if time >= duration {
                ctx.motion_manager.resume_animation(track);
            }
        }
        ctx.motion_manager.update_animations()?;
        Ok(())
    }
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let theme = Theme::new(
            if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
                Mode::Dark
            } else {
                Mode::Light
            },
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .color(theme.tokens.get_val().background);
        self.subject.configure(
            ctx,
            &theme,
            ItemProps {
                render: ItemRender::Anchor {
                    href: Some("#notes"),
                },
                variant: ItemVariant::Outline,
                ..Default::default()
            },
            ItemEvents {
                on_navigate: Some(Rc::new(|_, _| Ok(()))),
            },
        )?;
        self.subject
            .position(absolute())
            .inset_left(px(32.0))
            .inset_top(px(32.0))
            .width(px(224.0))
            .height(px(56.0))
            .automation_id("subject");
        self.content.configure(ctx, &theme)?;
        self.title.configure(ctx, &theme)?;
        self.text
            .text("Release notes".to_owned())
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        self.after
            .position(absolute())
            .inset_left(px(32.0))
            .inset_top(px(108.0))
            .width(px(80.0))
            .height(px(24.0))
            .semantic_role(SemanticRole::Button)
            .accessible_name("After")
            .automation_id("after");
        self.after.interaction_handle().set_focus_target(true);
        self.after.interaction_handle().set_tab_stop(true);
        self.after.on_activated(ctx, |_| Ok(()));
        for ms in TIMES {
            let seek = self.seek.clone();
            let redraw = self.root.get_base().get_redraw_signal();
            ctx.register_command(
                self.id(),
                &Command::new(
                    format!("seek-{ms}"),
                    "Seek Item color transitions",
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
    let directory = PathBuf::from(
        std::env::var_os("SHADCN_ITEM_MOTION")
            .ok_or_else(|| anyhow::anyhow!("Missing Item motion artifact directory"))?,
    );
    ui.wait_for_id("subject").visible().await?;
    ui.move_mouse((300.0, 130.0)).await?;
    ui.screenshot_logical(CLIP)
        .await?
        .save(directory.join("native-initial.png"))?;
    for phase in ["hover", "leave", "focus", "blur"] {
        match phase {
            "hover" => ui.move_mouse((226.0, 50.0)).await?,
            "leave" => ui.move_mouse((300.0, 130.0)).await?,
            _ => {
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
        }
        for ms in TIMES {
            ui.invoke_command(format!("seek-{ms}")).await?;
            ui.wait_until_idle(Duration::from_secs(4)).await?;
            let snapshot = ui.semantics_snapshot().await?;
            let node = snapshot.unique_node_by_automation_id("subject").unwrap();
            assert_eq!(node.focused, phase == "focus", "{phase} at {ms} ms");
            assert_eq!(node.role, SemanticRole::Link);
            let b = node.bounds;
            assert_eq!((b.x, b.y, b.width, b.height), (32.0, 32.0, 224.0, 56.0));
            ui.screenshot_logical(CLIP)
                .await?
                .save(directory.join(format!("native-{phase}-{ms}.png")))?;
        }
    }
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "Item Motion".into(),
        width: 320,
        height: 144,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_ITEM_MOTION").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("item-motion").step("Capture Item motion", capture),
        );
    }
    AppRunner::new(App { window }).run(())
}
