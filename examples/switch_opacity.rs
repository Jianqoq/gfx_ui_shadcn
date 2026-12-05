//! Sample the actual native compositing of the retained Switch and its authored overflow.
use gfx_ui_shadcn::{
    checkable::CheckableState,
    gfx_ui::{
        Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        interaction::PointerEvents,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    label::{Label, LabelProps},
    style::Style,
    switch::{SwitchProps, SwitchRender, SwitchRenderProps, SwitchSize},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{path::PathBuf, time::Duration};

const SIZE: (u32, u32) = (150, 124);
const PHASES: [&str; 9] = [
    "initial",
    "focused",
    "disabled",
    "enabled",
    "disabled-unfocused",
    "sibling-label",
    "wrapped-label",
    "wrapped-switch",
    "disabled-labels",
];

#[component(hierarchy:root {red blue})]
struct Authored {
    #[child]
    root: Rect,
    #[child]
    red: Rect,
    #[child]
    blue: Rect,
}

#[component(hierarchy:root {switch sibling sibling_label sibling_switch wrapped_label {wrapped_switch}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    switch: SwitchRender<Authored>,
    #[child]
    sibling: Rect,
    #[child]
    sibling_label: Label,
    #[child]
    sibling_switch: SwitchRender<Rect>,
    #[child]
    wrapped_label: Label,
    #[child]
    wrapped_switch: SwitchRender<Rect>,
}

fn theme() -> (&'static str, &'static str, Theme) {
    let (style, style_name) = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        (Style::Vega, "vega")
    } else {
        (Style::Nova, "nova")
    };
    let (mode, mode_name) = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        (Mode::Dark, "dark")
    } else {
        (Mode::Light, "light")
    };
    (style_name, mode_name, Theme::new(mode, style))
}

