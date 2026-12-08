//! Windows file input and form acceptance. The chooser is the OS's real Open dialog.
use gfx_ui_shadcn::{
    button::{Button, ButtonFormProps, ButtonProps, ButtonType, ButtonVariant},
    form::{FieldProps, Form, FormEvents},
    gfx_ui::{
        Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::Rect,
        input::{Key, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationValue,
        text::TextWeight,
        var::State,
    },
    input::{FileInput, FileInputProps, FileInputState, OpenFileOptions},
    label::{Label, LabelProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

const TITLE: &str = "shadcn/ui - File Input fixture";
const DIALOG: &str = "shadcn/ui - Select fixture files";
const OUTPUT: &str = "artifacts/input-desktop";

fn profile() -> (Style, Mode, bool) {
    let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
        Style::Vega
    } else {
        Style::Nova
    };
    let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
        Mode::Dark
    } else {
        Mode::Light
    };
    (style, mode, std::env::var_os("SHADCN_MULTIPLE").is_some())
}

#[component(hierarchy:root {form {label picture disabled actions {submit reset}}})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    form: Form,
    #[child]
    label: Label,
    #[child]
    picture: FileInput,
    #[child]
    disabled: FileInput,
    #[child]
    actions: Rect,
    #[child]
    submit: Button,
    #[child]
    reset: Button,
}

impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (style, mode, multiple) = profile();
        let theme = Theme::new(mode, style);
        if std::env::var_os("SHADCN_CAPTURE").is_some() {
            theme.motion.set(MotionPolicy::Instant);
        }
        let readout = State::new(String::new());
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .color(theme.tokens.get_val().background)
            .automation_id("fixture")
            .semantic_value(&readout);
        self.form
            .width(px(320.0))
            .gap(px(12.0))
            .flex_direction(flex_column());
        self.label.configure(
            ctx,
            &theme,
            LabelProps {
                text: "Picture",
                target: Some(self.picture.id()),
                ..Default::default()
            },
        )?;
        self.label.height(px(20.0)).automation_id("picture-label");
        self.label
            .text
            .font_size(16.0)
            .line_height(20.0)
            .weight(TextWeight::NORMAL);

        let picture = FileInputState::default();
        picture.required.set(!multiple);
        let changes = Rc::new(Cell::new(0));
        let handle = changes.clone();
        self.picture.configure(
            ctx,
            &theme,
            &picture,
            FileInputProps {
                dialog: OpenFileOptions {
                    title: Some(DIALOG),
                    multiple,
                    extensions: &[".png", ".jpg"],
                },
                ..Default::default()
            },
            Some(Rc::new(move |_| {
                handle.set(handle.get() + 1);
                Ok(())
            })),
        )?;
        self.picture.automation_id("picture");
        let disabled = FileInputState::default();
        disabled.disabled.set(true);
        self.disabled.configure(
            ctx,
            &theme,
            &disabled,
            FileInputProps {
                accessible_name: "Unavailable picture",
                ..Default::default()
            },
            None,
        )?;
        self.disabled.automation_id("disabled");

        self.actions.flex_direction(flex_row()).gap(px(8.0));
        for (button, label, action, id) in [
            (&mut self.submit, "Submit", ButtonType::Submit, "submit"),
            (&mut self.reset, "Reset", ButtonType::Reset, "reset"),
        ] {
            button.configure(
                ctx,
                &theme,
                ButtonProps {
                    label,
                    variant: ButtonVariant::Outline,
                    form: ButtonFormProps {
                        button_type: action,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                Default::default(),
            )?;
            button.automation_id(id);
        }
        let submits = Rc::new(Cell::new(0));
        let handle = submits.clone();
        let submitted = picture.clone();
        self.form.configure(
            ctx,
            Default::default(),
            FormEvents {
                on_submit: Some(Rc::new(move |data, event| {
                    let files = submitted.files();
                    anyhow::ensure!(
                        event.field_values().get::<Vec<PathBuf>>("picture") == Some(&files),
                        "Form submission lost the selected native paths"
                    );
                    let entries = data.get_all("picture");
                    let matches = if files.is_empty() {
                        entries.eq([""])
                    } else {
                        entries.eq(files
                            .iter()
                            .map(|path| path.file_name().unwrap().to_str().unwrap()))
                    };
                    anyhow::ensure!(matches, "Form entries lost a filename");
                    handle.set(handle.get() + 1);
                    Ok(())
                })),
                ..Default::default()
            },
        )?;
        let form = self.form.context();
        form.bind(
            ctx,
            self.picture.as_ref(),
            FieldProps {
                name: Some("picture"),
            },
        )?;
        form.bind(
            ctx,
            self.disabled.as_ref(),
            FieldProps {
                name: Some("disabled"),
            },
        )?;
        let focus = [
            (self.picture.id(), "picture"),
            (self.submit.id(), "Submit"),
            (self.reset.id(), "Reset"),
        ];
        let ids = [self.picture.id(), self.disabled.id()];
        self.root.register_command(ctx, &Command::new("fixture.read", "Read file input fixture", move |event| {
            let bounds = ids.map(|id| -> anyhow::Result<_> {
                let (x, y) = event.global_pos(id).ok_or_else(|| anyhow::anyhow!("Missing file input position"))?;
                let (w, h) = event.size(id)?;
                Ok([x, y, w, h])
            });
            let [main, unavailable] = bounds;
            let active = event.focused_element().and_then(|current| {
                focus.iter().find_map(|&(id, caption)| (current == id).then_some(caption))
            });
            let ctx = event.build_context()?;
            let files = picture.files();
            readout.set(json!({
                "files": files.iter().map(|path| path.file_name().unwrap().to_string_lossy()).collect::<Vec<_>>(),
                "entries": form.data(&ctx)?.entries, "missing": !form.check_validity(&ctx)?,
                "focus": active, "changes": changes.get(), "submits": submits.get(),
                "bounds": main?, "disabled_bounds": unavailable?,
            }).to_string());
            Ok(())
        }))?;
        Ok(())
    }
}

