use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps, ButtonVariant},
    checkable::ChangeDecision,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::AutomationScenario,
        build::{BuildContext, Widget, WidgetInit},
        command::Command,
        elements::{DynChildId, DynChildren, Rect, Text},
        input::{Key, ModifiersState, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationValue, SemanticRole},
        var::State,
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
    toggle::{ToggleEvents, ToggleProps, ToggleState, ToggleVariant},
    toggle_group::{
        ToggleGroup, ToggleGroupEvents, ToggleGroupHandle, ToggleGroupProps, ToggleGroupState,
    },
};
use std::{cell::Cell, collections::HashMap, rc::Rc, time::Duration};

#[derive(Clone)]
struct Members {
    group: ToggleGroupHandle,
    state: ToggleGroupState,
    items: [ToggleState; 3],
    last: Rc<Cell<Option<DynChildId>>>,
    theme: Theme,
}
impl Members {
    fn populate(&self) -> anyhow::Result<()> {
        for (index, (value, label)) in [("a", "A"), ("b", "B"), ("c", "C")].into_iter().enumerate()
        {
            let state = self.items[index].clone();
            let theme = self.theme.clone();
            let (id, _) = self.group.push_with(value, move |item, ctx| {
                item.configure(
                    ctx,
                    &theme,
                    &state,
                    ToggleProps {
                        label,
                        ..Default::default()
                    },
                    ToggleEvents::default(),
                )?;
                item.automation_id(value);
                Ok(())
            })?;
            if value == "c" {
                self.last.set(Some(id));
            }
        }
        Ok(())
    }
    fn set_available(&self, mask: [bool; 3]) {
        for (state, available) in self.items.iter().zip(mask) {
            state.disabled.set_if_changed(!available);
        }
    }
    fn act(&self, action: &str) -> anyhow::Result<()> {
        match action {
            "before" | "after" => {}
            "disable-b" => self.set_available([true, false, true]),
            "enable-b" => self.set_available([false, true, false]),
            "toggle-group" => self.state.disabled.set(!self.state.disabled.get_val()),
            "populate" => {
                self.set_available([false, true, true]);
                self.populate()?;
            }
            "clear" => {
                self.group.clear()?;
            }
            "reverse" => {
                for id in self.group.child_ids() {
                    self.group.move_child(id, 0)?;
                }
            }
            "remove-c" => {
                self.group.remove(self.last.get().expect("populated C"))?;
            }
            "move-first-last" => {
                let children = self.group.child_ids();
                if let Some(&first) = children.first() {
                    self.group.move_child(first, children.len() - 1)?;
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}

#[component(hierarchy:root {row {before group after} availability membership selection})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    row: Rect,
    #[child]
    before: Button,
    #[child]
    group: ToggleGroup,
    #[child]
    after: Button,
    #[child]
    availability: DynChildren,
    #[child]
    membership: DynChildren,
    #[child]
    selection: Text,
}

fn profile() -> (&'static str, &'static str, String) {
    let style = if std::env::var_os("SHADCN_VEGA").is_some() {
        "vega"
    } else {
        "nova"
    };
    let mode = if std::env::var_os("SHADCN_DARK").is_some() {
        "dark"
    } else {
        "light"
    };
    let scenario = std::env::var("SHADCN_GROUP_SCENARIO").unwrap_or_else(|_| "live".into());
    (style, mode, scenario)
}

fn button(
    widget: &mut Box<Button>,
    ctx: &mut BuildContext,
    members: &Members,
    id: &'static str,
    label: &'static str,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    let input = members.clone();
    widget.configure(
        ctx,
        &members.theme,
        ButtonProps {
            label,
            variant: ButtonVariant::Outline,
            ..Default::default()
        },
        ButtonEvents::new(move |_| input.act(id)),
    )?;
    widget.automation_id(id);
    Ok(())
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, scenario) = profile();
        let theme = Theme::default();
        theme.set_mode(if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        });
        if style == "vega" {
            theme.style.set(Style::Vega);
        }
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.row
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(16.0));
        self.availability.flex_direction(flex_row()).gap(px(8.0));
        self.membership.flex_direction(flex_row()).gap(px(8.0));

