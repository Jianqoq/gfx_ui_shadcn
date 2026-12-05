use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildren, Rect},
        ids::ElementId,
        input::{Key, KeyInput, ModifiersState, NamedKey},
        interaction::component_event::ActivationSource,
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::StateCell,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{Toggle, ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState},
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn repeat_key_phases(key: NamedKey) -> [(&'static str, KeyInput); 3] {
    let press = KeyInput::pressed(Key::Named(key));
    [
        ("down", press.clone()),
        ("repeat", press.clone().repeat(true)),
        ("up", press.released_version()),
    ]
}

fn profile() -> (&'static str, &'static str, String) {
    (
        if std::env::var_os("SHADCN_VEGA").is_some() {
            "vega"
        } else {
            "nova"
        },
        if std::env::var_os("SHADCN_DARK").is_some() {
            "dark"
        } else {
            "light"
        },
        std::env::var("SHADCN_TOGGLE_MOTION_VARIANT").unwrap_or_else(|_| "outline".into()),
    )
}

#[component(hierarchy:root {before content after},prepare:prepare)]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    before: Button,
    #[child]
    content: DynChildren,
    #[child]
    after: Button,
    #[default(Rc::default())]
    subject: Rc<Cell<Option<ElementId>>>,
    #[default(Rc::default())]
    sample_quarter: Rc<Cell<bool>>,
}

impl Scene {
    fn prepare(&mut self, ctx: &mut BuildContext) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
        if self.sample_quarter.replace(false) {
            let owner = self.subject.get().expect("Toggle is committed");
            for id in ctx.motion_manager.get_component_animations(&owner) {
                let duration = ctx.motion_manager.get(id).unwrap().duration;
                if duration.is_zero() {
                    continue;
                }
                // Freeze the actual native driver at the same time as the Chromium fixture.
                ctx.motion_manager.pause_animation(id);
                ctx.motion_manager
                    .get_mut(id)
                    .unwrap()
                    .seek(Duration::from_micros(37_500));
            }
            ctx.motion_manager.update_animations()?;
        }
        Ok(())
    }
}

