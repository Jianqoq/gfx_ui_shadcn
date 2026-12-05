use gfx_ui_shadcn::{
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::Rect,
        ids::ElementId,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::{MotionPolicy, binding::BindingState},
        prelude::*,
        semantics::AutomationSnapshot,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{
        ToggleEvents, ToggleIconPosition, ToggleProps, ToggleSize, ToggleState, ToggleVariant,
    },
    toggle_group::{
        Orientation, ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState,
    },
};
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

const ICON: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 12h16m-6-6 6 6-6 6"/></svg>"#;

struct Case {
    style: Style,
    mode: Mode,
    orientation: Orientation,
    size_change: bool,
}
impl Case {
    fn current() -> Self {
        let preset = |key| std::env::var_os(key).is_some();
        Self {
            style: if preset("SHADCN_VEGA") {
                Style::Vega
            } else {
                Style::Nova
            },
            mode: if preset("SHADCN_DARK") {
                Mode::Dark
            } else {
                Mode::Light
            },
            orientation: if preset("SHADCN_TOGGLE_LAYOUT_VERTICAL") {
                Orientation::Vertical
            } else {
                Orientation::Horizontal
            },
            size_change: preset("SHADCN_TOGGLE_LAYOUT_SIZE"),
        }
    }

    fn names(&self) -> [&'static str; 4] {
        [
            if self.style == Style::Vega {
                "vega"
            } else {
                "nova"
            },
            if self.mode == Mode::Dark {
                "dark"
            } else {
                "light"
            },
            if self.orientation == Orientation::Vertical {
                "vertical"
            } else {
                "horizontal"
            },
            if self.size_change { "size" } else { "spacing" },
        ]
    }

    fn props(&self, target: bool) -> ToggleGroupProps<'static> {
        ToggleGroupProps {
            spacing: if self.size_change || target { 2.0 } else { 0.0 },
            size: Some(if self.size_change && target {
                ToggleSize::Sm
            } else {
                ToggleSize::Default
            }),
            variant: Some(ToggleVariant::Outline),
            accessible_name: Some("Display"),
        }
    }
}

struct Runtime {
    case: Case,
    theme: Theme,
    state: ToggleGroupState,
    items: Rc<RefCell<Vec<ElementId>>>,
}
#[derive(Clone, Copy)]
struct Sample {
    change: Option<bool>,
    time: Duration,
}
#[component(hierarchy:root {group},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    group: ToggleGroup,
    #[default(None)]
    runtime: Option<Runtime>,
    #[default(Rc::default())]
    sample: Rc<Cell<Option<Sample>>>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        if let Some(sample) = self.sample.take() {
            let runtime = self.runtime.as_ref().unwrap();
            if let Some(target) = sample.change {
                self.group.configure(
                    &runtime.theme,
                    &runtime.state,
                    runtime.case.props(target),
                    ToggleGroupEvents::default(),
                )?;
                ctx.motion_manager.update_animations()?;
            }
            for owner in runtime.items.borrow().iter() {
                for id in ctx.motion_manager.get_component_animations(owner) {
                    let binding = ctx.motion_manager.get(id).unwrap();
                    if !binding.duration.is_zero()
                        && matches!(
                            binding.state(),
                            BindingState::Running | BindingState::Paused
                        )
                    {
                        ctx.motion_manager.pause_animation(id);
                        ctx.motion_manager.get_mut(id).unwrap().seek(sample.time);
                    }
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
        let case = Case::current();
        let theme = Theme::new(case.mode, case.style);
        theme
            .motion
            .set(MotionPolicy::Animated(Duration::from_millis(150)));
        let state = ToggleGroupState::default();
        state.orientation.set(case.orientation);
        state.value.set(vec!["second".into()]);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.group.configure(
            &theme,
            &state,
            case.props(false),
            ToggleGroupEvents::default(),
        )?;
        self.group.automation_id("group");
        let items = Rc::new(RefCell::new(Vec::new()));
        for (name, label, icon) in [("first", "", Some(ICON)), ("second", "Toggle", None)] {
            let theme = theme.clone();
            let items = items.clone();
            self.group.handle().push_with(name, move |item, ctx| {
                item.configure(
                    ctx,
                    &theme,
                    &ToggleState::default(),
                    ToggleProps {
                        label,
                        icon,
                        accessible_name: Some(name),
                        icon_position: ToggleIconPosition::InlineStart,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )?;
                item.automation_id(name);
                items.borrow_mut().push(item.id());
                Ok(())
            })?;
        }
        for (name, change, micros) in [
            ("forward", Some(true), 37_500),
            ("reverse", Some(false), 17_744),
            ("settle", None, 150_000),
        ] {
            let request = self.sample.clone();
            let redraw = self.root.get_base().get_redraw_signal();
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    request.set(Some(Sample {
                        change,
                        time: Duration::from_micros(micros),
                    }));
                    redraw.set(true);
                    Ok(())
                }),
            )?;
        }
        self.runtime = Some(Runtime {
            case,
            theme,
            state,
            items,
        });
        Ok(())
    }
}

fn compare(snapshot: &AutomationSnapshot, initial: &AutomationSnapshot, expected: &Value) {
    let group = snapshot
        .unique_node_by_automation_id("group")
        .unwrap()
        .bounds;
    for (index, name) in ["first", "second"].into_iter().enumerate() {
        let node = snapshot.unique_node_by_automation_id(name).unwrap();
        assert_eq!(
            node.id,
            initial.unique_node_by_automation_id(name).unwrap().id
        );
        assert_eq!(node.pressed, Some(name == "second"));
        let b = node.bounds;
        for (actual, expected) in [b.x - group.x, b.y - group.y, b.width, b.height]
            .into_iter()
            .zip(expected["items"][index]["bounds"].as_array().unwrap())
        {
            let expected = expected.as_f64().unwrap();
            assert!(
                (f64::from(actual) - expected).abs() < 0.75,
                "{name} native {actual} vs Chromium {expected}"
            );
        }
    }
    assert!(
        snapshot
            .unique_node_by_automation_id("second")
            .unwrap()
            .focused
    );
}

#[app(hierarchy:window,args:())]
struct SampleApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "ToggleGroup live layout".into(),
        width: 370,
        height: 190,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-group-live-layout").step(
            "Retained native layout follows the official live ToggleGroup props",
            |ui| async move {
                let [style, mode, orientation, change] = Case::current().names();
                let fixture: Value = serde_json::from_str(include_str!(
                    "../tests/fixtures/toggle-group-layout-browser.json"
                ))?;
                let expected = fixture["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|report| {
                        report["style"] == style
                            && report["mode"] == mode
                            && report["orientation"] == orientation
                            && report["change"] == change
                    })
                    .unwrap();
                ui.wait_for_id("second").visible().await?;
                ui.find_by_id("first").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let before = ui.semantics_snapshot().await?;
                compare(&before, &before, &expected["rest"]);

                for (command, frame) in [
                    ("forward", &expected["forward"]["frames"][1]),
                    ("reverse", &expected["reverse"]["frames"][1]),
                    ("settle", &expected["rest"]),
                ] {
                    ui.invoke_command(command).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    compare(&ui.semantics_snapshot().await?, &before, frame);
                }
                if mode == "light" {
                    ui.invoke_command("forward").await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full().await?.save(format!(
                        "artifacts/native-toggle-group-layout-{style}-{orientation}-{change}.png"
                    ))?;
                }
                Ok(())
            },
        ),
    );
    AppRunner::new(SampleApp { window }).run(())
}
