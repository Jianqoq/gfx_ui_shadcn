//! Native/browser acceptance for the pinned Base RadioGroup, using real nested native rows.
use gfx_ui_shadcn::{
    checkable::ChangeDecision,
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::UiAutomation,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        input::{Key, ModifiersState, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        text::TextWeight,
        var::State,
    },
    radio_group::*,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use std::{cell::Cell, rc::Rc, time::Duration};
fn text(t: &mut Text, theme: &Theme, value: &str, size: f32, line: f32, weight: TextWeight) {
    t.text(value.to_owned())
        .family(FONT_FAMILY)
        .font_size(size)
        .line_height(line)
        .weight(weight)
        .color(theme.tokens.get_val().foreground);
}
#[component(hierarchy:root {radio label})]
struct Row {
    #[child]
    root: Rect,
    #[child]
    radio: RadioGroupItem,
    #[child]
    label: Text,
}
#[component(hierarchy:root {title group})]
struct Selection {
    #[child]
    root: Rect,
    #[child]
    title: Text,
    #[child]
    group: RadioGroup,
}
impl Selection {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
        kind: &'static str,
    ) -> gfx_ui::errors::Result<()> {
        self.root
            .flex_direction(flex_column())
            .gap(px(8.0))
            .min_width(px(0.0))
            .flex_grow(1.0)
            .flex_basis(px(0.0));
        text(&mut self.title, theme, kind, 14.0, 20.0, TextWeight::MEDIUM);
        let mut state = if kind == "controlled" {
            RadioGroupState::controlled(State::new(Some("b".to_owned())))
        } else {
            RadioGroupState::new(Some("b".to_owned()))
        };
        state.disabled.set(kind == "disabled");
        state.read_only.set(kind == "readonly");
        state.direction = Some(gfx_ui::var::StateCell::new(if kind == "rtl" {
            gfx_ui_shadcn::direction::Direction::Rtl
        } else {
            gfx_ui_shadcn::direction::Direction::Ltr
        }));
        let log = State::new("0:".to_owned());
        self.title
            .semantic_role(SemanticRole::Label)
            .semantic_value(&log)
            .automation_id(format!("{prefix}-{kind}-log"));
        let value = state.value.clone();
        let count = Rc::new(Cell::new(0));
        self.group.configure(
            ctx,
            theme,
            &state,
            RadioGroupProps {
                accessible_name: Some(kind),
                name: Some(kind),
                ..Default::default()
            },
            RadioGroupEvents::new(move |next, _| {
                count.set(count.get() + 1);
                log.set(format!("{}:{next}", count.get()));
                if kind == "reentrant" {
                    value.set(Some("c".to_owned()));
                }
                Ok(if kind == "veto" {
                    ChangeDecision::Cancel
                } else {
                    ChangeDecision::Accept
                })
            }),
        )?;
        self.group.automation_id(format!("{prefix}-{kind}"));
        let context = self.group.context();
        for option in ["a", "b", "c", "d"] {
            let theme = theme.clone();
            let context = context.clone();
            let id = format!("{prefix}-{kind}-{option}");
            self.group
                .handle()
                .push_with::<Row, _>(move |row, ctx| {
                    row.root
                        .flex_direction(flex_row())
                        .align_items(align_center())
                        .gap(px(8.0))
                        .height(px(20.0));
                    let own = RadioGroupItemState::default();
                    own.disabled.set(option == "d");
                    row.radio.configure(
                        ctx,
                        &theme,
                        &own,
                        RadioGroupItemProps {
                            group: Some(&context),
                            accessible_name: Some(&format!("{kind} {option}")),
                            ..RadioGroupItemProps::new(option.to_owned())
                        },
                    )?;
                    row.radio.automation_id(id);
                    text(
                        &mut row.label,
                        &theme,
                        &option.to_uppercase(),
                        14.0,
                        20.0,
                        TextWeight::NORMAL,
                    );
                    Ok(())
                })
                .unwrap();
        }
        Ok(())
    }
}
#[component(hierarchy:root {heading grid {first {normal readonly disabled} second {controlled veto reentrant}}
    direction rtl nested standalone {empty other invalid}})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    grid: Rect,
    #[child]
    first: Rect,
    #[child]
    second: Rect,
    #[child]
    normal: Selection,
    #[child]
    readonly: Selection,
    #[child]
    disabled: Selection,
    #[child]
    controlled: Selection,
    #[child]
    veto: Selection,
    #[child]
    reentrant: Selection,
    #[child]
    direction: Text,
    #[child]
    rtl: Selection,
    #[child]
    nested: Text,
    #[child]
    standalone: Rect,
    #[child]
    empty: RadioGroupItem,
    #[child]
    other: RadioGroupItem,
    #[child]
    invalid: RadioGroupItem,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> gfx_ui::errors::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            theme.style.set(Style::Vega);
        }
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .gap(px(24.0))
            .color(theme.tokens.get_val().background);
        text(
            &mut self.heading,
            &theme,
            "Radio groups",
            16.0,
            24.0,
            TextWeight::MEDIUM,
        );
        self.grid
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(px(24.0));
        for row in [&mut self.first, &mut self.second] {
            row.width(pct(100.0))
                .flex_direction(flex_row())
                .gap(px(24.0));
        }
        for (section, kind) in [
            (&mut self.normal, "normal"),
            (&mut self.readonly, "readonly"),
            (&mut self.disabled, "disabled"),
            (&mut self.controlled, "controlled"),
            (&mut self.veto, "veto"),
            (&mut self.reentrant, "reentrant"),
        ] {
            section.configure(ctx, &theme, prefix, kind)?;
        }
        text(
            &mut self.direction,
            &theme,
            "rtl",
            14.0,
            20.0,
            TextWeight::NORMAL,
        );
        self.rtl.configure(ctx, &theme, prefix, "rtl")?;
        // These fixture texts mirror context-only DirectionProvider; it is not an implemented export.
        self.rtl
            .root
            .flex_grow(0.0)
            .flex_basis(gfx_ui::lib::taffy::Dimension::auto());
        text(
            &mut self.nested,
            &theme,
            "ltr",
            14.0,
            20.0,
            TextWeight::NORMAL,
        );
        self.standalone.flex_direction(flex_row()).gap(px(24.0));
        for (item, value, name, invalid) in [
            (&mut self.empty, "", "empty", false),
            (&mut self.other, "other", "other", false),
            (&mut self.invalid, "", "invalid", true),
        ] {
            let state = RadioGroupItemState::default();
            state.invalid.set(invalid);
            item.configure(
                ctx,
                &theme,
                &state,
                RadioGroupItemProps {
                    accessible_name: Some(name),
                    ..RadioGroupItemProps::new(value.to_owned())
                },
            )?;
            item.automation_id(format!("{prefix}-standalone-{name}"));
        }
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
async fn arrow_modifiers_follow_base(ui: UiAutomation) -> anyhow::Result<()> {
    ui.find_by_id("dark-normal-b").await?.focus().await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;
    ui.wait_for_id("dark-normal-c").focused(true).await?;
    ui.wait_for_id("dark-normal-c").checked(true).await?;
    ui.wait_for_id("dark-normal-log").value("1:c").await?;

    for modifiers in [
        ModifiersState::CONTROL,
        ModifiersState::ALT,
        ModifiersState::SUPER,
        ModifiersState::CONTROL | ModifiersState::SHIFT,
    ] {
        ui.set_modifiers(modifiers).await?;
        ui.press_key(Key::Named(NamedKey::ArrowUp)).await?;
        ui.wait_for_id("dark-normal-c").focused(true).await?;
        ui.wait_for_id("dark-normal-c").checked(true).await?;
        ui.wait_for_id("dark-normal-log").value("1:c").await?;
    }

    ui.find_by_id("dark-rtl-b").await?.focus().await?;
    ui.set_modifiers(ModifiersState::SHIFT).await?;
    ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;
    ui.wait_for_id("dark-rtl-a").focused(true).await?;
    ui.wait_for_id("dark-rtl-a").checked(true).await?;
    ui.wait_for_id("dark-rtl-log").value("1:a").await?;
    ui.set_modifiers(ModifiersState::empty()).await?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native RadioGroup".into(),
        width: 1120,
        height: 1000,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all("artifacts")?;
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            "vega"
        } else {
            "nova"
        };
        window=window.spawn_automation_test(1,gfx_ui::automation::AutomationScenario::new("native-radio-groups")
            .step("official selection, arrows, focus, disabled span, veto and controlled transactions",move|ui|async move{
                ui.wait_for_id("light-normal-b").checked(true).await?;
                ui.move_mouse((1110.0,990.0)).await?;ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.screenshot_full().await?.save(format!("artifacts/native-radio-groups-{style}.png"))?;
                let snapshot=ui.semantics_snapshot().await?;
                std::fs::write(format!("artifacts/native-radio-groups-{style}.json"),serde_json::to_string_pretty(&snapshot.nodes.iter().filter_map(|n| n.automation_id.as_ref().map(|id| {let b=n.bounds;serde_json::json!({"id":id,"x":b.x,"y":b.y,"width":b.width,"height":b.height,"checked":n.checked,"disabled":n.disabled,"focusable":n.focusable,"required":n.required})})).collect::<Vec<_>>())?)?;
                ui.find_by_id("light-normal-b").await?.focus().await?;
                for (key,option) in [(NamedKey::ArrowRight,"c"),(NamedKey::ArrowDown,"a"),(NamedKey::ArrowLeft,"c"),
                    (NamedKey::ArrowUp,"b"),(NamedKey::Home,"b"),(NamedKey::End,"b")] {
                    ui.press_key(Key::Named(key)).await?;
                    ui.wait_for_id(format!("light-normal-{option}")).focused(true).await?;
                    ui.wait_for_id(format!("light-normal-{option}")).checked(true).await?;
                }
                ui.find_by_id("light-normal-a").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::Enter)).await?;ui.wait_for_id("light-normal-b").checked(true).await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;ui.wait_for_id("light-normal-a").checked(true).await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;ui.wait_for_id("light-normal-log").value("5:a").await?;
                ui.find_by_id("light-readonly-b").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;ui.wait_for_id("light-readonly-c").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;ui.wait_for_id("light-readonly-b").checked(true).await?;
                ui.find_by_id("light-readonly-b").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;ui.wait_for_id("light-disabled-b").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;ui.wait_for_id("light-disabled-log").value("0:").await?;
                ui.screenshot_full().await?.save(format!("artifacts/native-radio-groups-{style}-disabled-focus.png"))?;
                for kind in ["controlled","veto","reentrant"]{
                    let item = ui.find_by_id(format!("light-{kind}-a")).await?.snapshot().await?;
                    let center = item.bounds.center().ok_or_else(|| anyhow::anyhow!("Missing radio bounds"))?;
                    // The expanded hit child receives the actual pointer and forwards activation.
                    // The strict selector helper requires the top hit ID to be the radio itself.
                    ui.click(center, MouseButton::Left).await?;
                    ui.wait_for_id(format!("light-{kind}-log")).value("1:a").await?;
                    ui.wait_for_id(format!("light-{kind}-{}",if kind=="reentrant"{"c"}else{"b"})).checked(true).await?;
                }
                ui.find_by_id("light-rtl-b").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::ArrowRight)).await?;ui.wait_for_id("light-rtl-a").focused(true).await?;
                ui.wait_for_id("light-rtl-a").checked(true).await?;
                Ok(())
            })
            .step("arrow modifiers follow Base", arrow_modifiers_follow_base));
    }
    AppRunner::new(GroupsApp { window }).run(())
}
