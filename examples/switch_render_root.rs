//! Exercise the retained authored roots through the native keyboard, pointer and form paths.
use gfx_ui_shadcn::{
    checkable::{ChangeDecision, CheckableEvents, CheckableState},
    data::Attributes,
    field::{FieldSet, GroupKind},
    form::{FieldProps, Form, FormContext},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{DynChildren, Rect},
        input::{Key, MouseButton, NamedKey},
        interaction::{PointerEvents, component_event::ActivationSource},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::{AutomationNode, AutomationValue, SemanticRole, SemanticValue},
        var::{State, StateCell},
    },
    style::Style,
    switch::{SwitchProps, SwitchRender, SwitchRenderProps, SwitchSize},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};

const SIZE: (u32, u32) = (230, 110);
const CONTROLS: [&str; 2] = ["native", "custom"];

#[component(hierarchy:root {form {before fieldset}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    before: Rect,
    #[child]
    fieldset: FieldSet,
}

#[component(hierarchy:root {target})]
struct AuthoredRoot {
    #[child]
    root: Rect,
    #[child]
    target: Rect,
}

#[derive(Clone, Default)]
struct Options {
    cancel: StateCell<bool>,
    disabled: StateCell<bool>,
    fieldset: StateCell<bool>,
    read_only: StateCell<bool>,
}

