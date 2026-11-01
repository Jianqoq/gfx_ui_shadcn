//! The real Header/Trigger parts, with the same optional-panel composition as the source fixture.
use gfx_ui_shadcn::{
    accordion::{
        Accordion, AccordionEvents, AccordionItem, AccordionItemEvents, AccordionItemProps,
        AccordionState, AccordionTrigger, AccordionTriggerProps,
    },
    button::{Button, ButtonEvents, ButtonProps},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect, Text},
        input::{Key, NamedKey},
        layout::StyleExt,
        lib::taffy::FlexWrap,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::{State, StateCell},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme, Tokens},
};
use std::{rc::Rc, time::Duration};
fn append(log: &State<String>, value: String) {
    let old = log.get_ref().clone();
    log.set(if old == "Ready" {
        value
    } else {
        format!("{old} | {value}")
    });
}
#[component(hierarchy:root {heading accordion {first second third} controls log})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    accordion: Accordion,
    #[child]
    first: AccordionItem<AccordionTrigger>,
    #[child]
    second: AccordionItem<AccordionTrigger>,
    #[child]
    third: AccordionItem<AccordionTrigger>,
    #[child]
    controls: DynChildren,
    #[child]
    log: Text,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
        style: Style,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.tokens.set(Tokens::neutral(mode));
        theme.style.set(style);
        let log = State::new("Ready".to_owned());
        let value = State::new(vec!["first".to_owned()]);
        let state = AccordionState::controlled(value.clone());
        let veto = StateCell::new(false);
        self.root
            .width(pct(50.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Accordion".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(theme.tokens.get_val().foreground);
        let output = value.clone();
        let events = log.clone();
        let cancel = veto.clone();
        self.accordion.configure(
            ctx,
            &state,
            AccordionEvents::new(move |next, details| {
                append(&events, format!("root:{}", next.join(",")));
                if cancel.get_val() {
                    details.cancel();
                } else {
                    output.set(next.to_vec());
                }
                Ok(())
            }),
        )?;
        for (item, id, label) in [
            (&mut self.first, "first", "Is it accessible?"),
            (&mut self.second, "second", "Can I customize it?"),
            (&mut self.third, "disabled", "Disabled item"),
        ] {
            let events = log.clone();
            let own = StateCell::new(id == "disabled");
            item.configure(
                ctx,
                &theme,
                &self.accordion.context(),
                AccordionItemProps {
                    value: Some(id),
                    disabled: Some(&own),
                },
                AccordionItemEvents::new(move |open, _| {
                    append(&events, format!("item:{id}:{open}"));
                    Ok(())
                }),
            )?;
            item.content.configure(
                ctx,
                &theme,
                &item.context(),
                AccordionTriggerProps {
                    label,
                    ..Default::default()
                },
            )?;
            item.content
                .button_mut()
                .automation_id(format!("{prefix}-trigger-{id}"));
        }
        self.controls
            .flex_direction(flex_row())
            .flex_wrap(FlexWrap::Wrap)
            .gap(px(8.0));
        let disabled = state.disabled.clone();
        let keep = state.keep_mounted.clone();
        type Action = (&'static str, &'static str, Rc<dyn Fn()>);
        let actions: [Action; 4] = [
            (
                "Toggle disabled",
                "disable",
                Rc::new(move || disabled.set(!disabled.get_val())),
            ),
            (
                "Open second",
                "open-second",
                Rc::new(move || value.set(vec!["second".into()])),
            ),
            (
                "Toggle veto",
                "veto",
                Rc::new(move || veto.set(!veto.get_val())),
            ),
            (
                "Toggle retention",
                "keep",
                Rc::new(move || keep.set(!keep.get_val())),
            ),
        ];
        for (label, id, action) in actions {
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            self.controls
                .handle()
                .push_with::<Button, _>(move |button, ctx| {
                    button.configure(
                        ctx,
                        &theme,
                        ButtonProps {
                            label,
                            ..Default::default()
                        },
                        ButtonEvents::new(move |_| {
                            action();
                            Ok(())
                        }),
                    )?;
                    button.automation_id(format!("{prefix}-{id}"));
                    Ok(())
                })?;
        }
        self.log
            .text(&log)
            .semantic_value(&log)
            .automation_id(format!("{prefix}-events"))
            .family(FONT_FAMILY)
            .font_size(12.0)
            .line_height(20.0)
            .color(theme.tokens.get_val().muted_foreground);
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        self.light.configure(ctx, Mode::Light, "light", style)?;
        self.dark.configure(ctx, Mode::Dark, "dark", style)
    }
}
#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Native Accordion triggers".into(),
        width: 920,
        height: 640,
        pixel_align: false,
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
        window=window.spawn_automation_test(1,gfx_ui::automation::AutomationScenario::new("native-accordion-triggers")
            .step("ordinary Tab order, disabled focus, activation and Root veto",move|ui|async move{
                ui.wait_for_id("light-trigger-first").visible().await?;ui.move_mouse((910.0,630.0)).await?;ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.screenshot_full().await?.save(format!("artifacts/native-accordion-triggers-{style}.png"))?;
                let snapshot=ui.semantics_snapshot().await?;
                let rows=snapshot.nodes.iter().filter_map(|n|n.automation_id.as_ref().map(|id|{let b=n.bounds;serde_json::json!({"id":id,"x":b.x,"y":b.y,"width":b.width,"height":b.height,"expanded":n.expanded,"disabled":n.disabled,"focusable":n.focusable})})).collect::<Vec<_>>();
                std::fs::write(format!("artifacts/native-accordion-triggers-{style}.json"),serde_json::to_string_pretty(&rows)?)?;
                ui.find_by_id("light-trigger-first").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::ArrowDown)).await?;ui.wait_for_id("light-trigger-first").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;ui.wait_for_id("light-trigger-second").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Tab)).await?;ui.wait_for_id("light-trigger-disabled").focused(true).await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;
                assert_eq!(ui.semantics_snapshot().await?.unique_node_by_automation_id("light-trigger-disabled").unwrap().expanded,Some(false));
                ui.find_by_id("light-trigger-first").await?.focus().await?;ui.wait_until_idle(Duration::from_secs(2)).await?;
                ui.screenshot_full().await?.save(format!("artifacts/native-accordion-triggers-{style}-focus.png"))?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;
                ui.wait_for_id("light-events").value("item:first:false | root:").await?;
                ui.find_by_id("light-trigger-second").await?.click().await?;
                ui.wait_for_id("light-events").value("item:first:false | root: | item:second:true | root:second").await?;
                ui.find_by_id("light-veto").await?.click().await?;ui.find_by_id("light-trigger-first").await?.click().await?;
                ui.wait_until_idle(Duration::from_secs(2)).await?;
                assert_eq!(ui.semantics_snapshot().await?.unique_node_by_automation_id("light-trigger-first").unwrap().expanded,Some(false));
                ui.find_by_id("light-disable").await?.click().await?;ui.find_by_id("light-trigger-second").await?.focus().await?;
                ui.press_key(Key::Named(NamedKey::Space)).await?;ui.wait_until_idle(Duration::from_secs(2)).await?;
                let snapshot=ui.semantics_snapshot().await?;let second=snapshot.unique_node_by_automation_id("light-trigger-second").unwrap();
                assert!(second.disabled&&second.focusable&&second.focused);assert_eq!(second.expanded,Some(true));
                Ok(())
            }));
    }
    AppRunner::new(Demo { window }).run(())
}
