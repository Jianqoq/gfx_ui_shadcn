//! Official ToggleGroup visual, keyboard, transaction and retained-order acceptance.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::ChangeDecision,
    gfx_ui::{
        self,
        animation::VisualTransition,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        text::TextWeight,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
    toggle::{ToggleEvents, ToggleProps, ToggleSize, ToggleState, ToggleVariant},
    toggle_group::{
        Orientation, ToggleGroup, ToggleGroupEvents, ToggleGroupProps, ToggleGroupState,
    },
};
use std::time::Duration;
#[component(hierarchy:root {label group})]
struct Section {
    #[child]
    root: Rect,
    #[child]
    label: Text,
    #[child]
    group: ToggleGroup,
}
impl Section {
    fn configure(
        &mut self,
        theme: &Theme,
        state: &ToggleGroupState,
        label: &str,
        name: &str,
        props: ToggleGroupProps<'_>,
        events: ToggleGroupEvents,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(6.0));
        self.label
            .text(label.to_owned())
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(theme.tokens.get_val().foreground);
        self.group.configure(
            theme,
            state,
            ToggleGroupProps {
                accessible_name: Some(name),
                ..props
            },
            events,
        )
    }
}
#[component(hierarchy:root {heading before single multiple vertical rtl cancel controlled controls {disable hide reorder reset} status})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    before: Button,
    #[child]
    single: Section,
    #[child]
    multiple: Section,
    #[child]
    vertical: Section,
    #[child]
    rtl: Section,
    #[child]
    cancel: Section,
    #[child]
    controlled: Section,
    #[child]
    controls: Rect,
    #[child]
    disable: Button,
    #[child]
    hide: Button,
    #[child]
    reorder: Button,
    #[child]
    reset: Button,
    #[child]
    status: Text,
    #[default(Theme::default())]
    theme: Theme,
    #[default(State::new("Ready".to_owned()))]
    message: State<String>,
}
fn add(
    group: &ToggleGroup,
    theme: &Theme,
    prefix: &str,
    (value, label): (&'static str, &'static str),
    state: &ToggleState,
    visible: StateCell<bool>,
    events: ToggleEvents,
) -> gfx_ui::elements::DynChildId {
    let t = theme.clone();
    let state = state.clone();
    let id = format!("{prefix}-{value}");
    group
        .handle()
        .push_with(value, move |item, ctx| {
            item.configure(
                ctx,
                &t,
                &state,
                ToggleProps {
                    label,
                    ..Default::default()
                },
                events,
            )?;
            item.root.automation_id(&id).visible(&visible);
            Ok(())
        })
        .unwrap()
        .0
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.theme.tokens.set(Tokens::neutral(mode));
        self.theme.motion.set(VisualTransition::Instant);
        if std::env::var_os("SHADCN_VEGA").is_some() {
            self.theme.style.set(Style::Vega)
        }
        let theme = &self.theme;
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(12.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.heading
            .text("ToggleGroup".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(theme.tokens.get_val().foreground);
        self.before.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Before group",
                ..Default::default()
            },
            ButtonEvents::default(),
        )?;
        self.before.automation_id(format!("{prefix}-before"));
        let single = ToggleGroupState::default();
        single.value.set(vec!["b".into()]);
        let outline = ToggleGroupProps {
            variant: Some(ToggleVariant::Outline),
            spacing: 0.0,
            ..Default::default()
        };
        self.single.configure(
            theme,
            &single,
            "Single · joined outline",
            "Single",
            outline,
            ToggleGroupEvents::default(),
        )?;
        self.single.group.automation_id(format!("{prefix}-single"));
        let a_state = ToggleState::default();
        let visible_b = StateCell::new(true);
        let mut c_key = None;
        for (value, label, disabled) in [
            ("a", "A", false),
            ("b", "B", false),
            ("disabled", "Disabled", true),
            ("c", "C", false),
        ] {
            let state = if value == "a" {
                a_state.clone()
            } else {
                let s = ToggleState::default();
                s.disabled.set(disabled);
                s
            };
            let visible = if value == "b" {
                visible_b.clone()
            } else {
                StateCell::new(true)
            };
            let key = add(
                &self.single.group,
                theme,
                &format!("{prefix}-single"),
                (value, label),
                &state,
                visible,
                ToggleEvents::default(),
            );
            if value == "c" {
                c_key = Some(key)
            }
        }
        let multi = ToggleGroupState::default();
        multi.multiple.set(true);
        multi.value.set(vec!["a".into()]);
        self.multiple.configure(
            theme,
            &multi,
            "Multiple · 8px gap",
            "Multiple",
            ToggleGroupProps::default(),
            ToggleGroupEvents::default(),
        )?;
        for (value, label) in [("a", "A"), ("b", "B"), ("c", "C")] {
            add(
                &self.multiple.group,
                theme,
                &format!("{prefix}-multiple"),
                (value, label),
                &ToggleState::default(),
                StateCell::new(true),
                ToggleEvents::default(),
            );
        }
        let vertical = ToggleGroupState::default();
        vertical.orientation.set(Orientation::Vertical);
        vertical.value.set(vec!["buy".into()]);
        self.vertical.configure(
            theme,
            &vertical,
            "Vertical · small",
            "Vertical",
            ToggleGroupProps {
                size: Some(ToggleSize::Sm),
                ..outline
            },
            ToggleGroupEvents::default(),
        )?;
        for (value, label) in [
            ("buy", "Buy"),
            ("sell", "Sell"),
            ("longer label", "Longer label"),
        ] {
            let id = format!("{prefix}-vertical-{label}");
            let t = theme.clone();
            self.vertical
                .group
                .handle()
                .push_with(value, move |item, c| {
                    item.configure(
                        c,
                        &t,
                        &ToggleState::default(),
                        ToggleProps {
                            label,
                            size: ToggleSize::Lg,
                            ..Default::default()
                        },
                        ToggleEvents::default(),
                    )?;
                    item.automation_id(&id);
                    Ok(())
                })
                .unwrap();
        }
        let rtl = ToggleGroupState {
            direction: Some(StateCell::new(gfx_ui_shadcn::direction::Direction::Rtl)),
            layout_direction: StateCell::new(gfx_ui_shadcn::direction::Direction::Rtl),
            ..Default::default()
        };
        rtl.value.set(vec!["b".into()]);
        self.rtl.configure(
            theme,
            &rtl,
            "RTL",
            "RTL",
            outline,
            ToggleGroupEvents::default(),
        )?;
        for (value, label) in [("a", "A"), ("b", "B"), ("c", "C")] {
            add(
                &self.rtl.group,
                theme,
                &format!("{prefix}-rtl"),
                (value, label),
                &ToggleState::default(),
                StateCell::new(true),
                ToggleEvents::default(),
            );
        }
        let message = self.message.clone();
        self.cancel.configure(
            theme,
            &ToggleGroupState::default(),
            "Cancellation",
            "Cancellation",
            ToggleGroupProps {
                variant: Some(ToggleVariant::Outline),
                ..Default::default()
            },
            ToggleGroupEvents::new(move |_, _| {
                message.set("Group veto".to_owned());
                Ok(ChangeDecision::Cancel)
            }),
        )?;
        let message = self.message.clone();
        add(
            &self.cancel.group,
            theme,
            &format!("{prefix}-veto"),
            ("item", "Item veto"),
            &ToggleState::default(),
            StateCell::new(true),
            ToggleEvents::new(move |_, _| {
                message.set("Item veto".to_owned());
                Ok(ChangeDecision::Cancel)
            }),
        );
        add(
            &self.cancel.group,
            theme,
            &format!("{prefix}-veto"),
            ("group", "Group veto"),
            &ToggleState::default(),
            StateCell::new(true),
            ToggleEvents::default(),
        );
        let controlled = ToggleGroupState::default();
        let value = controlled.value.clone();
        let message = self.message.clone();
        self.controlled.configure(
            theme,
            &controlled,
            "Controlled publication",
            "Controlled",
            ToggleGroupProps {
                variant: Some(ToggleVariant::Outline),
                ..Default::default()
            },
            ToggleGroupEvents::new(move |_, _| {
                value.set(vec!["b".into()]);
                message.set("Controlled B".to_owned());
                Ok(ChangeDecision::Accept)
            }),
        )?;
        for (value, label) in [("a", "A"), ("b", "B")] {
            add(
                &self.controlled.group,
                theme,
                &format!("{prefix}-controlled"),
                (value, label),
                &ToggleState::default(),
                StateCell::new(true),
                ToggleEvents::default(),
            );
        }
        self.controls.flex_direction(flex_row()).gap(px(8.0));
        let disabled = a_state.disabled.clone();
        self.disable.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Disable A",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                disabled.set(true);
                Ok(())
            }),
        )?;
        self.disable.automation_id(format!("{prefix}-disable-a"));
        let visible = visible_b.clone();
        self.hide.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Hide B",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                visible.set(false);
                Ok(())
            }),
        )?;
        self.hide.automation_id(format!("{prefix}-hide-b"));
        let handle = self.single.group.handle();
        let c_key = c_key.unwrap();
        self.reorder.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Reorder",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                handle.move_child(c_key, 0)?;
                Ok(())
            }),
        )?;
        self.reorder.automation_id(format!("{prefix}-reverse"));
        let message = self.message.clone();
        self.reset.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Reset",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                a_state.disabled.set(false);
                visible_b.set(true);
                single.value.set(vec!["b".into()]);
                message.set("Ready".to_owned());
                Ok(())
            }),
        )?;
        self.reset.automation_id(format!("{prefix}-reset"));
        self.status
            .text(&self.message)
            .family(FONT_FAMILY)
            .font_size(14.0)
            .line_height(20.0)
            .color(theme.tokens.get_val().foreground)
            .semantic_role(SemanticRole::Label)
            .semantic_value(&self.message)
            .automation_id(format!("{prefix}-group-status"));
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
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct GroupsApp {
    window: Window<Groups>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native ToggleGroup".into(),
        width: 1040,
        height: 900,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let suffix = if std::env::var_os("SHADCN_VEGA").is_some() {
            "-vega"
        } else {
            ""
        };
        window = window.spawn_automation_test(
            1,
            gfx_ui::automation::AutomationScenario::new("native-toggle-groups").step(
                "roving focus, transaction veto, controlled state and stable reorder",
                move |ui| async move {
                    ui.wait_for_id("light-single-a").visible().await?;
                    ui.move_mouse((1020.0, 880.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let image = ui.screenshot_full().await?;
                    image.save(format!("artifacts/native-toggle-groups{suffix}.png"))?;
                    // CSS outer shadows never tint the transparent interior of Outline controls.
                    for id in ["light-single-a", "light-veto-item"] {
                        let b = ui.find_by_id(id).await?.snapshot().await?.bounds;
                        let scale = image.width() as f32 / 1040.0;
                        let x = ((b.x + 4.0) * scale).floor() as usize;
                        let y = ((b.y + b.height / 2.0) * scale).floor() as usize;
                        let offset = (y * image.width() as usize + x) * 4;
                        assert_eq!(&image.rgba8()[offset..][..4], &[255; 4], "{id} interior");
                    }
                    let a = ui.find_by_id("light-single-a").await?;
                    let original = a.snapshot().await?;
                    ui.find_by_id("light-before").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-single-a").focused(true).await?;
                    ui.wait_for_id("light-single-b").pressed(true).await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.wait_for_id("light-single-b").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.wait_for_id("light-single-c").focused(true).await?;
                    ui.wait_for_id("light-single-c").pressed(false).await?;
                    ui.screenshot_full()
                        .await?
                        .save(format!("artifacts/native-toggle-groups-focus{suffix}.png"))?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-single-c").pressed(true).await?;
                    ui.wait_for_id("light-single-b").pressed(false).await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-single-c").pressed(false).await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-single-c").pressed(true).await?;
                    ui.set_modifiers(gfx_ui::input::ModifiersState::SHIFT)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.set_modifiers(gfx_ui::input::ModifiersState::empty())
                        .await?;
                    ui.wait_for_id("light-before").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-single-c").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-multiple-a").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.press_key(Key::Named(NamedKey::Space)).await?;
                    ui.wait_for_id("light-multiple-a").pressed(true).await?;
                    ui.wait_for_id("light-multiple-b").pressed(true).await?;
                    ui.find_by_id("light-veto-item").await?.click().await?;
                    ui.wait_for_id("light-veto-item").pressed(false).await?;
                    ui.wait_for_id("light-group-status")
                        .value("Item veto")
                        .await?;
                    ui.find_by_id("light-veto-group").await?.click().await?;
                    ui.wait_for_id("light-veto-group").pressed(false).await?;
                    ui.wait_for_id("light-group-status")
                        .value("Group veto")
                        .await?;
                    ui.find_by_id("light-controlled-a").await?.click().await?;
                    ui.wait_for_id("light-controlled-a").pressed(false).await?;
                    ui.wait_for_id("light-controlled-b").pressed(true).await?;
                    ui.find_by_id("light-rtl-b").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.wait_for_id("light-rtl-a").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::ArrowLeft)).await?;
                    ui.wait_for_id("light-rtl-b").focused(true).await?;
                    ui.find_by_id("light-vertical-Buy").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
                    ui.wait_for_id("light-vertical-Buy").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.wait_for_id("light-vertical-Sell").focused(true).await?;
                    ui.press_key(Key::Named(NamedKey::End)).await?;
                    ui.wait_for_id("light-vertical-Longer label")
                        .focused(true)
                        .await?;
                    ui.press_key(Key::Named(NamedKey::Home)).await?;
                    ui.wait_for_id("light-vertical-Buy").focused(true).await?;
                    ui.find_by_id("light-disable-a").await?.click().await?;
                    ui.find_by_id("light-before").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Tab)).await?;
                    ui.wait_for_id("light-single-c").focused(true).await?;
                    ui.find_by_id("light-hide-b").await?.click().await?;
                    ui.find_by_id("light-single-c").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::Home)).await?;
                    ui.wait_for_id("light-single-c").focused(true).await?;
                    ui.find_by_id("light-reset").await?.click().await?;
                    ui.find_by_id("light-reverse").await?.click().await?;
                    assert_eq!(a.snapshot().await?.id, original.id);
                    ui.find_by_id("light-single-c").await?.focus().await?;
                    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
                    ui.wait_for_id("light-single-a").focused(true).await?;
                    ui.wait_for_id("light-single-b").pressed(true).await?;
                    ui.move_mouse((1020.0, 880.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.screenshot_full().await?.save(format!(
                        "artifacts/native-toggle-groups-updated{suffix}.png"
                    ))?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(GroupsApp { window }).run(())
}