#[derive(Clone, Default)]
struct Report {
    events: Rc<RefCell<Vec<String>>>,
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

fn at(widget: &mut impl StyleExt, left: f32, top: f32) {
    widget
        .position(absolute())
        .inset_left(px(left))
        .inset_top(px(top));
}

fn append_switches(
    host: &DynChildren,
    form: &FormContext,
    theme: &Theme,
    options: &Options,
    report: &Report,
) -> anyhow::Result<()> {
    for (native_button, id, left, size) in [
        (true, "native", 62., SwitchSize::Default),
        (false, "custom", 139., SwitchSize::Sm),
    ] {
        let (form, theme, options, report) =
            (form.clone(), theme.clone(), options.clone(), report.clone());
        host.handle()
            .push_with::<SwitchRender<AuthoredRoot>, _>(move |render, ctx| {
                let mut state = CheckableState::default();
                state.disabled = options.disabled.clone();
                state.read_only = options.read_only.clone();
                state.value.set("yes".to_owned());
                state.unchecked_value.set(Some("no".to_owned()));
                state.required.set(true);
                let attrs = State::new(Attributes::default().with("authored", id));
                let props = SwitchRenderProps {
                    switch: SwitchProps {
                        accessible_name: id,
                        size,
                    },
                    native_button,
                    attributes: Some(&attrs),
                    ..Default::default()
                };
                // Reconfigure real retained roots after installing a caller-owned handler.
                render.configure_render(ctx, &theme, &state, props, Default::default())?;
                let root_id = render.root.id();
                assert_eq!(render.id(), root_id);
                let actions = report.events.clone();
                render.root.on_activated(ctx, move |event| {
                    if native_button || event.event.source != ActivationSource::Keyboard {
                        actions.borrow_mut().push(format!("{id}:click"));
                        if options.cancel.get_val() {
                            event.prevent_component_action();
                        }
                    }
                    Ok(())
                });
                let actions = report.events.clone();
                render.configure_render(
                    ctx,
                    &theme,
                    &state,
                    props,
                    CheckableEvents::new(move |value, _| {
                        actions.borrow_mut().push(format!("{id}:{value}"));
                        Ok(ChangeDecision::Accept)
                    }),
                )?;
                assert_eq!(render.root.id(), root_id);
                at(render.as_mut(), left, 44.);
                render.automation_id(id);
                render.thumb.automation_id(format!("{id}-thumb"));
                let target = &mut render.root.target;
                target
                    .position(absolute())
                    .inset_left(px(6.))
                    .inset_right(px(6.))
                    .inset_top(px(3.))
                    .inset_bottom(px(3.));
                target
                    .paint_layer(1)
                    .set_pointer_events(PointerEvents::Auto);
                target.automation_id(format!("{id}-target"));
                target.on_clicked(ctx, MouseButton::Left, move |_| Ok(()));
                form.bind(ctx, render.as_ref(), FieldProps { name: Some(id) })?;
                Ok(())
            })?;
    }
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        let options = Options::default();
        let report = Report::default();
        let form = self.form.context();
        self.form
            .configure(ctx, Default::default(), Default::default())?;
        self.form.width(pct(100.)).height(pct(100.));
        self.root.width(pct(100.)).height(pct(100.));
        self.root.color(theme.tokens.get_val().background);
        self.before
            .width(px(1.))
            .height(px(1.))
            .automation_id("before");
        self.before.interaction_handle().set_focus_target(true);
        at(self.before.as_mut(), 20., 19.);
        self.fieldset.width(pct(100.)).height(pct(100.));
        self.fieldset
            .configure(&theme, Some(&options.fieldset), GroupKind::Default);
        self.fieldset.content.height(pct(100.));
        append_switches(&self.fieldset.content, &form, &theme, &options, &report)?;

        for (name, source, value) in [
            ("cancel", &options.cancel, true),
            ("accept", &options.cancel, false),
            ("readonly", &options.read_only, true),
            ("writable", &options.read_only, false),
            ("disable", &options.disabled, true),
            ("enable", &options.disabled, false),
            ("fieldset", &options.fieldset, true),
            ("unfieldset", &options.fieldset, false),
        ] {
            let source = source.clone();
            ctx.register_command(
                self.id(),
                &Command::new(name, name, move |_| {
                    source.set(value);
                    Ok(())
                }),
            )?;
        }
        let data = State::new(String::new());
        let output = data.clone();
        let owner = self.id();
        ctx.register_command(owner, &Command::new("report", "Report", move |event| {
            let ctx = event.build_context()?;
            let form = form.data(&ctx)?;
            let entries = form.entries;
            let focus_visible = ctx.focus_visible_element().is_some();
            output.set(json!({
                "entries": entries, "events": &*report.events.borrow(), "focusVisible": focus_visible,
            }).to_string());
            Ok(())
        }))?;
        self.root
            .automation_id("data")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(data.get_ref().clone())
            }));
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
    let directory = std::env::var_os("SHADCN_SWITCH_RENDER_ROOT_ARTIFACTS")
        .map(PathBuf::from)
        .unwrap_or_else(|| "artifacts/switch-render-root".into());
    std::fs::create_dir_all(&directory)?;
    ui.wait_for_id("native").visible().await?;
    let before = ui.find_by_id("before").await?;
    let native = ui.find_by_id("native").await?;
    let custom = ui.find_by_id("custom").await?;
    let child = ui.find_by_id("custom-target").await?;
    let key = |key| ui.press_key(Key::Named(key));
    let mut states = Vec::new();
    let mut identities = None;
    for phase in [
        "initial",
        "native-enter",
        "custom-enter",
        "custom-space",
        "child-click",
        "padding-click",
        "cancel-native",
        "cancel-custom",
        "read-only",
        "disabled-native",
        "disabled-custom",
        "disabled-fieldset",
        "fieldset-custom",
        "fieldset-cleared",
    ] {
        match phase {
            "native-enter" => {
                key(NamedKey::Tab).await?;
                assert!(before.snapshot().await?.focused);
                key(NamedKey::Tab).await?;
                key(NamedKey::Enter).await?;
            }
            "custom-enter" => {
                key(NamedKey::Tab).await?;
                key(NamedKey::Enter).await?;
            }
            "custom-space" => key(NamedKey::Space).await?,
            "child-click" | "cancel-custom" => {
                before.focus().await?;
                child.click().await?;
            }
            "padding-click" => {
                before.focus().await?;
                ui.click((102., 53.), MouseButton::Left).await?;
            }
            "cancel-native" => {
                ui.invoke_command("cancel").await?;
                key(NamedKey::Enter).await?;
            }
            "read-only" => {
                ui.invoke_command("accept").await?;
                ui.invoke_command("readonly").await?;
                before.focus().await?;
                key(NamedKey::Tab).await?;
                key(NamedKey::Enter).await?;
            }
            "disabled-native" => {
                before.focus().await?;
                ui.invoke_command("writable").await?;
                ui.invoke_command("disable").await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let _ = native.focus().await;
            }
            "disabled-custom" => {
                custom.focus().await?;
                key(NamedKey::Space).await?;
            }
            "disabled-fieldset" => {
                before.focus().await?;
                ui.invoke_command("enable").await?;
                ui.invoke_command("fieldset").await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                let _ = native.focus().await;
            }
            "fieldset-custom" => {
                custom.focus().await?;
                key(NamedKey::Enter).await?;
            }
            "fieldset-cleared" => {
                before.focus().await?;
                ui.invoke_command("unfieldset").await?;
                ui.wait_until_idle(Duration::from_secs(3)).await?;
                key(NamedKey::Tab).await?;
            }
            _ => {}
        }
        ui.move_mouse((218., 105.)).await?;
        ui.wait_until_idle(Duration::from_secs(3)).await?;
        ui.invoke_command("report").await?;
        let snapshot = ui.semantics_snapshot().await?;
        let node = |id: &str| {
            snapshot
                .unique_node_by_automation_id(id)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("No {id} during {phase}"))
        };
        let focus = snapshot
            .nodes
            .iter()
            .find(|n| n.focused)
            .and_then(|n| n.automation_id.as_deref());
        let Some(AutomationValue::Text(data)) = &node("data")?.value else {
            anyhow::bail!("Missing readout during {phase}");
        };
        let mut state: Value = serde_json::from_str(data)?;
        state["phase"] = json!(phase);
        state["focus"] = json!(focus);
        let mut current_ids = Vec::new();
        for id in CONTROLS {
            let root = node(id)?;
            let thumb_id = format!("{id}-thumb");
            let target_id = format!("{id}-target");
            let thumb = node(&thumb_id)?;
            let target = node(&target_id)?;
            assert_eq!(root.role, SemanticRole::Switch);
            assert_eq!(root.name.as_deref(), Some(id));
            assert_eq!(target.parent, Some(root.id));
            current_ids.extend([root.id, thumb.id, target.id]);
            state["controls"][id] = json!({
                "checked": root.checked, "disabled": root.disabled, "readOnly": root.read_only,
                "required": root.required, "box": bounds(&root), "thumb": bounds(&thumb),
            });
        }
        assert_eq!(
            identities.get_or_insert_with(|| current_ids.clone()),
            &current_ids
        );
        states.push(state);
        if matches!(
            phase,
            "initial" | "native-enter" | "child-click" | "disabled-custom"
        ) {
            ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
                .await?
                .save(directory.join(format!("native-{style}-{mode}-{phase}.png")))?;
        }
    }
    let file = directory.join(format!("native-{style}-{mode}.json"));
    std::fs::write(
        file,
        serde_json::to_vec_pretty(&json!({"style":style,"mode":mode,"states":states}))?,
    )?;
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Switch authored roots".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("switch-render-root").step("authored switch activation", capture),
    );
    AppRunner::new(Demo { window }).run(())
}
