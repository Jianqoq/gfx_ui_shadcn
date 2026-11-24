//! Real Windows replay for the Combobox Motion binding.
#[path = "combobox_motion/portal.rs"]
mod portal;
use anyhow::{Context, ensure};
use gfx_ui_shadcn::{
    combobox::{
        Combobox, ComboboxContentProps, ComboboxContext, ComboboxEvents, ComboboxInput,
        ComboboxItem, ComboboxItemProps, ComboboxList, ComboboxState, Position, Side,
    },
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::AutomationValue,
        var::State,
    },
    theme::{FONT_FAMILY, FONT_INTER, Theme},
};
use std::{
    rc::Rc,
    time::{Duration, Instant},
};

#[component(hierarchy:root {combo editor})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    combo: Combobox,
    #[child]
    editor: ComboboxInput,
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let side = requested_side()?;
        let theme = Theme::default();
        theme.provide_window_text_style(ctx)?;
        let completion = State::new(String::new());
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background)
            .automation_id("completion")
            .semantic_value(&completion);
        let rows = ["Apple", "Banana", "Cherry"];
        let items = State::new(rows.map(str::to_owned).into());
        let state = ComboboxState::<String>::new(None);
        self.combo.configure(
            ctx,
            &state,
            ComboboxEvents {
                on_open_change_complete: Some(Rc::new(move |open| {
                    let mut events = completion.get_ref().clone();
                    events.push(if open { '+' } else { '-' });
                    completion.set(events);
                    Ok(())
                })),
                ..Default::default()
            },
            Some(&items),
            Some("en-US"),
        )?;
        let combo = self.combo.context();
        self.editor
            .configure(ctx, &theme, &combo, Default::default())?;
        self.editor.editor_mut().automation_id("editor");
        self.editor
            .position(absolute())
            .inset_left(px(390.))
            .inset_top(px(280.))
            .width(px(170.));
        let body_theme = theme.clone();
        self.combo.set_content::<ComboboxList, _>(
            ctx,
            &theme,
            ComboboxContentProps {
                position: Position {
                    side,
                    ..ComboboxContentProps::default().position
                },
                ..Default::default()
            },
            move |popup, ctx, combo| populate(ctx, &body_theme, combo, popup.body_mut(), rows),
        )?;
        Ok(())
    }
}

fn populate(
    ctx: &mut BuildContext,
    theme: &Theme,
    combo: &ComboboxContext,
    list: &mut ComboboxList,
    rows: [&'static str; 3],
) -> gfx_ui::errors::Result<()> {
    list.configure(ctx, theme, combo)?;
    for label in rows {
        let theme = theme.clone();
        let combo = combo.clone();
        list.body_mut()
            .handle()
            .push_with::<ComboboxItem, _>(move |item, ctx| {
                item.configure(
                    ctx,
                    &theme,
                    &combo,
                    ComboboxItemProps::new(label.into(), label),
                )?;
                item.automation_id(label);
                Ok(())
            })
            .map_err(anyhow::Error::from)?;
    }
    Ok(())
}

async fn replay(ui: UiAutomation) -> anyhow::Result<()> {
    ui.find_by_id("editor").await?.focus().await?;
    let mut first_option = None;
    for (key, expanded, notifications) in [
        (NamedKey::ArrowDown, true, "+"),
        (NamedKey::Escape, false, "+-"),
        (NamedKey::ArrowDown, true, "+-+"),
        (NamedKey::Escape, false, "+-+-"),
    ] {
        ui.press_key(Key::Named(key)).await?;
        // Hidden automation windows can stop receiving automatic paints.
        // Use the normal presentation transaction, with no seek or test clock,
        // and wait on the popup completion because the editor caret repeats.
        let start = Instant::now();
        let notifications = AutomationValue::Text(notifications.into());
        let view = loop {
            ui.render_frame().await?;
            let view = ui.semantics_snapshot().await?;
            let callback = view
                .unique_node_by_automation_id("completion")
                .context("completion")?;
            if callback.value.as_ref() == Some(&notifications) {
                break view;
            }
            ensure!(
                start.elapsed() < Duration::from_secs(5),
                "popup did not complete after {key:?}"
            );
        };
        let input = view
            .unique_node_by_automation_id("editor")
            .context("editor")?;
        ensure!(
            input.expanded == Some(expanded) && input.focused,
            "editor after {key:?}"
        );
        let option = view.unique_node_by_automation_id("Apple");
        if expanded {
            let option = option.context("open popup option")?;
            if let Some(previous) = first_option {
                ensure!(
                    option.id != previous,
                    "reopened after the old exit completed"
                );
            }
            first_option = Some(option.id);
        } else {
            ensure!(option.is_none(), "closed popup still exposes options");
        }
    }
    println!("Native Combobox window completed two keyboard-controlled entrances and exits");
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn requested_side() -> anyhow::Result<Side> {
    Ok(
        match std::env::var("SHADCN_COMBOBOX_MOTION_SIDE").as_deref() {
            Ok("top") => Side::Top,
            Ok("left") => Side::Left,
            Ok("right") => Side::Right,
            Ok("bottom") | Err(_) => Side::Bottom,
            Ok(value) => anyhow::bail!("unknown Combobox side {value}"),
        },
    )
}

fn main() -> anyhow::Result<()> {
    if std::env::var_os("SHADCN_COMBOBOX_PORTAL_MOTION").is_some() {
        return portal::run();
    }
    let window = Window::new(WindowConfig {
        title: "Combobox motion window replay".into(),
        width: 980,
        height: 660,
        default_font: Some(FONT_FAMILY),
        base_color: gfx_ui::Color::WHITE,
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("combobox-motion")
            .step("Complete native popup transitions", replay),
    );
    AppRunner::new(Demo { window }).run(())
}
