//! Real FieldLabel focus paint with associated and unrelated native descendants.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    checkable::{CheckableEvents, CheckableState},
    field::{
        Field, FieldContext, FieldLabel, FieldLabelProps, FieldProps, FieldState, LabelPlacement,
    },
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
    },
    style::Style,
    switch::{Switch, SwitchProps, SwitchSize},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

#[component(hierarchy:root { before group bare outside })]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    group: FieldLabel,
    #[child]
    bare: FieldLabel,
    #[child]
    outside: Switch,
}

#[component(hierarchy:root { peer wrapped invalid })]
struct Body {
    #[child]
    root: Field,
    #[child]
    peer: Button,
    #[child]
    wrapped: Switch,
    #[child]
    invalid: Switch,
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

fn setup_button(
    button: &mut Box<Button>,
    ctx: &mut BuildContext,
    theme: &Theme,
    id: &str,
    label: &str,
    position: (f32, f32),
) -> anyhow::Result<()> {
    button.configure(
        ctx,
        theme,
        ButtonProps {
            label,
            size: ButtonSize::Sm,
            variant: ButtonVariant::Outline,
            ..Default::default()
        },
        ButtonEvents::default(),
    )?;
    at(button.as_mut(), position);
    button.automation_id(id);
    Ok(())
}

fn setup_switch(
    switch: &mut Box<Switch>,
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &CheckableState,
    id: &str,
    props: SwitchProps<'_>,
    position: (f32, f32),
) -> anyhow::Result<()> {
    switch.configure(ctx, theme, state, props, CheckableEvents::default())?;
    at(switch.as_mut(), position);
    switch.automation_id(id);
    Ok(())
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
        setup_button(
            &mut self.before,
            ctx,
            &theme,
            "before",
            "Before",
            (28., 12.),
        )?;
        let state = CheckableState::default();
        self.group.configure(
            ctx,
            &theme,
            &FieldContext::default(),
            FieldLabelProps {
                placement: LabelPlacement::WrappedField,
                has_custom_content: true,
                checked: Some(&state.checked),
                ..Default::default()
            },
        )?;
        at(self.group.as_mut(), (28., 53.));
        self.group
            .width(px(246.))
            .height(px(58.))
            .automation_id("group");
        let body_theme = theme.clone();
        self.group
            .content
            .handle()
            .push_with::<Body, _>(move |body, ctx| {
                body.root.configure(
                    &body_theme,
                    &FieldState::default(),
                    FieldProps {
                        inside_label: true,
                        ..Default::default()
                    },
                );
                body.root.width(pct(100.)).height(pct(100.));
                setup_button(
                    &mut body.peer,
                    ctx,
                    &body_theme,
                    "peer",
                    "Details",
                    (16., 13.),
                )?;
                body.peer.width(px(68.));
                setup_switch(
                    &mut body.wrapped,
                    ctx,
                    &body_theme,
                    &state,
                    "wrapped",
                    SwitchProps {
                        accessible_name: "Wrapped",
                        size: SwitchSize::Default,
                    },
                    (104., 18.),
                )?;
                let invalid = CheckableState::default();
                invalid.invalid.set(true);
                setup_switch(
                    &mut body.invalid,
                    ctx,
                    &body_theme,
                    &invalid,
                    "invalid",
                    SwitchProps {
                        accessible_name: "Invalid",
                        size: SwitchSize::Default,
                    },
                    (173., 18.),
                )?;
                // The adjacent button intentionally has no LabelLink association.
                body.root.automation_id("body");
                Ok(())
            })?;
        self.bare.configure(
            ctx,
            &theme,
            &FieldContext::default(),
            FieldLabelProps {
                placement: LabelPlacement::Content,
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        at(self.bare.as_mut(), (28., 133.));
        self.bare
            .width(px(68.))
            .height(px(30.))
            .automation_id("bare");
        let bare_theme = theme.clone();
        self.bare
            .content
            .handle()
            .push_with::<Switch, _>(move |switch, ctx| {
                setup_switch(
                    switch,
                    ctx,
                    &bare_theme,
                    &CheckableState::default(),
                    "bare-switch",
                    SwitchProps {
                        accessible_name: "Bare label",
                        size: SwitchSize::Sm,
                    },
                    (16., 6.),
                )?;
                Ok(())
            })?;
        let invalid = CheckableState::default();
        invalid.invalid.set(true);
        setup_switch(
            &mut self.outside,
            ctx,
            &theme,
            &invalid,
            "outside",
            SwitchProps {
                accessible_name: "Outside",
                size: SwitchSize::Default,
            },
            (180., 139.),
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let directory = std::env::var_os("SHADCN_SWITCH_FIELD_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/switch-field-label".into());
    std::fs::create_dir_all(&directory)?;
    ui.wait_for_id("wrapped").visible().await?;
    let mut states = Vec::new();
    for phase in [
        "initial", "peer", "wrapped", "checked", "invalid", "bare", "outside", "pointer",
    ] {
        match phase {
            "peer" => {
                ui.find_by_id("before").await?.click().await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
            }
            "wrapped" | "invalid" | "bare" | "outside" => {
                ui.press_key(Key::Named(NamedKey::Tab)).await?
            }
            "checked" => ui.press_key(Key::Named(NamedKey::Space)).await?,
            "pointer" => ui.click((144., 81.), MouseButton::Left).await?,
            _ => {}
        }
        ui.move_mouse((308., 180.)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let focus = snapshot
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|n| n.automation_id.as_deref());
        let mut paint = BTreeMap::new();
        for id in ["group", "wrapped", "invalid", "bare-switch", "outside"] {
            let node = snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("missing {id} at {phase}"))?;
            let b = node.bounds;
            paint.insert(
                id,
                json!({
                    "bounds": [b.x, b.y, b.width, b.height],
                    "checked": node.checked.unwrap_or(false),
                }),
            );
        }
        states.push(json!({"phase":phase, "focus":focus, "paint":paint}));
        ui.screenshot_logical((0, 0, 320, 190))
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
        title: "Switch in FieldLabel".into(),
        width: 320,
        height: 190,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("switch-field-label").step("field focus paint", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
