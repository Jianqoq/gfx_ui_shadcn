//! Permanent native/browser ButtonGroup visual and interaction acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonSize, ButtonVariant},
    button_group::{
        ButtonGroup, ButtonGroupHandle, ButtonGroupProps, ButtonGroupSeparator, ButtonGroupState,
        ButtonGroupText, ButtonGroupTextProps, Orientation,
    },
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, ModifiersState, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps, InputState},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::{cell::Cell, rc::Rc, time::Duration};
const PLUS: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg>"#;
fn add_button(
    group: &ButtonGroupHandle,
    theme: &Theme,
    id: String,
    label: &'static str,
    variant: ButtonVariant,
    size: ButtonSize,
    events: ButtonEvents,
) -> anyhow::Result<gfx_ui::elements::DynChildId> {
    let theme = theme.clone();
    Ok(group
        .push_with::<Button, _>(move |b, ctx| {
            b.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    variant,
                    size,
                    leading_icon: label.is_empty().then_some(PLUS),
                    accessible_name: label.is_empty().then_some("More"),
                    ..Default::default()
                },
                events,
            )?;
            b.automation_id(id);
            Ok(())
        })?
        .0)
}
#[component(hierarchy:root {heading horizontal solo vertical split explicit url nested plain dynamic})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    horizontal: ButtonGroup,
    #[child]
    solo: ButtonGroup,
    #[child]
    vertical: ButtonGroup,
    #[child]
    split: ButtonGroup,
    #[child]
    explicit: ButtonGroup,
    #[child]
    url: ButtonGroup,
    #[child]
    nested: ButtonGroup,
    #[child]
    plain: ButtonGroup,
    #[child]
    dynamic: ButtonGroup,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .align_items(align_flex_start())
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Button groups".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(theme.tokens.get_val().foreground);
        for (name, group) in [
            ("horizontal", &mut self.horizontal),
            ("solo", &mut self.solo),
            ("vertical", &mut self.vertical),
            ("split", &mut self.split),
            ("explicit", &mut self.explicit),
            ("url", &mut self.url),
            ("nested", &mut self.nested),
            ("plain", &mut self.plain),
            ("dynamic", &mut self.dynamic),
        ] {
            group.configure(
                theme,
                &ButtonGroupState::default(),
                ButtonGroupProps::default(),
            );
            group.automation_id(format!("{prefix}-{name}"));
        }
        let horizontal = self.horizontal.handle();
        let mut keys = Vec::new();
        for name in ["Previous", "Current", "Next"] {
            keys.push(add_button(
                &horizontal,
                theme,
                format!("{prefix}-{name}"),
                name,
                ButtonVariant::Outline,
                ButtonSize::Default,
                ButtonEvents::default(),
            )?);
        }
        add_button(
            &self.solo.handle(),
            theme,
            format!("{prefix}-solo-button"),
            "Single",
            ButtonVariant::Outline,
            ButtonSize::Xs,
            ButtonEvents::default(),
        )?;
        let vertical = ButtonGroupState::default();
        vertical.orientation.set(Orientation::Vertical);
        self.vertical
            .configure(theme, &vertical, ButtonGroupProps::default());
        self.vertical.width(px(180.0));
        for name in ["First", "Middle", "Last"] {
            add_button(
                &self.vertical.handle(),
                theme,
                format!("{prefix}-{name}"),
                name,
                ButtonVariant::Outline,
                ButtonSize::Default,
                ButtonEvents::default(),
            )?;
        }
        for (group, explicit) in [(&mut self.split, false), (&mut self.explicit, true)] {
            let handle = group.handle();
            let tag = if explicit { "explicit" } else { "split" };
            add_button(
                &handle,
                theme,
                format!("{prefix}-{tag}-save"),
                "Save",
                ButtonVariant::Default,
                ButtonSize::Default,
                ButtonEvents::default(),
            )?;
            let t = theme.clone();
            let id = format!("{prefix}-{tag}-separator");
            handle.push_with::<ButtonGroupSeparator, _>(move |s, _| {
                s.configure(&t, Default::default());
                s.automation_id(id);
                if explicit {
                    s.width(px(1.0));
                }
                Ok(())
            })?;
            add_button(
                &handle,
                theme,
                format!("{prefix}-{tag}-more"),
                "",
                ButtonVariant::Default,
                ButtonSize::Icon,
                ButtonEvents::default(),
            )?;
        }
        self.url.width(px(400.0));
        let handle = self.url.handle();
        let t = theme.clone();
        let id = format!("{prefix}-prefix");
        handle.push_with::<ButtonGroupText, _>(move |v, _| {
            v.configure(
                &t,
                ButtonGroupTextProps {
                    text: "https://",
                    ..Default::default()
                },
            )?;
            v.automation_id(id);
            Ok(())
        })?;
        let state = InputState::new("example.com");
        state.read_only.set(true);
        let t = theme.clone();
        let id = format!("{prefix}-input");
        handle.push_with::<Input, _>(move |v, c| {
            v.configure(
                c,
                &t,
                &state,
                InputProps {
                    accessible_name: "URL",
                    ..Default::default()
                },
                InputEvents::default(),
            )?;
            v.automation_id(id);
            Ok(())
        })?;
        add_button(
            &handle,
            theme,
            format!("{prefix}-go"),
            "Go",
            ButtonVariant::Outline,
            ButtonSize::Default,
            ButtonEvents::default(),
        )?;
        for (suffix, names) in [("numbers", ["1", "2"]), ("letters", ["A", "B"])] {
            let t = theme.clone();
            let id = format!("{prefix}-nested-{suffix}");
            self.nested
                .handle()
                .push_with::<ButtonGroup, _>(move |nested, _| {
                    nested.configure(
                        &t,
                        &ButtonGroupState::default(),
                        ButtonGroupProps::default(),
                    );
                    nested.automation_id(id.clone());
                    for name in names {
                        add_button(
                            &nested.handle(),
                            &t,
                            format!("{id}-{name}"),
                            name,
                            ButtonVariant::Outline,
                            ButtonSize::Default,
                            ButtonEvents::default(),
                        )
                        .map_err(gfx_ui::errors::AppError::from)?;
                    }
                    Ok(())
                })?;
        }
        let color = theme.tokens.get_val().foreground;
        self.plain
            .handle()
            .push_plain_with::<Text, _>(move |text, _| {
                text.text("Page".to_owned())
                    .family(FONT_FAMILY)
                    .font_size(14.0)
                    .line_height(20.0)
                    .color(color)
                    .align_self(Some(gfx_ui::lib::taffy::AlignSelf::CENTER))
                    .pad_right(px(8.0));
                Ok(())
            })?;
        for name in ["1", "2"] {
            add_button(
                &self.plain.handle(),
                theme,
                format!("{prefix}-plain-{name}"),
                name,
                ButtonVariant::Outline,
                ButtonSize::Default,
                ButtonEvents::default(),
            )?;
        }
        let dynamic = ButtonGroupState::default();
        self.dynamic
            .configure(theme, &dynamic, ButtonGroupProps::default());
        let state = dynamic.clone();
        add_button(
            &self.dynamic.handle(),
            theme,
            format!("{prefix}-orientation"),
            "Orientation",
            ButtonVariant::Outline,
            ButtonSize::Default,
            ButtonEvents::new(move |_| {
                state
                    .orientation
                    .set(if state.orientation.get_val() == Orientation::Horizontal {
                        Orientation::Vertical
                    } else {
                        Orientation::Horizontal
                    });
                Ok(())
            }),
        )?;
        let t = theme.clone();
        let id = format!("{prefix}-disabled");
        self.dynamic.handle().push_with::<Button, _>(move |b, c| {
            b.configure(
                c,
                &t,
                ButtonProps {
                    label: "Disabled",
                    variant: ButtonVariant::Outline,
                    disabled: Some(&StateCell::new(true)),
                    ..Default::default()
                },
                ButtonEvents::default(),
            )?;
            b.automation_id(id);
            Ok(())
        })?;
        add_button(
            &self.dynamic.handle(),
            theme,
            format!("{prefix}-end"),
            "End",
            ButtonVariant::Outline,
            ButtonSize::Default,
            ButtonEvents::default(),
        )?;
        let count = Rc::new(Cell::new(0));
        for key in &keys {
            let output = count.clone();
            let watch = horizontal
                .item(*key)
                .unwrap()
                .watch_geometry(move |_| output.set(output.get() + 1));
            ctx.on_unmount(self.id(), move |_| {
                drop(watch);
                Ok(())
            })?;
        }
        let value = count.clone();
        self.root.register_command(
            ctx,
            &gfx_ui::Command::new(
                format!("{prefix}.reset_geometry_count"),
                "Reset geometry counter",
                move |_| {
                    value.set(0);
                    Ok(())
                },
            ),
        )?;
        self.root.register_command(
            ctx,
            &gfx_ui::Command::new(
                format!("{prefix}.verify_paint_only"),
                "Verify focus changes only presentation",
                move |_| {
                    anyhow::ensure!(
                        count.get() == 0,
                        "focus recomputed group membership geometry"
                    );
                    Ok(())
                },
            ),
        )?;
        let handle = horizontal.clone();
        let last = keys[2];
        self.root.register_command(
            ctx,
            &gfx_ui::Command::new(
                format!("{prefix}.reorder"),
                "Reorder without remounting",
                move |_| {
                    handle.move_child(last, 0)?;
                    Ok(())
                },
            ),
        )?;
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Groups {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Groups {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        let light = Theme::default();
        let dark = Theme::default();
        dark.set_mode(Mode::Dark);
        light
            .motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        dark.motion
            .set(gfx_ui::animation::VisualTransition::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            light.style.set(Style::Vega);
            dark.style.set(Style::Vega);
        }
        self.light.configure(ctx, &light, "light")?;
        self.dark.configure(ctx, &dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct GroupsApp {
    window: Window<Groups>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native ButtonGroup".into(),
        width: 1040,
        height: 720,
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
            gfx_ui::automation::AutomationScenario::new("native-button-groups").step(
                "Connected parts, focus, ordinary Tab and retained orientation",
                |ui| async move {
                    let timeout = Duration::from_secs(2);
                    ui.wait_for_id("light-Previous").visible().await?;
                    ui.wait_until_idle(timeout).await?;
                    let vega = std::env::var_os("SHADCN_VEGA").is_some();
                    let baseline = ui.screenshot_full().await?;
                    baseline.save(if vega {
                        "artifacts/native-groups-vega.png"
                    } else {
                        "artifacts/native-groups.png"
                    })?;
                    let current = ui.find_by_id("light-Current").await?;
                    let next = ui.find_by_id("light-Next").await?;
                    let old = current.snapshot().await?;
                    ui.find_by_id("light-Previous").await?.focus().await?;
                    ui.invoke_command("light.reset_geometry_count").await?;
                    current.focus().await?;
                    ui.wait_until_idle(timeout).await?;
                    let focused = ui.screenshot_full().await?;
                    if !vega {
                        focused.save("artifacts/native-groups-focus.png")?;
                    }
                    let point = next.snapshot().await?.bounds;
                    let scale = focused.width() as f32 / 1040.0;
                    let x = ((point.x + 1.0) * scale).round() as usize;
                    let y = ((point.y + point.height * 0.5) * scale).round() as usize;
                    let pixel = ((y * focused.width() as usize) + x) * 4;
                    assert!(
                        baseline.rgba8()[pixel..pixel + 3]
                            .iter()
                            .zip(&focused.rgba8()[pixel..pixel + 3])
                            .map(|(a, b)| a.abs_diff(*b) as u32)
                            .sum::<u32>()
                            > 30,
                        "focused ring was painted behind its sibling"
                    );
                    assert_eq!(current.snapshot().await?.id, old.id);
                    assert_eq!(current.snapshot().await?.bounds, old.bounds);
                    ui.invoke_command("light.verify_paint_only").await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.wait_for_id("light-Current").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-Next").focused(true).await?;
                    ui.set_modifiers(ModifiersState::SHIFT).await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.set_modifiers(ModifiersState::empty()).await?;
                    ui.wait_for_id("light-Current").focused(true).await?;
                    ui.invoke_command("light.verify_paint_only").await?;
                    ui.find_by_id("light-orientation").await?.click().await?;
                    ui.wait_until_idle(timeout).await?;
                    let group = ui.find_by_id("light-dynamic").await?.snapshot().await?;
                    assert_eq!(group.bounds.height, if vega { 108.0 } else { 96.0 });
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-end").focused(true).await?;
                    ui.find_by_id("light-Current").await?.focus().await?;
                    ui.invoke_command("light.reorder").await?;
                    ui.wait_until_idle(timeout).await?;
                    assert_eq!(current.snapshot().await?.id, old.id);
                    assert!(next.snapshot().await?.bounds.x < current.snapshot().await?.bounds.x);
                    if !vega {
                        ui.screenshot_full()
                            .await?
                            .save("artifacts/native-groups-reordered.png")?;
                    }
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(GroupsApp { window }).run(())
}
