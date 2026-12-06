//! Compare actual label-triggered popup transactions against the pinned Chromium fixtures.
use gfx_ui_shadcn::{
    attachment::*,
    button::ButtonProps,
    combobox::*,
    dialog::*,
    gfx_ui::{
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        errors::Result,
        ids::ElementId,
        input::{Key, MouseButton, NamedKey},
        layout::StyleExt,
        macros::{app, component},
        motion::MotionPolicy,
        prelude::*,
        semantics::{AutomationSnapshot, AutomationValue, SemanticValue},
        var::State,
    },
    label::{Label, LabelProps},
    navigation_menu::*,
    prose::{TextLink, TextLinkEvents, TextLinkProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, time::Duration};

type Counts = State<BTreeMap<&'static str, u32>>;

fn caption(
    ctx: &mut BuildContext,
    theme: &Theme,
    label: &mut Label,
    id: &str,
    target: ElementId,
) -> Result<()> {
    label.configure(
        ctx,
        theme,
        LabelProps {
            text: &format!("Label for {id}"),
            target: Some(target),
            ..Default::default()
        },
    )?;
    label.automation_id(format!("{id}-label"));
    label.text.automation_id(format!("{id}-caption"));
    Ok(())
}

fn count_event(counts: &Counts, id: &'static str) {
    counts.update(|events| *events.entry(id).or_default() += 1);
}

fn observe(ctx: &mut BuildContext, widget: &mut impl Widget, id: &'static str, counts: &Counts) {
    widget.automation_id(id);
    let counts = counts.clone();
    widget.on_activated(ctx, move |_| {
        count_event(&counts, id);
        Ok(())
    });
}

#[component(hierarchy:root {title label close})]
struct DialogBody {
    #[child]
    root: Rect,
    #[child]
    title: DialogTitle,
    #[child]
    label: Label,
    #[child]
    close: DialogClose,
}

impl DialogBody {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        context: &DialogContext,
        counts: &Counts,
    ) -> Result<()> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start())
            .gap(px(8.));
        // Modal snapshots expose only this popup's subtree.
        let journal = counts.clone();
        let modal = context.clone();
        self.root
            .automation_id("transactions")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(
                    json!({
                        "clicks": &*journal.get_ref(),
                        "open": {"dialog-open": modal.is_open(), "dialog-close": modal.is_open()},
                    })
                    .to_string(),
                )
            }));
        self.title.configure_in(ctx, theme, "Details", context)?;
        self.close.configure(
            ctx,
            theme,
            context,
            DialogButtonProps {
                label: "Close dialog",
                ..Default::default()
            },
            DialogActionEvents::default(),
        )?;
        observe(ctx, self.close.as_mut(), "dialog-close", counts);
        caption(
            ctx,
            theme,
            self.label.as_mut(),
            "dialog-close",
            self.close.id(),
        )
    }
}

#[component(hierarchy:root {input list})]
struct ComboPanel {
    #[child]
    root: Rect,
    #[child]
    input: ComboboxInput,
    #[child]
    list: ComboboxList,
}

#[component(hierarchy:root {label owner input trigger})]
struct ComboCase {
    #[child]
    root: Rect,
    #[child]
    label: Label,
    #[child]
    owner: Combobox,
    #[child]
    input: ComboboxInput,
    #[child]
    trigger: ComboboxTrigger,
}