fn configure_toggle(
    toggle: &mut Box<Toggle>,
    ctx: &mut BuildContext,
    theme: &Theme,
    state: &ToggleState,
    id: &str,
    label: &str,
    variant: ToggleVariant,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    toggle.configure(
        ctx,
        theme,
        state,
        ToggleProps {
            label,
            variant,
            ..Default::default()
        },
        ToggleEvents::new(|_, event| {
            assert_eq!(event.event.source, ActivationSource::Keyboard);
            Ok(gfx_ui_shadcn::checkable::ChangeDecision::Accept)
        }),
    )?;
    toggle.automation_id(id);
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, variant) = profile();
        let theme = Theme::default();
        theme.set_mode(if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        });
        if style == "vega" {
            theme.style.set(Style::Vega);
        }
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_row())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.content
            .width(gfx_ui_shadcn::gfx_ui::lib::taffy::Dimension::fit_content())
            .flex_direction(flex_row())
            .align_items(align_start());
        for (button, name, label) in [
            (&mut self.before, "before", "Before"),
            (&mut self.after, "after", "After"),
        ] {
            let count = StateCell::new(0_u32);
            let activations = count.clone();
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    variant: ButtonVariant::Outline,
                    ..Default::default()
                },
                ButtonEvents::new(move |event| {
                    assert_eq!(event.event.source, ActivationSource::Keyboard);
                    activations.set(activations.get_val() + 1);
                    Ok(())
                }),
            )?;
            button.automation_id(name);
            button.root.semantic_value(&count);
        }
        let owner = self.subject.clone();
        let subject_state = ToggleState::default();
        let mounted_state = subject_state.clone();
        let children = self.content.handle();
        if variant == "joined" {
            children.push_with::<ToggleGroup, _>(move |group, _| {
                group.configure(
                    &theme,
                    &ToggleGroupState::default(),
                    ToggleGroupProps {
                        spacing: 0.0,
                        variant: Some(ToggleVariant::Outline),
                        ..Default::default()
                    },
                    ToggleGroupEvents::default(),
                )?;
                let first_theme = theme.clone();
                group
                    .handle()
                    .push_with("first", move |toggle, ctx| {
                        configure_toggle(
                            toggle,
                            ctx,
                            &first_theme,
                            &mounted_state,
                            "subject",
                            "Toggle",
                            ToggleVariant::Outline,
                        )?;
                        owner.set(Some(toggle.id()));
                        Ok(())
                    })
                    .map_err(anyhow::Error::new)?;
                group
                    .handle()
                    .push_with("second", move |toggle, ctx| {
                        configure_toggle(
                            toggle,
                            ctx,
                            &theme,
                            &ToggleState::default(),
                            "next",
                            "Next",
                            ToggleVariant::Outline,
                        )
                    })
                    .map_err(anyhow::Error::new)?;
                Ok(())
            })?;
        } else {
            let variant = if variant == "default" {
                ToggleVariant::Default
            } else {
                ToggleVariant::Outline
            };
            children.push_with::<Toggle, _>(move |toggle, ctx| {
                configure_toggle(
                    toggle,
                    ctx,
                    &theme,
                    &mounted_state,
                    "subject",
                    "Toggle",
                    variant,
                )?;
                owner.set(Some(toggle.id()));
                Ok(())
            })?;
        }
        ctx.register_command(
            self.id(),
            &Command::new(
                "pulse-availability",
                "Change the subject's availability twice in one update",
                move |_| {
                    subject_state.disabled.set(true);
                    subject_state.disabled.set(false);
                    Ok(())
                },
            ),
        )?;
        let request = self.sample_quarter.clone();
        let redraw = self.root.get_base().get_redraw_signal();
        ctx.register_command(
            self.id(),
            &Command::new(
                "seek-quarter",
                "Capture the native Motion playhead",
                move |_| {
                    request.set(true);
                    redraw.set(true);
                    Ok(())
                },
            ),
        )?;
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct SampleApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Toggle focus shadow".into(),
        width: 460,
        height: 130,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-focus-shadow").step(
            "Retained focus shadow during activation",
            |ui| async move {
                let (style, mode, variant) = profile();
                let oracle: serde_json::Value = serde_json::from_str(include_str!(
                    "../tests/fixtures/toggle-motion-browser.json"
                ))?;
                let frame = oracle["cases"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| {
                        row["style"] == style && row["mode"] == mode && row["variant"] == variant
                    })
                    .unwrap();
                ui.wait_for_id("subject").visible().await?;
                let snapshot = ui.semantics_snapshot().await?;
                let node = snapshot.unique_node_by_automation_id("subject").unwrap();
                let before = node.id;
                let bounds = node.bounds;
                for (actual, expected) in [bounds.x, bounds.y, bounds.width, bounds.height]
                    .into_iter()
                    .zip(frame["bounds"].as_array().unwrap())
                {
                    let expected = expected.as_f64().unwrap();
                    assert!(
                        (f64::from(actual) - expected).abs() <= 1.0,
                        "native {actual}, Chromium {expected}"
                    );
                }
                let strip = (
                    (bounds.x + bounds.width / 2.0).round() as u32 - 2,
                    bounds.y.round() as u32 - 4,
                    4,
                    4,
                );
                ui.move_mouse((432.0, 110.0)).await?;
                ui.find_by_id("before").await?.focus().await?;
                let phases = repeat_key_phases(NamedKey::Enter)
                    .into_iter()
                    .chain(repeat_key_phases(NamedKey::Space));
                let expected = frame["buttonKeyboard"].as_array().unwrap();
                assert_eq!(expected.len(), 6);
                for ((phase, input), count) in phases.zip(expected) {
                    let key = input.logical_key.clone();
                    ui.key(input).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let button = snapshot.unique_node_by_automation_id("before").unwrap();
                    assert_eq!(
                        button.value,
                        count.as_f64().map(AutomationValue::Number),
                        "Button {key:?} {phase}"
                    );
                }
                let resting = ui.screenshot_logical(strip).await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.invoke_command("seek-quarter").await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let quarter = ui.screenshot_logical(strip).await?;
                assert_ne!(
                    resting.rgba8(),
                    quarter.rgba8(),
                    "quarter frame must paint outside the button"
                );
                // A width below one logical pixel must not already paint more than two rows.
                let row_bytes = quarter.width() as usize * 4;
                let top = 2 * row_bytes;
                assert_eq!(
                    &resting.rgba8()[..top],
                    &quarter.rgba8()[..top],
                    "the early shadow still painted its final three-pixel spread",
                );
                if (style == "nova" && mode == "light" && variant == "outline")
                    || (style == "vega" && mode == "dark" && variant == "joined")
                {
                    ui.screenshot_full().await?.save(format!(
                        "artifacts/native-toggle-motion-{style}-{mode}-{variant}-quarter.png"
                    ))?;
                }

                ui.invoke_command("pulse-availability").await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                assert!(
                    ui.semantics_snapshot()
                        .await?
                        .unique_node_by_automation_id("subject")
                        .unwrap()
                        .focused,
                    "coalesced availability writes changed committed focus",
                );
                assert_eq!(
                    ui.screenshot_logical(strip).await?.rgba8(),
                    quarter.rgba8(),
                    "coalesced availability writes restarted the focus shadow",
                );

                let space = KeyInput::pressed(Key::Named(NamedKey::Space));
                let phases = [
                    ("down", space.clone()),
                    ("up", space.released_version()),
                    ("held", space.clone()),
                    ("repeat", space.clone().repeat(true)),
                    ("release after repeat", space.released_version()),
                ];
                let reference = frame["space"].as_array().unwrap();
                assert_eq!(reference.len(), phases.len());
                for ((phase, input), reference) in phases.into_iter().zip(reference) {
                    ui.key(input).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let node = snapshot.unique_node_by_automation_id("subject").unwrap();
                    assert_eq!(node.pressed, reference.as_bool(), "{variant} Space {phase}");
                }
                if reference.last().unwrap().as_bool() == Some(false) {
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                }
                let expected = frame["enter"].as_array().unwrap();
                let phases = repeat_key_phases(NamedKey::Enter);
                assert_eq!(expected.len(), phases.len());
                for ((phase, input), pressed) in phases.into_iter().zip(expected) {
                    ui.key(input).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let toggle = snapshot.unique_node_by_automation_id("subject").unwrap();
                    assert_eq!(toggle.pressed, pressed.as_bool(), "{variant} Enter {phase}");
                }
                assert_eq!(
                    ui.screenshot_logical(strip).await?.rgba8(),
                    quarter.rgba8(),
                    "Keyboard activation restarted the focus shadow"
                );
                let snapshot = ui.semantics_snapshot().await?;
                let node = snapshot.unique_node_by_automation_id("subject").unwrap();
                assert_eq!(node.pressed, Some(true));
                assert_eq!(node.id, before);
                assert_eq!(node.bounds, bounds);
                assert!(node.focused);

                ui.set_modifiers(ModifiersState::SHIFT).await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;
                ui.set_modifiers(ModifiersState::empty()).await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                let released = ui.screenshot_logical(strip).await?;
                let outside = (released.height() as usize - 1) * row_bytes;
                assert_eq!(
                    &released.rgba8()[..outside],
                    &resting.rgba8()[..outside],
                    "blur left a focus halo outside the button"
                );
                // The pressed fill can change coverage at the antialiased border edge.
                assert!(
                    released.rgba8()[outside..]
                        .iter()
                        .zip(&resting.rgba8()[outside..])
                        .all(|(after, before)| after.abs_diff(*before) <= 1),
                    "blur left a focus ring at the border edge",
                );
                assert!(
                    ui.semantics_snapshot()
                        .await?
                        .unique_node_by_automation_id("before")
                        .unwrap()
                        .focused
                );
                Ok(())
            },
        ),
    );
    AppRunner::new(SampleApp { window }).run(())
}
