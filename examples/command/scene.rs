use super::Case;
use gfx_ui_shadcn::{
    button::{Button, ButtonProps},
    command::*,
    dialog::{DialogActionEvents, DialogEvents, DialogProps, DialogState, DialogTrigger},
    gfx_ui::{
        Command as WindowCommand,
        build::{BuildContext, Widget},
        elements::{DynChildrenHandle, Rect},
        ids::ElementId,
        layout::StyleExt,
        macros::component,
        prelude::*,
        var::StateCell,
    },
    input::InputProps,
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    scroll_area::ScrollAreaContext,
    theme::Theme,
};
use serde_json::{Value, json};
use std::{cell::RefCell, rc::Rc, sync::Mutex};

pub static READING: Mutex<Option<Value>> = Mutex::new(None);
static EVENTS: Mutex<Vec<Value>> = Mutex::new(Vec::new());

#[derive(Clone)]
struct Settings {
    state: CommandState,
    disabled: StateCell<bool>,
    policy: StateCell<bool>,
    include_input: StateCell<bool>,
    controlled: bool,
    scroll: bool,
    direction: LayoutDirection,
    reading: Rc<RefCell<Option<ScrollAreaContext>>>,
}
impl Settings {
    fn new(case: &Case) -> Self {
        let state = CommandState::default();
        state.loop_navigation.set(true);
        let controlled = case.kind == "policy";
        if controlled {
            state.value.set(Some("profile".into()));
        }
        Self {
            state,
            controlled,
            scroll: case.kind == "scroll",
            direction: case.direction,
            disabled: StateCell::new(true),
            policy: StateCell::new(false),
            include_input: StateCell::new(true),
            reading: Rc::default(),
        }
    }
}

#[component(hierarchy:root {inline {palette} trigger dialog})]
pub struct Scene {
    #[child]
    root: LayoutDirectionProvider<Rect>,
    #[child]
    inline: Rect,
    #[child]
    palette: Command,
    #[child]
    trigger: DialogTrigger<Button>,
    #[child]
    dialog: CommandDialog,
}
impl Scene {
    pub fn configure(&mut self, ctx: &mut BuildContext, case: &Case) -> anyhow::Result<()> {
        let theme = case.theme();
        if case.direction == LayoutDirection::Rtl {
            self.root.configure(ctx, case.direction)?;
        }
        self.root
            .root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let settings = Settings::new(case);
        if case.kind == "dialog" {
            self.inline
                .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::None);
            let state = DialogState::new(false);
            let palette_theme = theme.clone();
            let config = settings.clone();
            let direction = case.direction;
            self.dialog.configure(
                ctx,
                &theme,
                &state,
                CommandDialogProps {
                    title: "Run a command",
                    description: "Find an action.",
                    dialog: DialogProps {
                        show_close_button: case.close(),
                        ..Default::default()
                    },
                },
                DialogEvents::default(),
                move |palette: &mut Box<Command<LayoutDirectionProvider>>, ctx, _| {
                    // A document direction also applies to its portal host. Author it
                    // inside the native modal surface, past the source layout boundary.
                    palette.body_mut().configure(ctx, direction)?;
                    let body = palette.body_mut().root.handle();
                    setup(palette, ctx, &palette_theme, &config, body)
                },
            )?;
            let context = self.dialog.context();
            self.trigger.configure(
                ctx,
                &theme,
                &context,
                ButtonProps {
                    label: "Open commands",
                    ..Default::default()
                },
                None,
                DialogActionEvents::default(),
            )?;
            self.trigger
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(20.))
                .automation_id("open");
        } else {
            self.trigger
                .display(gfx_ui_shadcn::gfx_ui::lib::taffy::Display::None);
            self.inline
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(20.))
                .width(px(400.));
            let body = self.palette.body_mut().handle();
            setup(self.palette.as_mut(), ctx, &theme, &settings, body)?;
        }
        register_read(ctx, self.root.id(), &settings)?;
        let disable = settings.disabled.clone();
        let include_input = settings.include_input.clone();
        let policy = settings.clone();
        let commands = [
            WindowCommand::new("command.manual", "Use caller filtering", move |_| {
                policy.state.search.set(String::new());
                policy.policy.set(true);
                policy.state.should_filter.set(false);
                policy.state.disable_pointer_selection.set(true);
                policy.state.vim_bindings.set(false);
                Ok(())
            }),
            WindowCommand::new(
                "command.omit-input",
                "Omit the next modal editor",
                move |_| {
                    include_input.set(false);
                    Ok(())
                },
            ),
            WindowCommand::new("command.enable", "Enable Calculator", move |_| {
                disable.set(false);
                Ok(())
            }),
        ];
        for command in &commands {
            ctx.register_command(self.root.id(), command)?;
        }
        Ok(())
    }
}

