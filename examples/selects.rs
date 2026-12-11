//! Native Select trigger/value acceptance. Popup and full Select parity remain in progress.
#[path = "selects/accessibility.rs"]
mod accessibility;
#[path = "support/select_accessibility_fixture.rs"]
mod accessibility_fixture;
#[path = "selects/anchor_geometry.rs"]
mod anchor_capture;
#[path = "support/select_anchor_geometry.rs"]
mod anchor_geometry;
#[path = "support/capture.rs"]
mod capture;
#[path = "selects/direction.rs"]
mod direction;
#[path = "selects/dynamic.rs"]
mod dynamic;
#[path = "support/select_fixture.rs"]
mod fixture;
#[path = "selects/focus.rs"]
mod focus;
#[path = "support/select_focus_fixture.rs"]
mod focus_fixture;
#[path = "selects/form.rs"]
mod form;
#[path = "support/select_form_fixture.rs"]
mod form_fixture;
#[path = "../tests/support/frames.rs"]
mod frames;
#[path = "selects/hidden_items.rs"]
mod hidden_items;
#[path = "selects/manual_unmount.rs"]
mod manual_unmount;
#[path = "selects/nested.rs"]
mod nested;
#[path = "selects/pointer.rs"]
mod pointer;
#[path = "selects/pointer_chords.rs"]
mod pointer_chords;
#[path = "selects/popup.rs"]
mod popup;
#[path = "selects/removal.rs"]
mod removal;
#[path = "support/select_removal_fixture.rs"]
mod removal_fixture;
#[path = "selects/scroll.rs"]
mod scroll;
use gfx_ui_shadcn::{
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, WidgetInit},
        elements::DynChildren,
        macros::{app, component},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER},
};
use std::time::Duration;
#[component(hierarchy:root)]
struct Scene {
    #[child]
    root: DynChildren,
    #[default(gfx_ui::var::StateCell::new(false))]
    anchor_geometry_checked: gfx_ui::var::StateCell<bool>,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        if anchor_capture::enabled() {
            anchor_capture::register(self, ctx)?;
        }
        let populate = if manual_unmount::enabled() {
            manual_unmount::populate
        } else if direction::enabled() {
            direction::populate
        } else if nested::enabled() {
            nested::populate
        } else if std::env::var_os("SHADCN_SELECT_FORM").is_some() {
            form_fixture::populate
        } else if std::env::var_os("SHADCN_SELECT_ACCESSIBILITY").is_some() {
            accessibility_fixture::populate
        } else if std::env::var_os("SHADCN_SELECT_REMOVAL").is_some() {
            removal_fixture::populate
        } else if hidden_items::enabled() || std::env::var_os("SHADCN_SELECT_FOCUS").is_some() {
            focus_fixture::populate
        } else {
            fixture::populate
        };
        populate(
            &mut self.root,
            if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
                Style::Vega
            } else {
                Style::Nova
            },
        )?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let (width, height) = if direction::enabled() {
        (520, 400)
    } else {
        (1040, 1100)
    };
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Select".into(),
        width,
        height,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            "vega"
        } else {
            "nova"
        };
        std::fs::create_dir_all("artifacts")?;
        let scenario = gfx_ui::automation::AutomationScenario::new("native-selects").step(
            "closed native Select parts and source geometry",
            move |ui| async move {
                ui.wait_for_id("light-default-trigger").visible().await?;
                ui.move_mouse((1000.0, 1050.0)).await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let snapshot = ui.semantics_snapshot().await?;
                for mode in ["light", "dark"] {
                    let id = format!("{mode}-default-trigger");
                    let default = snapshot
                        .unique_node_by_automation_id(&id)
                        .ok_or_else(|| anyhow::anyhow!("missing native Select trigger"))?;
                    assert_eq!(default.role, gfx_ui::semantics::SemanticRole::ComboBox);
                    assert_eq!(default.bounds.width, 220.0);
                }
                std::fs::write(
                    format!("artifacts/native-selects-{style}.json"),
                    serde_json::to_string_pretty(&capture::metrics(&snapshot))?,
                )?;
                ui.screenshot_full()
                    .await?
                    .save(format!("artifacts/native-selects-{style}.png"))?;
                Ok(())
            },
        );
        window = window.spawn_automation_test(
            1,
            if manual_unmount::enabled() {
                manual_unmount::scenario(style)
            } else if direction::enabled() {
                direction::scenario(style)
            } else if nested::enabled() {
                nested::scenario(style)
            } else if anchor_capture::enabled() {
                anchor_capture::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_FORM").is_some() {
                form::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_ACCESSIBILITY").is_some() {
                accessibility::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_REMOVAL").is_some() {
                removal::scenario(style)
            } else if hidden_items::enabled() {
                hidden_items::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_FOCUS").is_some() {
                focus::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_DYNAMIC").is_some() {
                dynamic::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_SCROLL").is_some() {
                scroll::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_POINTER_CHORD").is_some() {
                pointer_chords::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_POINTER").is_some() {
                pointer::scenario(style)
            } else if std::env::var_os("SHADCN_SELECT_POPUP").is_some() {
                popup::scenario(style)
            } else {
                scenario
            },
        );
    }
    AppRunner::new(Demo { window })
        .on_message::<anchor_capture::Capture>(|request, app, _| {
            anchor_capture::check(&mut app.window, &request)
        })
        .run(())
}