        let members = Members {
            group: self.group.handle(),
            state: ToggleGroupState::default(),
            items: std::array::from_fn(|_| ToggleState::default()),
            last: Rc::default(),
            theme,
        };
        let selection = State::new("[]".to_owned());
        let log = selection.clone();
        self.group.configure(
            &members.theme,
            &members.state,
            ToggleGroupProps {
                accessible_name: Some("Availability"),
                variant: Some(ToggleVariant::Outline),
                spacing: 0.0,
                ..Default::default()
            },
            ToggleGroupEvents::new(move |next, _| {
                log.set(serde_json::to_string(next)?);
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.group.automation_id("group");
        if scenario == "blocked" {
            members.set_available([false; 3]);
        }
        if scenario != "empty" {
            members.populate()?;
        }

        button(&mut self.before, ctx, &members, "before", "Before")?;
        button(&mut self.after, ctx, &members, "after", "After")?;
        let availability = [
            ("disable-b", "Disable B"),
            ("enable-b", "Enable B"),
            ("toggle-group", "Group state"),
        ];
        let membership = [
            ("populate", "Populate"),
            ("clear", "Clear"),
            ("reverse", "Reverse"),
            ("remove-c", "Remove C"),
            ("move-first-last", "Move first"),
        ];
        for (row, actions) in [
            (&self.availability, availability.as_slice()),
            (&self.membership, membership.as_slice()),
        ] {
            for &(id, label) in actions {
                let members = members.clone();
                row.handle().push_with::<Button, _>(move |widget, ctx| {
                    button(widget, ctx, &members, id, label)
                })?;
            }
        }
        for (id, label) in [
            ("enable-b", "Enable B without moving focus"),
            ("disable-b", "Disable B without moving focus"),
            ("remove-c", "Remove C without moving focus"),
            (
                "move-first-last",
                "Move the first item without requesting focus",
            ),
        ] {
            let members = members.clone();
            ctx.register_command(
                self.id(),
                &Command::new(id, label, move |_| members.act(id)),
            )?;
        }
        self.selection
            .semantic_role(SemanticRole::Label)
            .semantic_value(&selection)
            .automation_id("selection");
        Ok(())
    }
}

#[app(hierarchy:window,args:())]
struct ToggleGroupAvailabilityApp {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "shadcn/ui - ToggleGroup availability".into(),
        width: 480,
        height: 210,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("toggle-group-availability").step(
            "Availability and focus",
            |ui| async move {
                let (style, mode, scenario) = profile();
                let oracle: serde_json::Value = serde_json::from_str(include_str!(
                    "../tests/fixtures/toggle-group-availability-browser.json"
                ))?;
                let report = oracle["reports"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|row| {
                        row["style"] == style && row["mode"] == mode && row["scenario"] == scenario
                    })
                    .unwrap();
                let mut identities = HashMap::new();
                ui.wait_for_id("before").visible().await?;
                ui.move_mouse((450.0, 180.0)).await?;
                for expected in report["phases"].as_array().unwrap() {
                    let phase = expected["phase"].as_str().unwrap();
                    for action in expected["actions"].as_array().unwrap() {
                        let (method, arg) = action.as_str().unwrap().split_once(':').unwrap();
                        match method {
                            "focus" => ui.find_by_id(arg).await?.focus().await?,
                            "click" => ui.find_by_id(arg).await?.click().await?,
                            "script" => ui.invoke_command(arg).await?,
                            "key" => {
                                let (mods, key) = match arg {
                                    "Control+ArrowRight" => {
                                        (ModifiersState::CONTROL, NamedKey::ArrowRight)
                                    }
                                    "Shift+Tab" => (ModifiersState::SHIFT, NamedKey::Tab),
                                    "Tab" => (ModifiersState::empty(), NamedKey::Tab),
                                    "ArrowRight" => (ModifiersState::empty(), NamedKey::ArrowRight),
                                    "Home" => (ModifiersState::empty(), NamedKey::Home),
                                    "End" => (ModifiersState::empty(), NamedKey::End),
                                    _ => panic!("Unknown key {arg}"),
                                };
                                ui.set_modifiers(mods).await?;
                                ui.press_key(Key::Named(key)).await?;
                                ui.set_modifiers(ModifiersState::empty()).await?;
                            }
                            _ => panic!("Unknown action {method}"),
                        }
                    }
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let actual_focus = snapshot
                        .nodes
                        .iter()
                        .find(|node| node.focused)
                        .and_then(|node| node.automation_id.as_deref());
                    assert_eq!(actual_focus, expected["focus"].as_str(), "{phase}: focus");
                    let group = snapshot.unique_node_by_automation_id("group").unwrap();
                    assert_eq!(group.role, SemanticRole::Group, "{phase}: role");
                    assert_eq!(
                        group.name.as_deref(),
                        expected["name"].as_str(),
                        "{phase}: name"
                    );
                    assert!(!group.focusable, "{phase}: group must delegate focus");
                    let selection = snapshot.unique_node_by_automation_id("selection").unwrap();
                    let json = serde_json::to_string(&expected["value"])?;
                    assert_eq!(
                        selection.value,
                        Some(AutomationValue::Text(json)),
                        "{phase}: selection"
                    );
                    let expected_items = expected["items"].as_array().unwrap();
                    let actual_order: Vec<_> = group
                        .children
                        .iter()
                        .filter_map(|&child| snapshot.node(child)?.automation_id.as_deref())
                        .collect();
                    let expected_order: Vec<_> = expected_items
                        .iter()
                        .map(|member| member["id"].as_str().unwrap())
                        .collect();
                    assert_eq!(actual_order, expected_order, "{phase}: order");
                    for item in expected_items {
                        let id = item["id"].as_str().unwrap();
                        let native = snapshot.unique_node_by_automation_id(id).unwrap();
                        assert_eq!(native.role, SemanticRole::Button, "{phase}: {id} role");
                        assert_eq!(
                            Some(native.disabled),
                            item["disabled"].as_bool(),
                            "{phase}: {id} disabled"
                        );
                        assert_eq!(
                            native.focusable, !native.disabled,
                            "{phase}: {id} focusable"
                        );
                        assert_eq!(
                            native.pressed,
                            item["pressed"].as_bool(),
                            "{phase}: {id} pressed"
                        );
                        assert!(
                            native.checked.is_none() && native.selected.is_none(),
                            "{phase}: {id} state kind"
                        );
                        if let Some(previous) =
                            identities.insert(item["identity"].as_u64().unwrap(), native.id)
                        {
                            assert_eq!(previous, native.id, "{phase}: {id} retained identity");
                        }
                    }
                    for (id, browser) in expected["boxes"].as_object().unwrap() {
                        let native = snapshot.unique_node_by_automation_id(id).unwrap().bounds;
                        for (axis, (native, browser)) in
                            [native.x, native.y, native.width, native.height]
                                .into_iter()
                                .zip(browser.as_array().unwrap())
                                .enumerate()
                        {
                            let browser = browser.as_f64().unwrap();
                            assert!(
                                (f64::from(native) - browser).abs() <= 1.0,
                                "{phase}: {id}[{axis}] native {native}, browser {browser}"
                            );
                        }
                    }
                    if matches!(
                        phase,
                        "skip-disabled"
                            | "restore-entry"
                            | "resume-tab-forward"
                            | "resume-tab-reverse"
                            | "tab-after-remove-forward"
                            | "tab-after-move-forward"
                            | "enter-enabled"
                            | "skip-empty"
                            | "retained-index-entry"
                    ) {
                        ui.screenshot_full().await?.save(format!(
                            "artifacts/native-toggle-group-availability-{style}-{mode}-{phase}.png"
                        ))?;
                    }
                }
                Ok(())
            },
        ),
    );
    AppRunner::new(ToggleGroupAvailabilityApp { window }).run(())
}
