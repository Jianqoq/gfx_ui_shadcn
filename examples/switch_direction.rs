//! Real native Switch geometry and focus under independent direction scopes.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    direction::{Direction, DirectionProvider},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        interaction::PointerEvents,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationNode, AutomationValue, SemanticValue},
        var::StateCell,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    switch::{Switch, SwitchProps, SwitchSize},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

const CONTROLS: [&str; 3] = ["primary", "small", "disabled"];

#[component(hierarchy:root { before context { inline { primary nested { small } disabled } } })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    context: DirectionProvider<Rect>,
    #[child]
    inline: LayoutDirectionProvider<Rect>,
    #[child]
    primary: Switch,
    #[child]
    nested: LayoutDirectionProvider<Rect>,
    #[child]
    small: Switch,
    #[child]
    disabled: Switch,
}

fn appearance() -> (&'static str, &'static str, Theme) {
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
        let (_, _, theme) = appearance();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.root.id())?;
        at(self.before.as_mut(), (18., 32.));
        self.before.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Before",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.before.automation_id("before");

        let context = StateCell::new(Direction::Ltr);
        self.context.set_pointer_events(PointerEvents::None);
        let inline = StateCell::new(LayoutDirection::Ltr);
        self.context
            .width(pct(100.))
            .height(pct(100.))
            .configure(ctx, Some(&context))?;
        self.inline
            .width(pct(100.))
            .height(pct(100.))
            .configure(ctx, &inline)?;
        at(self.nested.as_mut(), (184., 39.));
        self.nested
            .width(px(44.))
            .height(px(30.))
            .configure(ctx, LayoutDirection::Ltr)?;

        let changes = StateCell::new(0);
        for (switch, id, name, position, size) in [
            (
                &mut self.primary,
                "primary",
                "Alerts",
                (117., 37.),
                SwitchSize::Default,
            ),
            (&mut self.small, "small", "Nested", (0., 0.), SwitchSize::Sm),
            (
                &mut self.disabled,
                "disabled",
                "Disabled",
                (117., 88.),
                SwitchSize::Sm,
            ),
        ] {
            let state = CheckableState::new(id != "primary");
            state.disabled.set(id == "disabled");
            let count = changes.clone();
            switch.configure(
                ctx,
                &theme,
                &state,
                SwitchProps {
                    accessible_name: name,
                    size,
                },
                CheckableEvents::new(move |_, _| {
                    count.set(count.get_val() + 1);
                    Ok(ChangeDecision::Accept)
                }),
            )?;
            at(switch.as_mut(), position);
            switch.automation_id(id);
            if id == "primary" {
                switch.set_pointer_events(PointerEvents::Auto);
            }
            switch.thumb.automation_id(format!("{id}-thumb"));
        }

        let observed = StateCell::new(false);
        let output = observed.clone();
        let owner = self.primary.id();
        ctx.on_layout_inputs_prepared(self.id(), move |ctx| {
            output.set_if_changed(ctx.focus_visible_element() == Some(owner));
            Ok(false)
        })?;
        self.root
            .automation_id("data")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(
                    json!({
                        "changes": changes.get_val(), "focusVisible": observed.get_val(),
                    })
                    .to_string(),
                )
            }));
        let context_rtl = context.clone();
        ctx.register_command(
            self.id(),
            &Command::new("context-rtl", "Context RTL", move |_| {
                context_rtl.set(Direction::Rtl);
                Ok(())
            }),
        )?;
        let inline_rtl = inline.clone();
        ctx.register_command(
            self.id(),
            &Command::new("layout-rtl", "Layout RTL", move |_| {
                inline_rtl.set(LayoutDirection::Rtl);
                Ok(())
            }),
        )?;
        ctx.register_command(
            self.id(),
            &Command::new("reset", "Restore direction", move |_| {
                inline.set(LayoutDirection::Ltr);
                context.set(Direction::Ltr);
                Ok(())
            }),
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn bounds(node: &AutomationNode) -> [f32; 4] {
    let b = node.bounds;
    [b.x, b.y, b.width, b.height]
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let directory = std::env::var_os("SHADCN_SWITCH_DIRECTION_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/switch-direction".into());
    std::fs::create_dir_all(&directory)?;
    ui.wait_for_id("primary").visible().await?;
    let mut states = Vec::new();
    let mut identities = None;
    for phase in [
        "initial",
        "checked",
        "context-only",
        "layout-rtl",
        "rtl-space",
        "rtl-padded",
        "reset",
    ] {
        match phase {
            "checked" => {
                ui.find_by_id("before").await?.click().await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;
            }
            "context-only" => ui.invoke_command("context-rtl").await?,
            "layout-rtl" => ui.invoke_command("layout-rtl").await?,
            "rtl-space" => ui.press_key(Key::Named(NamedKey::Space)).await?,
            "rtl-padded" => {
                ui.find_by_id("before").await?.click().await?;
                ui.click((158., 45.), MouseButton::Left).await?;
            }
            "reset" => ui.invoke_command("reset").await?,
            _ => {}
        }
        ui.move_mouse((241., 121.)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let focus = snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.as_deref());
        let node = |id| {
            snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("missing {id} during {phase}"))
        };
        let mut controls = BTreeMap::new();
        let mut current_ids = Vec::new();
        for id in CONTROLS {
            let track = node(id)?;
            let thumb_id = format!("{id}-thumb");
            let thumb = snapshot
                .unique_node_by_automation_id(&thumb_id)
                .ok_or_else(|| anyhow::anyhow!("missing {thumb_id} during {phase}"))?;
            current_ids.extend([track.id, thumb.id]);
            controls.insert(
                id,
                json!({
                    "trackBox": bounds(track), "thumbBox": bounds(thumb), "checked": track.checked,
                }),
            );
        }
        let initial = identities.get_or_insert_with(|| current_ids.clone());
        assert_eq!(*initial, current_ids, "ownership changed during {phase}");
        let Some(AutomationValue::Text(data)) = &node("data")?.value else {
            anyhow::bail!("missing focus readout");
        };
        let mut state: Value = serde_json::from_str(data)?;
        state["phase"] = json!(phase);
        state["focus"] = json!(focus);
        state["controls"] = json!(controls);
        states.push(state);
        ui.screenshot_logical((0, 0, 260, 140))
            .await?
            .save(directory.join(format!("native-{style}-{mode}-{phase}.png")))?;
    }
    std::fs::write(
        directory.join(format!("native-{style}-{mode}.json")),
        serde_json::to_vec_pretty(&json!({"style":style, "mode":mode, "states":states}))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Switch direction".into(),
        width: 260,
        height: 140,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("switch-direction").step("retained scope changes", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