async fn measure(
    ui: &UiAutomation,
    prefix: &str,
    name: &str,
    picture: bool,
    states: &mut Vec<Value>,
) -> anyhow::Result<()> {
    ui.wait_until_idle(Duration::from_secs(5)).await?;
    ui.invoke_command("fixture.read").await?;
    let snapshot = ui.semantics_snapshot().await?;
    let control = snapshot
        .unique_node_by_automation_id("picture")
        .ok_or_else(|| anyhow::anyhow!("Missing file input"))?;
    let Some(AutomationValue::Text(report)) = snapshot
        .unique_node_by_automation_id("fixture")
        .and_then(|node| node.value.as_ref())
    else {
        anyhow::bail!("Missing file input fixture data");
    };
    let mut state: Value = serde_json::from_str(report)?;
    state["name"] = json!(name);
    let label = snapshot
        .unique_node_by_automation_id("picture-label")
        .ok_or_else(|| anyhow::anyhow!("Missing associated file label"))?;
    anyhow::ensure!(
        control.labelled_by == [label.id],
        "The file input lost its label relationship"
    );
    state["accessible"] = json!({
        "name": label.name,
        "role": format!("{:?}", control.role),
        "focused": control.focused,
        "value": control.value.as_ref().and_then(|value| match value {
            AutomationValue::Text(text) => Some(text), _ => None,
        }),
    });
    states.push(state);
    if picture {
        ui.screenshot_full()
            .await?
            .save(format!("{OUTPUT}/{prefix}-{name}.png"))?;
    }
    Ok(())
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, multiple) = profile();
    let prefix = format!("native-file-input-{style:?}-{mode:?}-{multiple}").to_lowercase();
    ui.wait_for_id("picture").visible().await?;
    let mut states = Vec::new();
    measure(&ui, &prefix, "empty", true, &mut states).await?;
    if multiple {
        ui.find_by_id("picture-label").await?.click().await?;
    } else {
        ui.find_by_id("submit").await?.click().await?;
        measure(&ui, &prefix, "invalid-submit", false, &mut states).await?;
        ui.press_key(Key::Named(NamedKey::Space)).await?;
    }
    measure(&ui, &prefix, "selected", true, &mut states).await?;
    ui.press_key(Key::Named(NamedKey::Enter)).await?;
    measure(&ui, &prefix, "cancelled", false, &mut states).await?;
    ui.press_key(Key::Named(NamedKey::Tab)).await?;
    measure(&ui, &prefix, "tab", false, &mut states).await?;
    ui.find_by_id("submit").await?.click().await?;
    measure(&ui, &prefix, "submit", false, &mut states).await?;
    ui.find_by_id("reset").await?.click().await?;
    measure(&ui, &prefix, "reset", false, &mut states).await?;
    std::fs::write(
        format!("{OUTPUT}/{prefix}.json"),
        serde_json::to_string_pretty(&states)? + "\n",
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: TITLE.into(),
        width: 600,
        height: 240,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        std::fs::create_dir_all(OUTPUT)?;
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("native-file-input")
                .step("Pick and cancel in Windows", capture),
        );
    }
    AppRunner::new(Demo { window }).run(())
}