impl ComboCase {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        id: &'static str,
        popup_input: bool,
        counts: &Counts,
    ) -> Result<ComboboxState> {
        self.root
            .flex_direction(flex_column())
            .align_items(align_start());
        let state = ComboboxState::new(None::<String>);
        self.owner
            .configure(ctx, &state, ComboboxEvents::default(), None, None)?;
        let context = self.owner.context();
        let input_props = ComboboxInputProps {
            accessible_name: "Filter",
            placeholder: "Filter",
            show_trigger: false,
            ..Default::default()
        };
        if popup_input {
            self.input.visible(false);
            self.input.semantics_handle().set_excluded(true);
        } else {
            self.input.configure(ctx, theme, &context, input_props)?;
            self.input.width(px(220.));
            self.input.editor_mut().automation_id("combobox-input");
        }
        self.trigger.configure_value(
            ctx,
            theme,
            &context,
            ComboboxTriggerProps::default(),
            if popup_input {
                "Choose in popup"
            } else {
                "Choose"
            },
        )?;
        self.trigger.height(px(28.)).gap(px(4.));
        observe(ctx, self.trigger.as_mut(), id, counts);
        caption(ctx, theme, self.label.as_mut(), id, self.trigger.id())?;
        let item_theme = theme.clone();
        self.owner.set_content::<ComboPanel, _>(
            ctx,
            theme,
            Default::default(),
            move |popup, ctx, context| {
                let body = popup.body_mut();
                body.root.flex_direction(flex_column());
                if popup_input {
                    body.input
                        .configure(ctx, &item_theme, context, input_props)?;
                    body.input
                        .editor_mut()
                        .automation_id("combobox-popup-input");
                } else {
                    body.input.visible(false);
                    body.input.semantics_handle().set_excluded(true);
                }
                body.list.configure(ctx, &item_theme, context)?;
                for name in ["One", "Two"] {
                    let theme = item_theme.clone();
                    let context = context.clone();
                    body.list
                        .body_mut()
                        .handle()
                        .push_with::<ComboboxItem, _>(move |item, ctx| {
                            item.configure(
                                ctx,
                                &theme,
                                &context,
                                ComboboxItemProps::new(name.to_owned(), name),
                            )?;
                            Ok(())
                        })
                        .map_err(anyhow::Error::from)?;
                }
                Ok(())
            },
        )?;
        Ok(state)
    }
}

type Menu = NavigationMenu<usize, NavigationMenuList<NavigationMenuItem<NavigationMenuTrigger>>>;

#[component(hierarchy:root {
    dialog_caption opener dialog
    generic_caption generic generic_dialog
    combo popup_combo
    nav_caption menu
    attachment_caption attachment {file_title file_trigger}
    link_caption link
})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    dialog_caption: Label,
    #[child]
    opener: DialogTrigger,
    #[child]
    dialog: Dialog,
    #[child]
    generic_caption: Label,
    #[child]
    generic: DialogTrigger<gfx_ui_shadcn::button::Button>,
    #[child]
    generic_dialog: Dialog,
    #[child]
    combo: ComboCase,
    #[child]
    popup_combo: ComboCase,
    #[child]
    nav_caption: Label,
    #[child]
    menu: Menu,
    #[child]
    attachment_caption: Label,
    #[child]
    attachment: Attachment,
    #[child]
    file_title: AttachmentTitle,
    #[child]
    file_trigger: AttachmentTrigger,
    #[child]
    link_caption: Label,
    #[child]
    link: TextLink,
    #[default(State::new(BTreeMap::new()))]
    counts: Counts,
}