fn at(widget: &mut impl StyleExt, (left, top): (f32, f32)) {
    widget
        .position(absolute())
        .inset_left(px(left))
        .inset_top(px(top));
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = theme();
        let state = CheckableState::default();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        self.switch.configure_render(
            ctx,
            &theme,
            &state,
            SwitchRenderProps {
                switch: SwitchProps {
                    accessible_name: "Painted Switch",
                    size: SwitchSize::Sm,
                },
                ..Default::default()
            },
            Default::default(),
        )?;
        self.switch.automation_id("switch");
        self.switch.thumb.automation_id("thumb");
        at(self.switch.as_mut(), (48., 42.));
        for (widget, id, point, color, layer) in [
            (&mut self.switch.root.red, "red", (18., -8.), Color::RED, 1),
            (
                &mut self.switch.root.blue,
                "blue",
                (26., -4.),
                Color::BLUE,
                2,
            ),
        ] {
            // Tailwind's absolute coordinates begin at the native Switch's one-pixel inner edge.
            at(widget.as_mut(), point);
            widget
                .width(px(26.))
                .height(px(8.))
                .color(color)
                .automation_id(id);
            widget
                .paint_layer(layer)
                .set_pointer_events(PointerEvents::None);
        }
        at(self.sibling.as_mut(), (120., 37.));
        self.sibling
            .width(px(12.))
            .height(px(12.))
            .color(Color::GREEN)
            .automation_id("sibling");

        let labels = CheckableState::default();
        let mut wrapped = CheckableState::new(false);
        wrapped.disabled = labels.disabled.clone();
        for (label, control, state, id, text, label_at, switch_at) in [
            (
                &mut self.sibling_label,
                &mut self.sibling_switch,
                &labels,
                "sibling",
                "Sibling label",
                (15., 70.),
                (100., 67.),
            ),
            (
                &mut self.wrapped_label,
                &mut self.wrapped_switch,
                &wrapped,
                "wrapped",
                "Wrapped label",
                (15., 97.),
                (85., -3.),
            ),
        ] {
            control.configure_render(
                ctx,
                &theme,
                state,
                SwitchRenderProps {
                    native_button: true,
                    ..Default::default()
                },
                Default::default(),
            )?;
            label.configure(
                ctx,
                &theme,
                LabelProps {
                    text,
                    target: Some(control.id()),
                    ..Default::default()
                },
            )?;
            label.link().connect(ctx, control.as_mut())?;
            label
                .automation_id(format!("{id}-label"))
                .width(px(132.))
                .height(px(20.));
            control.automation_id(format!("{id}-switch"));
            at(label.as_mut(), label_at);
            at(control.as_mut(), switch_at);
        }
        ctx.register_command(
            self.id(),
            &Command::new("disable-labels", "Disable labelled switches", move |_| {
                labels.disabled.set(true);
                Ok(())
            }),
        )?;

        for (id, disabled, blur) in [
            ("disable", true, false),
            ("enable", false, false),
            ("disable-unfocused", true, true),
        ] {
            let source = state.disabled.clone();
            ctx.register_command(
                self.id(),
                &Command::new(id, id, move |event| {
                    if blur {
                        event.request_clear_focus();
                    }
                    source.set(disabled);
                    Ok(())
                }),
            )?;
        }
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = theme();
    let path = std::env::var_os("SHADCN_SWITCH_OPACITY_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/switch-opacity".into());
    std::fs::create_dir_all(&path)?;
    ui.wait_for_id("switch").visible().await?;
    let mut states = Vec::new();
    let mut identities = None;
    for (index, phase) in PHASES.into_iter().enumerate() {
        match phase {
            "focused" => ui.press_key(Key::Named(NamedKey::Tab)).await?,
            "disabled" => ui.invoke_command("disable").await?,
            "enabled" => ui.invoke_command("enable").await?,
            "disabled-unfocused" => ui.invoke_command("disable-unfocused").await?,
            "sibling-label" => ui.click((30., 77.), MouseButton::Left).await?,
            "wrapped-label" => ui.click((30., 104.), MouseButton::Left).await?,
            "wrapped-switch" => ui.find_by_id("wrapped-switch").await?.click().await?,
            "disabled-labels" => {
                ui.invoke_command("disable-labels").await?;
                ui.click((30., 77.), MouseButton::Left).await?;
                ui.click((30., 104.), MouseButton::Left).await?;
            }
            _ => {}
        }
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let switch = snapshot.unique_node_by_automation_id("switch").unwrap();
        let mut boxes = serde_json::Map::new();
        let mut ids = Vec::new();
        for id in ["switch", "thumb", "red", "blue", "sibling"] {
            let node = snapshot.unique_node_by_automation_id(id).unwrap();
            let b = node.bounds;
            boxes.insert(id.into(), json!([b.x, b.y, b.width, b.height]));
            ids.push(node.id);
        }
        assert_eq!(identities.get_or_insert_with(|| ids.clone()), &ids);
        let mut labelled = serde_json::Map::new();
        for key in ["sibling", "wrapped"] {
            let label_id = format!("{key}-label");
            let switch_id = format!("{key}-switch");
            let label = snapshot.unique_node_by_automation_id(&label_id).unwrap();
            let control = snapshot.unique_node_by_automation_id(&switch_id).unwrap();
            assert_eq!(control.labelled_by, [label.id]);
            assert!(control.name.as_deref().is_none_or(str::is_empty));
            labelled.insert(
                key.into(),
                json!({"checked":control.checked, "disabled":control.disabled, "label":label_id}),
            );
        }
        states.push(
            json!({"phase":phase, "focused":switch.focused, "disabled":switch.disabled,
            "boxes":boxes, "labelled":labelled}),
        );
        if index < 5 {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(path.join(format!("native-{style}-{mode}-{phase}.png")))?;
        }
    }
    std::fs::write(
        path.join(format!("native-{style}-{mode}.json")),
        serde_json::to_vec_pretty(&json!({"style":style, "mode":mode, "states":states}))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Switch root opacity".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("switch-opacity").step("Switch retained paint", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
