//! Real native composition of every Field export and associated-control interaction.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{ChangeDecision, CheckableEvents},
    checkbox::{Checkbox, CheckboxProps},
    field::{
        ControlKind, DescriptionPosition, Field, FieldContent, FieldContext, FieldDescription,
        FieldError, FieldErrorState, FieldGroup, FieldGroupContext, FieldLabel, FieldLabelProps,
        FieldProps, FieldSeparator, FieldSet, FieldSetContext, FieldState, FieldTitle, GroupKind,
        LabelPlacement, LegendVariant, Orientation,
    },
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        text::TextWeight,
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps},
    label::LabelLink,
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[component(hierarchy:root {label input description error})]
struct Email {
    #[child]
    root: Field,
    #[child]
    label: FieldLabel,
    #[child]
    input: Input,
    #[child]
    description: FieldDescription,
    #[child]
    error: FieldError,
}
impl Email {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &FieldSetContext,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let state = FieldState::default();
        state.invalid.set(true);
        self.root.configure(
            theme,
            &state,
            FieldProps {
                fieldset: Some(parent),
                ..Default::default()
            },
        );
        let scope = self.root.context().clone();
        self.input.configure(
            ctx,
            theme,
            &scope.text_state(""),
            InputProps {
                accessible_name: "Email address",
                placeholder: "name@example.com",
            },
            InputEvents::default(),
        )?;
        self.input.automation_id(format!("{prefix}-email-input"));
        self.root.style_text_control(&mut self.input.root);
        self.label.configure(
            ctx,
            theme,
            &scope,
            FieldLabelProps {
                text: "Email address",
                target: Some(self.input.id()),
                ..Default::default()
            },
        )?;
        self.label.automation_id(format!("{prefix}-email-label"));
        self.label
            .link()
            .connect_text_input(ctx, &mut *self.input)?;
        self.description.configure(
            theme,
            "Used for important account updates.",
            DescriptionPosition::BeforeFinalSibling,
        );
        self.error.configure(
            ctx,
            theme,
            &FieldErrorState::new(vec![Some("Enter a valid email address.".into())]),
        )?;
        self.input
            .semantic_described_by([self.description.id(), self.error.id()])
            .semantic_error_message(self.error.id());
        Ok(())
    }
}
#[component(hierarchy:root {label description})]
struct Copy {
    #[child]
    root: FieldContent,
    #[child]
    label: FieldLabel,
    #[child]
    description: FieldDescription,
}
#[component(hierarchy:root {checkbox copy})]
struct Notification {
    #[child]
    root: Field,
    #[child]
    checkbox: Checkbox,
    #[child]
    copy: Copy,
}
impl Notification {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &FieldSetContext,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.configure(
            theme,
            &FieldState::default(),
            FieldProps {
                orientation: Orientation::Horizontal,
                has_content: true,
                fieldset: Some(parent),
                ..Default::default()
            },
        );
        let scope = self.root.context().clone();
        let state = scope.checkable_state(false);
        self.checkbox.configure(
            ctx,
            theme,
            &state,
            CheckboxProps {
                accessible_name: "Product updates",
                ..Default::default()
            },
            CheckableEvents::new(|_, e| {
                anyhow::ensure!(
                    e.scene.is_focused(e.event.id),
                    "associated activation preceded focus"
                );
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.checkbox
            .automation_id(format!("{prefix}-notification"));
        self.root
            .style_control(&mut *self.checkbox, ControlKind::Checkbox);
        self.copy.root.configure(theme);
        self.copy.label.configure(
            ctx,
            theme,
            &scope,
            FieldLabelProps {
                text: "Product updates",
                target: Some(self.checkbox.id()),
                placement: LabelPlacement::Content,
                ..Default::default()
            },
        )?;
        self.copy
            .label
            .automation_id(format!("{prefix}-notification-label"));
        self.copy.label.link().connect(ctx, &mut *self.checkbox)?;
        self.copy.description.configure(
            theme,
            "Receive occasional product news.",
            DescriptionPosition::Normal,
        );
        Ok(())
    }
}
#[component(hierarchy:root {label input})]
struct Timezone {
    #[child]
    root: Field,
    #[child]
    label: FieldLabel,
    #[child]
    input: Input,
}
impl Timezone {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &FieldSetContext,
        group: &FieldGroupContext,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.configure(
            theme,
            &FieldState::default(),
            FieldProps {
                orientation: Orientation::Responsive,
                fieldset: Some(parent),
                group: Some(group),
                ..Default::default()
            },
        );
        let scope = self.root.context().clone();
        self.input.configure(
            ctx,
            theme,
            &scope.text_state("UTC"),
            InputProps {
                accessible_name: "Timezone",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.root.style_text_control(&mut self.input.root);
        self.input
            .width(px(260.0))
            .flex_shrink(0.0)
            .automation_id(format!("{prefix}-timezone"));
        self.root
            .automation_id(format!("{prefix}-responsive-field"));
        self.label.configure(
            ctx,
            theme,
            &scope,
            FieldLabelProps {
                text: "Timezone",
                target: Some(self.input.id()),
                ..Default::default()
            },
        )?;
        self.label.automation_id(format!("{prefix}-timezone-label"));
        self.label
            .link()
            .connect_text_input(ctx, &mut *self.input)?;
        Ok(())
    }
}
#[component(hierarchy:root {title description})]
struct SecurityCopy {
    #[child]
    root: FieldContent,
    #[child]
    title: FieldTitle,
    #[child]
    description: FieldDescription,
}
#[component(hierarchy:root {checkbox copy})]
struct Security {
    #[child]
    root: Field,
    #[child]
    checkbox: Checkbox,
    #[child]
    copy: SecurityCopy,
}
impl Security {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &FieldSetContext,
        checked: StateCell<bool>,
        link: LabelLink,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.configure(
            theme,
            &FieldState::default(),
            FieldProps {
                orientation: Orientation::Horizontal,
                has_content: true,
                fieldset: Some(parent),
                inside_label: true,
                ..Default::default()
            },
        );
        let scope = self.root.context().clone();
        let mut state = scope.checkable_state(true);
        state.checked = checked;
        self.checkbox.configure(
            ctx,
            theme,
            &state,
            CheckboxProps {
                accessible_name: "Security alerts",
                field_label_focus: Some(link.focus_visible()),
                ..Default::default()
            },
            CheckableEvents::new(|_, e| {
                anyhow::ensure!(
                    e.scene.is_focused(e.event.id),
                    "wrapped label activation preceded focus"
                );
                Ok(ChangeDecision::Accept)
            }),
        )?;
        self.checkbox.automation_id(format!("{prefix}-security"));
        self.root
            .style_control(&mut *self.checkbox, ControlKind::Checkbox);
        link.connect(ctx, &mut *self.checkbox)?;
        self.copy.root.configure(theme);
        self.copy.title.configure(theme, "Security alerts", &scope);
        self.copy.description.configure(
            theme,
            "Keep account protection enabled.",
            DescriptionPosition::Normal,
        );
        Ok(())
    }
}
#[component(hierarchy:root {email notification separator timezone wrapped})]
struct SettingsGroup {
    #[child]
    root: FieldGroup,
    #[child]
    email: Email,
    #[child]
    notification: Notification,
    #[child]
    separator: FieldSeparator,
    #[child]
    timezone: Timezone,
    #[child]
    wrapped: FieldLabel,
}
impl SettingsGroup {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        parent: &FieldSetContext,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root.configure(ctx, theme, GroupKind::Default, false)?;
        self.root.automation_id(format!("{prefix}-group"));
        self.email.configure(ctx, theme, parent, prefix)?;
        self.notification.configure(ctx, theme, parent, prefix)?;
        self.separator.configure(theme, "Or continue with", false);
        self.timezone
            .configure(ctx, theme, parent, self.root.context(), prefix)?;
        let checked = StateCell::new(true);
        let scope = FieldContext {
            disabled: parent.disabled.clone(),
            ..Default::default()
        };
        self.wrapped.configure(
            ctx,
            theme,
            &scope,
            FieldLabelProps {
                accessible_name: Some("Security alerts"),
                placement: LabelPlacement::WrappedField,
                checked: Some(&checked),
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.wrapped
            .automation_id(format!("{prefix}-wrapped-label"));
        let link = self.wrapped.link();
        let handle = self.wrapped.content.handle();
        self.root.register_command(
            ctx,
            &gfx_ui::Command::new(
                format!("{prefix}.remove_wrapped"),
                "Remove wrapped control",
                move |_| {
                    handle.clear()?;
                    Ok(())
                },
            ),
        )?;
        let focus = link.focus_visible().clone();
        self.root.register_command(
            ctx,
            &gfx_ui::Command::new(
                format!("{prefix}.verify_focused"),
                "Verify associated focus",
                move |_| {
                    anyhow::ensure!(
                        focus.get_val(),
                        "label did not observe native keyboard focus"
                    );
                    Ok(())
                },
            ),
        )?;
        let focus = link.focus_visible().clone();
        self.root.register_command(
            ctx,
            &gfx_ui::Command::new(
                format!("{prefix}.verify_retired"),
                "Verify control retirement",
                move |_| {
                    anyhow::ensure!(
                        !focus.get_val(),
                        "label retained focus after its control was removed"
                    );
                    Ok(())
                },
            ),
        )?;
        let theme = theme.clone();
        let parent = parent.clone();
        let prefix = prefix.to_owned();
        self.wrapped
            .content
            .handle()
            .push_with::<Security, _>(move |row, ctx| {
                row.configure(ctx, &theme, &parent, checked, link, &prefix)?;
                Ok(())
            })?;
        Ok(())
    }
}
#[component(hierarchy:root {heading fieldset toggle})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    fieldset: FieldSet,
    #[child]
    toggle: Button,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        theme: &Theme,
        prefix: &str,
    ) -> anyhow::Result<()> {
        self.root
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .pad(px(24.0))
            .gap(px(16.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Account settings".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(theme.tokens.get_val().foreground);
        let disabled = StateCell::new(false);
        self.fieldset
            .configure(theme, Some(&disabled), GroupKind::Default);
        self.fieldset
            .legend
            .configure(theme, "Profile", LegendVariant::Legend);
        let t = theme.clone();
        self.fieldset
            .content
            .handle()
            .push_with::<FieldDescription, _>(move |description, _| {
                description.configure(
                    &t,
                    "Choose how your account appears.",
                    DescriptionPosition::AfterLegend,
                );
                Ok(())
            })?;
        let t = theme.clone();
        let parent = self.fieldset.context().clone();
        let name = prefix.to_owned();
        self.fieldset
            .content
            .handle()
            .push_with::<SettingsGroup, _>(move |group, ctx| {
                group.configure(ctx, &t, &parent, &name)?;
                Ok(())
            })?;
        self.toggle.configure(
            ctx,
            theme,
            ButtonProps {
                label: "Toggle disabled",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                disabled.set(!disabled.get_val());
                Ok(())
            }),
        )?;
        self.toggle
            .align_self(Some(gfx_ui::lib::taffy::AlignSelf::FLEX_START))
            .automation_id(format!("{prefix}-toggle-fields"));
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Fields {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Fields {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .color(gfx_ui::Color::WHITE);
        let light = Theme::default();
        let dark = Theme::default();
        dark.set_mode(Mode::Dark);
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
struct FieldsApp {
    window: Window<Fields>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Fields".into(),
        width: 1240,
        height: 860,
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
            gfx_ui::automation::AutomationScenario::new("native-fields").step(
                "Associated labels, disabled scope and responsive resize",
                |ui| async move {
                    ui.wait_for_id("light-group").visible().await?;
                    ui.move_mouse((1.0,1.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let vega = std::env::var_os("SHADCN_VEGA").is_some();
                    let layout=ui.semantics_snapshot().await?;
                    let metrics=layout.nodes.iter().filter(|n|n.automation_id.as_deref().is_some_and(|id|id.starts_with("light-"))).map(|n|serde_json::json!({"id":n.automation_id,"x":n.bounds.x,"y":n.bounds.y,"width":n.bounds.width,"height":n.bounds.height})).collect::<Vec<_>>();
                    let metrics_name=if vega{"artifacts/native-fields-vega-metrics.json"}else{"artifacts/native-fields-metrics.json"};
                    std::fs::write(metrics_name,serde_json::to_vec_pretty(&metrics)?)?;
                    ui.screenshot_full().await?.save(if vega {
                        "artifacts/native-fields-vega.png"
                    } else {
                        "artifacts/native-fields.png"
                    })?;
                    ui.find_by_id("light-email-label").await?.click().await?;
                    ui.wait_for_id("light-email-input").focused(true).await?;
                    ui.find_by_id("light-notification-label")
                        .await?
                        .click()
                        .await?;
                    ui.wait_for_id("light-notification").checked(true).await?;
                    ui.find_by_id("light-wrapped-label").await?.click().await?;
                    ui.wait_for_id("light-security").checked(false).await?;
                    // A click on the nested control must toggle once, independently of its label.
                    ui.find_by_id("light-security").await?.click().await?;
                    ui.wait_for_id("light-security").checked(true).await?;
                    ui.find_by_id("light-security").await?.click().await?;
                    ui.wait_for_id("light-security").checked(false).await?;
                    ui.find_by_id("light-toggle-fields").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let input = snapshot
                        .unique_node_by_automation_id("light-email-input")
                        .unwrap();
                    assert!(input.disabled && !input.focusable && !input.value_settable);
                    assert!(
                        !snapshot
                            .unique_node_by_automation_id("dark-email-input")
                            .unwrap()
                            .disabled
                    );
                    if !vega {
                        ui.screenshot_full()
                            .await?
                            .save("artifacts/native-fields-disabled.png")?;
                    }
                    ui.find_by_id("light-toggle-fields").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let wide = ui
                        .find_by_id("light-responsive-field")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    let id = ui.find_by_id("light-timezone").await?.snapshot().await?.id;
                    ui.resize_logical(960, 860).await?;
                    // Neutral stills must not depend on the preceding click's hover position.
                    ui.move_mouse((1.0,1.0)).await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let narrow = ui
                        .find_by_id("light-responsive-field")
                        .await?
                        .snapshot()
                        .await?
                        .bounds;
                    assert!(
                        narrow.height > wide.height + 10.0,
                        "responsive field failed to reflow: {wide:?} {narrow:?}"
                    );
                    assert_eq!(
                        ui.find_by_id("light-timezone").await?.snapshot().await?.id,
                        id
                    );
                    if !vega {
                        ui.screenshot_full()
                            .await?
                            .save("artifacts/native-fields-narrow.png")?;
                    }
                    ui.find_by_id("light-security").await?.focus().await?;
                    ui.invoke_command("light.verify_focused").await?;
                    ui.invoke_command("light.remove_wrapped").await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    ui.find_by_id("light-timezone").await?.focus().await?;
                    ui.invoke_command("light.verify_retired").await?;
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(FieldsApp { window }).run(())
}