impl WidgetInit for Scene {
    type Args<'a> = Theme;
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, theme: Theme) -> anyhow::Result<()> {
        theme.motion.set(MotionPolicy::Instant);
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.))
            .gap(px(8.))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        theme.provide_text_style(ctx, self.id())?;

        let dialog = DialogState::new(std::env::var_os("SHADCN_LABEL_UIA_OPEN_DIALOG").is_some());
        let generic = DialogState::default();
        let props = DialogProps {
            show_close_button: false,
            ..Default::default()
        };
        let t = theme.clone();
        let counts = self.counts.clone();
        self.dialog.configure::<DialogBody, _>(
            ctx,
            &theme,
            &dialog,
            props.clone(),
            DialogEvents::default(),
            move |body, ctx, context| body.configure(ctx, &t, context, &counts),
        )?;
        self.opener.configure(
            ctx,
            &theme,
            &self.dialog.context(),
            DialogButtonProps {
                label: "Open dialog",
                ..Default::default()
            },
            None,
            DialogActionEvents::default(),
        )?;
        observe(ctx, self.opener.as_mut(), "dialog-open", &self.counts);
        caption(
            ctx,
            &theme,
            self.dialog_caption.as_mut(),
            "dialog-open",
            self.opener.id(),
        )?;
        let t = theme.clone();
        let counts = self.counts.clone();
        self.generic_dialog.configure::<DialogBody, _>(
            ctx,
            &theme,
            &generic,
            props,
            DialogEvents::default(),
            move |body, ctx, context| body.configure(ctx, &t, context, &counts),
        )?;
        self.generic.configure(
            ctx,
            &theme,
            &self.generic_dialog.context(),
            ButtonProps {
                label: "Generic dialog",
                native_button: false,
                ..Default::default()
            },
            None,
            DialogActionEvents::default(),
        )?;
        observe(ctx, self.generic.as_mut(), "dialog-generic", &self.counts);
        caption(
            ctx,
            &theme,
            self.generic_caption.as_mut(),
            "dialog-generic",
            self.generic.id(),
        )?;

        let combo = self
            .combo
            .configure(ctx, &theme, "combobox", false, &self.counts)?;
        let popup_combo =
            self.popup_combo
                .configure(ctx, &theme, "combobox-popup", true, &self.counts)?;

        let menu = NavigationMenuState::<usize>::default();
        self.menu.configure(
            ctx,
            &theme,
            &menu,
            NavigationMenuProps {
                delay: Duration::ZERO,
                ..Default::default()
            },
            NavigationMenuEvents::default(),
        )?;
        let menu_context = self.menu.context();
        let item = self.menu.body_mut().body_mut();
        let item_context = item.context(ctx, &menu_context, 1)?;
        let trigger = item.body_mut();
        trigger.configure(
            ctx,
            &theme,
            &item_context,
            NavigationMenuTriggerProps::new(""),
        )?;
        trigger.label(&theme, "Navigate");
        observe(ctx, trigger.as_mut(), "navigation", &self.counts);
        caption(
            ctx,
            &theme,
            self.nav_caption.as_mut(),
            "navigation",
            trigger.id(),
        )?;
        self.menu
            .positioner_mut()
            .surface_mut()
            .automation_id("navigation-popup");
        self.menu.positioner_mut().mount_content::<_, Text, _>(
            ctx,
            &theme,
            &item_context,
            false,
            |panel, _, _| {
                panel.root.width(px(160.));
                panel.body_mut().text("Destination".to_owned());
                Ok(())
            },
        )?;

        self.attachment
            .configure(ctx, &theme, AttachmentProps::default())?;
        self.attachment.width(px(180.));
        self.file_title.configure(ctx, &theme)?;
        self.file_title
            .root
            .handle()
            .push_with::<Text, _>(|text, _| {
                text.text("File".to_owned());
                Ok(())
            })?;
        self.file_trigger
            .configure(ctx, AttachmentTriggerProps::default(), Default::default())?;
        observe(ctx, self.file_trigger.as_mut(), "attachment", &self.counts);
        caption(
            ctx,
            &theme,
            self.attachment_caption.as_mut(),
            "attachment",
            self.file_trigger.id(),
        )?;

        let counts = self.counts.clone();
        self.link.configure(
            ctx,
            &theme,
            None,
            TextLinkProps {
                label: "Anchor",
                href: Some("#end"),
                ..Default::default()
            },
            TextLinkEvents::new(move |_, _| {
                count_event(&counts, "anchor");
                Ok(())
            }),
        )?;
        self.link.automation_id("anchor");
        caption(
            ctx,
            &theme,
            self.link_caption.as_mut(),
            "anchor",
            self.link.id(),
        )?;

        let counts = self.counts.clone();
        self.root
            .automation_id("transactions")
            .semantic_value(SemanticValue::computed(move || {
                AutomationValue::Text(
                    json!({
                        "clicks":&*counts.get_ref(),
                        "open":{
                            "dialog-open":dialog.open.get_val(),
                            "dialog-close":dialog.open.get_val(),
                            "dialog-generic":generic.open.get_val(),
                            "combobox":combo.open.get_val(),
                            "combobox-popup":popup_combo.open.get_val(),
                            "navigation":menu.value.get_ref().is_some()
                        }
                    })
                    .to_string(),
                )
            }));
        Ok(())
    }
}

fn appearance() -> (String, String, Theme) {
    let style = std::env::var("SHADCN_STYLE").unwrap_or_else(|_| "nova".into());
    let mode = std::env::var("SHADCN_MODE").unwrap_or_else(|_| "light".into());
    let theme = Theme::new(
        if mode == "dark" {
            Mode::Dark
        } else {
            Mode::Light
        },
        if style == "vega" {
            Style::Vega
        } else {
            Style::Nova
        },
    );
    (style, mode, theme)
}