fn register_read(
    ctx: &mut BuildContext,
    owner: ElementId,
    settings: &Settings,
) -> anyhow::Result<()> {
    let read = settings.reading.clone();
    let command = WindowCommand::new("command.read", "Read scroll and callbacks", move |_| {
        let scroll = read
            .borrow()
            .as_ref()
            .and_then(|scroll| scroll.snapshot().ok())
            .map(|snapshot| snapshot.offset.1);
        READING.lock().unwrap().replace(json!({
            "scroll": scroll,
            "events": &*EVENTS.lock().unwrap(),
        }));
        Ok(())
    });
    ctx.register_command(owner, &command)
}

fn setup<W: Widget + StyleExt + 'static>(
    palette: &mut Command<W>,
    ctx: &mut BuildContext,
    theme: &Theme,
    config: &Settings,
    body: DynChildrenHandle,
) -> gfx_ui_shadcn::gfx_ui::errors::Result<()> {
    palette.automation_id("command");
    if std::env::var_os("SHADCN_TEST_COMMAND_UIA").is_some() {
        use gfx_ui::semantics::{AutomationValue, SemanticValue};
        palette.semantic_value(SemanticValue::computed(|| {
            let events = EVENTS.lock().unwrap();
            AutomationValue::Text(serde_json::to_string(&*events).unwrap())
        }));
    }

    let settings = config.clone();
    palette.configure(
        ctx,
        theme,
        &config.state,
        CommandProps {
            label: "Commands",
            controlled: config.controlled,
            ..Default::default()
        },
        CommandEvents {
            on_value_change: Some(Rc::new(move |v| {
                log("select", v.unwrap_or_default());
                if !settings.policy.get_val() {
                    settings.state.value.set_if_changed(v.map(str::to_owned));
                }
                Ok(())
            })),
        },
    )?;
    register_read(ctx, palette.id(), config)?;
    let input_theme = theme.clone();
    let command = palette.context();
    let c = command.clone();
    let settings = config.clone();
    if config.include_input.get_val() {
        body.push_with::<CommandInput, _>(move |input, ctx| {
            input.automation_id("input-wrapper");
            input.group.automation_id("input-group");
            input.editor.automation_id("input");
            let controlled = settings.controlled;
            let config = settings.clone();
            input.configure(
                ctx,
                &input_theme,
                &c,
                InputProps {
                    placeholder: "Type a command...",
                    ..Default::default()
                },
                CommandInputEvents {
                    controlled,
                    on_value_change: Some(Rc::new(move |v| {
                        log("search", v);
                        if controlled && !config.policy.get_val() {
                            config.state.search.set_if_changed(v.to_owned());
                        }
                        Ok(())
                    })),
                },
            )?;
            if settings.direction == LayoutDirection::Rtl {
                let edit = input.editor.root.root.text.editing_handle();
                ctx.register_command(
                    input.editor.id(),
                    &WindowCommand::new(
                        "command.query-start",
                        "Move the query caret to start",
                        move |_| {
                            edit.selection().collapse_to_start();
                            Ok(())
                        },
                    ),
                )?;
            }
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
    }
    let theme = theme.clone();
    let settings = config.clone();
    body.push_with::<CommandList, _>(move |list, ctx| {
        list.automation_id("list");
        list.configure(ctx, &theme, &command, "")?;
        settings.reading.replace(Some(list.root.context()));
        let rows = list.body_mut().handle();
        let c = command.clone();
        rows.push_with::<CommandEmpty, _>(move |empty, ctx| {
            empty.automation_id("empty");
            empty.configure(ctx, &c, "No results found.")?;

            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        group(&rows, &command, &theme, &settings, "actions", "Actions")?;
        let c = command.clone();
        let t = theme.clone();
        let always = StateCell::new(settings.controlled);
        rows.push_with::<CommandSeparator, _>(move |separator, ctx| {
            separator.automation_id("separator");
            separator.configure(ctx, &t, &c, Some(&always))?;
            Ok(())
        })
        .map_err(anyhow::Error::from)?;
        group(&rows, &command, &theme, &settings, "settings", "Settings")?;
        item(
            &rows,
            &command,
            &theme,
            "archive-calendar".into(),
            "Calendar archive".into(),
            &["recent"],
            RowOptions::default(),
        )?;
        if settings.controlled {
            item(
                &rows,
                &command,
                &theme,
                "pinned".into(),
                "Pinned".into(),
                &[],
                RowOptions {
                    force: true,
                    ..Default::default()
                },
            )?;
        }
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

fn group(
    rows: &DynChildrenHandle,
    command: &CommandContext,
    theme: &Theme,
    config: &Settings,
    id: &'static str,
    title: &'static str,
) -> anyhow::Result<()> {
    let c = command.clone();
    let t = theme.clone();
    let config = config.clone();
    rows.push_with::<CommandGroup, _>(move |group, ctx| {
        group.automation_id(id);
        group.configure(
            ctx,
            &t,
            &c,
            CommandGroupProps {
                heading: title,
                ..Default::default()
            },
        )?;
        let rows = group.body_mut().handle();
        if id == "actions" {
            item(
                &rows,
                &c,
                &t,
                "calendar".into(),
                "Calendar".into(),
                &["date"],
                RowOptions::default(),
            )?;
            item(
                &rows,
                &c,
                &t,
                "calculator".into(),
                "Calculator".into(),
                &["sum"],
                RowOptions {
                    disabled: Some(config.disabled.clone()),
                    ..Default::default()
                },
            )?;
            item(
                &rows,
                &c,
                &t,
                "note".into(),
                "New note".into(),
                &["memo", "draft"],
                RowOptions {
                    shortcut: true,
                    ..Default::default()
                },
            )?;
        } else {
            item(
                &rows,
                &c,
                &t,
                "profile".into(),
                "Profile".into(),
                &["account"],
                RowOptions {
                    checked: true,
                    ..Default::default()
                },
            )?;
            item(
                &rows,
                &c,
                &t,
                "preferences".into(),
                "Preferences".into(),
                &["settings"],
                RowOptions::default(),
            )?;
            if config.scroll {
                for n in 0..14 {
                    item(
                        &rows,
                        &c,
                        &t,
                        format!("setting-{n}"),
                        format!("Setting {n}"),
                        &[],
                        RowOptions::default(),
                    )?;
                }
            }
        }
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}
#[derive(Default)]
struct RowOptions {
    disabled: Option<StateCell<bool>>,
    force: bool,
    checked: bool,
    shortcut: bool,
}
fn item(
    rows: &DynChildrenHandle,
    c: &CommandContext,
    theme: &Theme,
    id: String,
    label: String,
    keywords: &'static [&'static str],
    options: RowOptions,
) -> anyhow::Result<()> {
    let t = theme.clone();
    let c = c.clone();
    rows.push_with::<CommandItem, _>(move |item, ctx| {
        item.automation_id(id.clone());
        item.configure(
            ctx,
            &t,
            &c,
            CommandItemProps {
                value: Some(&id),
                label: &label,
                keywords,
                disabled: options.disabled.as_ref(),
                force_mount: options.force.then(|| StateCell::new(true)).as_ref(),
                checked: options.checked.then(|| StateCell::new(true)).as_ref(),
                on_select: Some(Rc::new(|v| {
                    log("run", v);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        if options.shortcut {
            let c = c.clone();
            let t = t.clone();
            item.body_mut()
                .handle()
                .push_with::<CommandShortcut, _>(move |shortcut, ctx| {
                    shortcut.automation_id("shortcut");
                    shortcut.configure(ctx, &t, &c, "Ctrl N")?;
                    Ok(())
                })
                .map_err(anyhow::Error::from)?;
        }
        Ok(())
    })
    .map_err(anyhow::Error::from)?;
    Ok(())
}

fn log(kind: &str, value: &str) {
    EVENTS.lock().unwrap().push(json!([kind, value]));
}
