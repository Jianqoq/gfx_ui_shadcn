//! Native control-state matrix and pointer/keyboard acceptance, independent of browser rendering.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::StateCell,
    },
    progress::{Progress, ProgressLabel, ProgressProps, ProgressValue, ProgressValueProps},
    switch::{Switch, SwitchProps, SwitchSize},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};

#[component(hierarchy:root {checkbox label})]
struct CheckboxExample {
    #[child]
    root: Rect,
    #[child]
    checkbox: Checkbox,
    #[child]
    label: Text,
}
impl CheckboxExample {
    fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
        name: &str,
        state: &CheckableState,
        mixed: bool,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .height(px(36.0))
            .gap(px(12.0));
        self.checkbox.configure(
            ctx,
            theme,
            state,
            CheckboxProps {
                accessible_name: name,
                indeterminate: Some(&StateCell::new(mixed)),
                field_label_focus: None,
            },
            CheckableEvents::default(),
        )?;
        self.checkbox
            .automation_id(format!("{prefix}-checkbox-{name}"));
        self.label
            .text(name.to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        Ok(())
    }
}
#[component(hierarchy:root {switch label})]
struct SwitchExample {
    #[child]
    root: Rect,
    #[child]
    switch: Switch,
    #[child]
    label: Text,
}
impl SwitchExample {
    fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
        name: &str,
        state: &CheckableState,
        size: SwitchSize,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_row())
            .align_items(align_center())
            .height(px(36.0))
            .gap(px(12.0));
        self.switch.configure(
            ctx,
            theme,
            state,
            SwitchProps {
                accessible_name: name,
                size,
            },
            CheckableEvents::default(),
        )?;
        self.switch.automation_id(format!("{prefix}-switch-{name}"));
        self.label
            .text(name.to_owned())
            .font_size(14.0)
            .line_height(20.0)
            .family(FONT_FAMILY)
            .color(theme.tokens.get_val().foreground);
        Ok(())
    }
}
#[component(hierarchy:root {heading checks switch_heading switches progress {progress_label {progress_text} progress_value} advance disabled_button})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    checks: DynChildren,
    #[child]
    switch_heading: Text,
    #[child]
    switches: DynChildren,
    #[child]
    progress: Progress,
    #[child]
    progress_label: ProgressLabel,
    #[child]
    progress_text: Text,
    #[child]
    progress_value: ProgressValue,
    #[child]
    advance: Button,
    #[child]
    disabled_button: Button,
    #[default(StateCell::new(Some(42.0)))]
    value: StateCell<Option<f64>>,
}
impl Panel {
    fn configure(
        self: &mut Box<Self>,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        self.root
            .flex_direction(flex_column())
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        for (heading, text) in [
            (&mut self.heading, "Checkbox"),
            (&mut self.switch_heading, "Switch"),
        ] {
            heading
                .text(text.to_owned())
                .font_size(16.0)
                .line_height(24.0)
                .weight(TextWeight::MEDIUM)
                .family(FONT_FAMILY)
                .color(theme.tokens.get_val().foreground);
        }
        self.checks.flex_direction(flex_column());
        for (name, checked, mixed, disabled, read_only, invalid) in [
            ("Unchecked", false, false, false, false, false),
            ("Checked", true, false, false, false, false),
            ("Mixed", false, true, false, false, false),
            ("Read only", false, false, false, true, false),
            ("Disabled", true, false, true, false, false),
            ("Invalid", false, false, false, false, true),
            ("Disabled invalid", false, false, true, false, true),
        ] {
            let state = CheckableState::new(checked);
            state.disabled.set(disabled);
            state.read_only.set(read_only);
            state.invalid.set(invalid);
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.checks
                .handle()
                .push_with::<CheckboxExample, _>(move |row, ctx| {
                    row.configure(ctx, &theme, &prefix, name, &state, mixed)
                })?;
        }
        self.switches.flex_direction(flex_column());
        for (name, checked, size, disabled, invalid) in [
            ("Notifications", false, SwitchSize::Default, false, false),
            ("Enabled", true, SwitchSize::Default, false, false),
            ("Small", true, SwitchSize::Sm, false, false),
            ("Disabled", true, SwitchSize::Default, true, false),
            ("Invalid", false, SwitchSize::Default, false, true),
        ] {
            let state = CheckableState::new(checked);
            state.disabled.set(disabled);
            state.invalid.set(invalid);
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.switches
                .handle()
                .push_with::<SwitchExample, _>(move |row, ctx| {
                    row.configure(ctx, &theme, &prefix, name, &state, size)
                })?;
        }
        theme.provide_text_style(ctx, self.id())?;
        self.progress
            .configure(ctx, &theme, &self.value, ProgressProps::default())?;
        self.progress_label.configure(ctx, &theme)?;
        self.progress_text.text("Uploading".to_owned());
        self.progress_value
            .configure(ctx, &theme, ProgressValueProps::default())?;
        self.progress.automation_id(format!("{prefix}-progress"));
        let value = self.value.clone();
        self.advance.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Complete upload",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                value.set(Some(100.0));
                Ok(())
            }),
        )?;
        self.advance.automation_id(format!("{prefix}-complete"));
        self.disabled_button.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Disabled button",
                disabled: Some(&StateCell::new(true)),
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.disabled_button
            .automation_id(format!("{prefix}-disabled-button"));
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Controls {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Controls {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct ControlsApp {
    window: Window<Controls>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native control states".into(),
        width: 920,
        height: 750,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-controls").step(
                "Pointer and keyboard state transactions",
                |ui| async move {
                    ui.wait_for_id("light-checkbox-Unchecked").visible().await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-controls.png")?;
                    // Root-cause regression: Rect opacity alone does not composite a component's subtree.
                    for id in [
                        "light-checkbox-Disabled",
                        "light-switch-Disabled",
                        "light-disabled-button",
                    ] {
                        let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
                        let capture = ui
                            .screenshot_logical((
                                b.x as u32,
                                b.y as u32,
                                b.width.ceil() as u32,
                                b.height.ceil() as u32,
                            ))
                            .await?;
                        let darkest = capture
                            .rgba8()
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .map(|p| p[0])
                            .min()
                            .unwrap();
                        anyhow::ensure!(
                            darkest > 90,
                            "{id} lost group opacity: darkest red channel {darkest}"
                        );
                    }

                    let b = ui
                        .find_by_id("light-checkbox-Disabled invalid")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    let capture = ui
                        .screenshot_logical((
                            (b.x - 3.0) as u32,
                            (b.y - 3.0) as u32,
                            (b.width + 6.0).ceil() as u32,
                            (b.height + 6.0).ceil() as u32,
                        ))
                        .await?;
                    let left_mid = ((capture.height() / 2 * capture.width() + 1) * 4) as usize;
                    anyhow::ensure!(
                        capture.rgba8()[left_mid + 1] < 250,
                        "disabled opacity clipped the outer validation ring"
                    );
                    ui.find_by_id("light-checkbox-Unchecked")
                        .await?
                        .click()
                        .await?;
                    ui.wait_for_id("light-checkbox-Unchecked")
                        .checked(true)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-checkbox-Checked")
                        .focused(true)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-checkbox-Checked")
                        .checked(false)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-checkbox-Mixed").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    anyhow::ensure!(
                        ui.find_by_id("light-checkbox-Mixed")
                            .await?
                            .snapshot()
                            .await?
                            .checked
                            == Some(false),
                        "Checkbox Enter must not toggle selection"
                    );
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-checkbox-Mixed").checked(true).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    anyhow::ensure!(
                        snapshot
                            .unique_node_by_automation_id("light-checkbox-Mixed")
                            .unwrap()
                            .indeterminate
                            == Some(true)
                    );
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-checkbox-Read only")
                        .focused(true)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-checkbox-Read only")
                        .checked(false)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-checkbox-Invalid")
                        .focused(true)
                        .await?;
                    ui.find_by_id("light-switch-Notifications")
                        .await?
                        .click()
                        .await?;
                    ui.wait_for_id("light-switch-Notifications")
                        .checked(true)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-switch-Notifications")
                        .checked(false)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Enter)).await?;
                    ui.wait_for_id("light-switch-Notifications")
                        .checked(true)
                        .await?;
                    ui.find_by_id("light-complete").await?.click().await?;
                    ui.wait_for_id("light-progress").value(100.0).await?;
                    ui.wait_for_id("dark-progress").value(42.0).await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-controls-interaction.png")?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(ControlsApp { window }).run(())
}