fn transactions(snapshot: &AutomationSnapshot) -> anyhow::Result<Value> {
    let root = snapshot
        .unique_node_by_automation_id("transactions")
        .ok_or_else(|| anyhow::anyhow!("Missing transaction journal"))?;
    let Some(AutomationValue::Text(raw)) = &root.value else {
        anyhow::bail!("Expected a transaction journal");
    };
    Ok(serde_json::from_str(raw)?)
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let (style, mode, _) = appearance();
    let reference = std::fs::read("tests/fixtures/label-popups-browser.json")?;
    let oracle: Value = serde_json::from_slice(&reference)?;
    let profile = oracle["reports"]
        .as_array()
        .unwrap()
        .iter()
        .find(|profile| profile["style"] == style && profile["mode"] == mode)
        .ok_or_else(|| anyhow::anyhow!("Missing Chromium profile"))?;
    let mut phases = Vec::new();
    let mut differences = Vec::new();
    ui.wait_until_idle(Duration::from_secs(4)).await?;
    ui.screenshot_full()
        .await?
        .save(format!("artifacts/native-label-popups-{style}-{mode}.png"))?;
    for phase in profile["phases"].as_array().unwrap() {
        let id = phase["id"].as_str().unwrap();
        let before = ui.semantics_snapshot().await?;
        let owner = before.unique_node_by_automation_id(id).unwrap();
        let label_id = format!("{id}-label");
        let label = before.unique_node_by_automation_id(&label_id).unwrap();
        let target = if phase["direct"] == true {
            id.to_owned()
        } else {
            format!("{id}-caption")
        };
        let bounds = ui.find_by_id(target).await?.snapshot().await?.bounds;
        ui.click(bounds.center().unwrap(), MouseButton::Left)
            .await?;
        ui.wait_until_idle(Duration::from_secs(4)).await?;
        let after = ui.semantics_snapshot().await?;
        let old = transactions(&before)?;
        let current = transactions(&after)?;
        let focus = after
            .nodes
            .iter()
            .find(|node| node.focused)
            .and_then(|node| node.automation_id.as_deref());
        let actual = json!({
            "id":id,"direct":phase["direct"],
            "name_relation":owner.labelled_by.contains(&label.id),
            "clicks":current["clicks"][id].as_u64().unwrap_or(0) - old["clicks"][id].as_u64().unwrap_or(0),
            "open":current["open"][id],
            "focus":focus,
        });
        let expected = json!({
            "id":id,"direct":phase["direct"],"name_relation":phase["native"],"clicks":phase["clicks"],"open":phase["open"],"focus":phase["focus"],
        });
        if actual != expected {
            differences.push(json!({"actual":actual,"expected":expected}));
        }
        phases.push(actual);
        if matches!(id, "combobox" | "combobox-popup" | "navigation") {
            if id == "navigation" {
                ui.wait_for_id("navigation-popup").visible().await?;
            }
            ui.press_key(Key::Named(NamedKey::Escape)).await?;
            ui.wait_until_idle(Duration::from_secs(4)).await?;
            let closed = transactions(&ui.semantics_snapshot().await?)?;
            anyhow::ensure!(closed["open"][id] == false, "{id} stayed open after Escape");
        }
    }
    std::fs::write(
        format!("artifacts/native-label-popups-{style}-{mode}.json"),
        serde_json::to_string_pretty(&json!({
            "style":style,"mode":mode,"phases":phases,"reference_sha256":format!("{:x}",Sha256::digest(&reference))
        }))?,
    )?;
    anyhow::ensure!(differences.is_empty(), "{differences:#?}");
    Ok(())
}

#[app(hierarchy:window,args:Theme)]
struct Demo {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let (_, _, theme) = appearance();
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui - Labels and popup buttons".into(),
        width: 600,
        height: 520,
        pixel_align: true,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER]);
    if std::env::var_os("SHADCN_CAPTURE").is_some() {
        window = window.spawn_automation_test(
            1,
            AutomationScenario::new("label-popups").step("Popup label actions and focus", capture),
        );
    }
    AppRunner::new(Demo { window }).run(theme)
}
