//! Native label acceptance: explicit targets, implicit first control and disabled selectors.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    checkable::{CheckableEvents, CheckableState},
    checkbox::{Checkbox, CheckboxProps},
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
    label::{Label, LabelProps},
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[component(hierarchy:root {heading email {email_label input} row {checkbox checkbox_label} wrapped peer_row {peer peer_label} disabled_label caption toggle})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    email: Rect,
    #[child]
    email_label: Label,
    #[child]
    input: Input,
    #[child]
    row: Rect,
    #[child]
    checkbox: Checkbox,
    #[child]
    checkbox_label: Label,
    #[child]
    wrapped: Label,
    #[child]
    peer_row: Rect,
    #[child]
    peer: Input,
    #[child]
    peer_label: Label,
    #[child]
    disabled_label: Label,
    #[child]
    caption: Label,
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
            .width(pct(50.0))
            .height(pct(100.0))
            .flex_direction(flex_column())
            .pad(px(24.0))
            .gap(px(20.0))
            .color(theme.tokens.get_val().background);
        self.heading
            .text("Native labels".to_owned())
            .family(FONT_FAMILY)
            .font_size(16.0)
            .line_height(24.0)
            .weight(TextWeight::MEDIUM)
            .color(theme.tokens.get_val().foreground);
        self.email
            .width(pct(100.0))
            .flex_direction(flex_column())
            .gap(px(8.0));
        self.input.configure(
            ctx,
            theme,
            &gfx_ui_shadcn::text_field::TextFieldState::new(""),
            InputProps {
                accessible_name: "Email",
                placeholder: "name@example.com",
            },
            InputEvents::default(),
        )?;
        self.input
            .width(pct(100.0))
            .automation_id(format!("{prefix}-input"));
        self.email_label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Email address",
                target: Some(self.input.id()),
                ..Default::default()
            },
        )?;
        self.email_label
            .automation_id(format!("{prefix}-email-label"));
        self.email_label
            .link()
            .connect_text_input(ctx, &mut *self.input)?;
        self.row
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        self.checkbox.configure(
            ctx,
            theme,
            &CheckableState::default(),
            CheckboxProps {
                accessible_name: "Product updates",
                ..Default::default()
            },
            CheckableEvents::default(),
        )?;
        self.checkbox.automation_id(format!("{prefix}-checkbox"));
        self.checkbox_label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Product updates",
                target: Some(self.checkbox.id()),
                ..Default::default()
            },
        )?;
        self.checkbox_label
            .automation_id(format!("{prefix}-checkbox-label"));
        self.checkbox_label
            .link()
            .connect(ctx, &mut *self.checkbox)?;
        self.wrapped.configure(
            ctx,
            theme,
            LabelProps {
                accessible_name: Some("Weekly reports"),
                has_custom_content: true,
                ..Default::default()
            },
        )?;
        self.wrapped
            .automation_id(format!("{prefix}-wrapped-label"));
        for (suffix, name) in [
            ("primary", "Weekly reports"),
            ("secondary", "Secondary option"),
        ] {
            let theme = theme.clone();
            let prefix = prefix.to_owned();
            let link = self.wrapped.link();
            self.wrapped
                .content
                .handle()
                .push_with::<Checkbox, _>(move |control, ctx| {
                    control.configure(
                        ctx,
                        &theme,
                        &CheckableState::default(),
                        CheckboxProps {
                            accessible_name: name,
                            ..Default::default()
                        },
                        CheckableEvents::default(),
                    )?;
                    control.automation_id(format!("{prefix}-{suffix}"));
                    link.connect(ctx, control.as_mut())?;
                    Ok(())
                })?;
        }
        let foreground = theme.tokens.get_val().foreground;
        self.wrapped
            .content
            .handle()
            .push_with::<Text, _>(move |text, _| {
                text.text("Weekly reports".to_owned())
                    .family(FONT_FAMILY)
                    .font_size(14.0)
                    .line_height(14.0)
                    .weight(TextWeight::MEDIUM)
                    .color(foreground);
                Ok(())
            })?;
        for (suffix, expected) in [
            ("verify_wrapped_focus", true),
            ("verify_wrapped_blur", false),
        ] {
            let focus = self.wrapped.link().focus_visible().clone();
            self.root.register_command(
                ctx,
                &gfx_ui::Command::new(
                    format!("{prefix}.{suffix}"),
                    "Verify wrapped focus",
                    move |_| {
                        anyhow::ensure!(
                            focus.get_val() == expected,
                            "label lost the connected descendant focus-visible state"
                        );
                        Ok(())
                    },
                ),
            )?;
        }
        let disabled = StateCell::new(true);
        self.peer_row
            .flex_direction(flex_row())
            .align_items(align_center())
            .gap(px(8.0));
        let peer_state = gfx_ui_shadcn::text_field::TextFieldState {
            disabled: disabled.clone(),
            read_only: StateCell::new(true),
            ..gfx_ui_shadcn::text_field::TextFieldState::new("Disabled")
        };
        self.peer.configure(
            ctx,
            theme,
            &peer_state,
            InputProps {
                accessible_name: "Disabled peer",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.peer
            .width(px(160.0))
            .flex_shrink(0.0)
            .automation_id(format!("{prefix}-peer"));
        self.peer_label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Disabled peer",
                target: Some(self.peer.id()),
                peer_disabled: Some(&disabled),
                ..Default::default()
            },
        )?;
        self.peer_label
            .automation_id(format!("{prefix}-peer-label"));
        self.peer_label
            .link()
            .connect_text_input(ctx, &mut *self.peer)?;
        self.disabled_label.configure(
            ctx,
            theme,
            LabelProps {
                text: "Disabled group",
                group_disabled: Some(&disabled),
                ..Default::default()
            },
        )?;
        self.disabled_label
            .automation_id(format!("{prefix}-group-label"));
        self.caption.configure(
            ctx,
            theme,
            LabelProps {
                text: "Unassociated label",
                ..Default::default()
            },
        )?;
        self.caption.automation_id(format!("{prefix}-caption"));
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
            .automation_id(format!("{prefix}-toggle"))
            .align_self(Some(gfx_ui::lib::taffy::AlignSelf::FLEX_START));
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Labels {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Labels {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row());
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
struct LabelsApp {
    window: Window<Labels>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native Labels".into(),
        width: 920,
        height: 520,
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
            gfx_ui::automation::AutomationScenario::new("native-labels").step(
                "Native explicit and implicit associations",
                |ui| async move {
                    ui.wait_for_id("light-email-label").visible().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let vega = std::env::var_os("SHADCN_VEGA").is_some();
                    ui.screenshot_full().await?.save(if vega {
                        "artifacts/native-labels-vega.png"
                    } else {
                        "artifacts/native-labels.png"
                    })?;
                    ui.find_by_id("light-email-label").await?.click().await?;
                    ui.wait_for_id("light-input").focused(true).await?;
                    ui.find_by_id("light-checkbox-label").await?.click().await?;
                    ui.wait_for_id("light-checkbox").checked(true).await?;
                    ui.find_by_id("light-wrapped-label").await?.click().await?;
                    ui.wait_for_id("light-primary").checked(true).await?;
                    ui.wait_for_id("light-secondary").checked(false).await?;
                    let s = ui.semantics_snapshot().await?;
                    let label = s
                        .unique_node_by_automation_id("light-wrapped-label")
                        .unwrap();
                    assert_eq!(
                        s.unique_node_by_automation_id("light-primary")
                            .unwrap()
                            .labelled_by,
                        [label.id]
                    );
                    assert!(
                        s.unique_node_by_automation_id("light-secondary")
                            .unwrap()
                            .labelled_by
                            .is_empty()
                    );
                    ui.find_by_id("light-secondary").await?.click().await?;
                    ui.wait_for_id("light-secondary").checked(true).await?;
                    ui.wait_for_id("light-primary").checked(true).await?;
                    ui.find_by_id("light-secondary").await?.focus().await?;
                    ui.invoke_command("light.verify_wrapped_focus").await?;
                    ui.find_by_id("light-email-label").await?.click().await?;
                    ui.invoke_command("light.verify_wrapped_blur").await?;
                    ui.find_by_id("light-caption").await?.click().await?;
                    ui.wait_for_id("light-input").focused(false).await?;
                    ui.find_by_id("light-email-label").await?.click().await?;
                    ui.find_by_id("light-peer-label").await?.click().await?;
                    ui.wait_for_id("light-peer").focused(false).await?;
                    ui.wait_for_id("light-input").focused(false).await?;
                    ui.find_by_id("light-toggle").await?.click().await?;
                    ui.find_by_id("light-peer-label").await?.click().await?;
                    ui.wait_for_id("light-peer").focused(true).await?;
                    let s = ui.semantics_snapshot().await?;
                    assert!(
                        !s.unique_node_by_automation_id("light-group-label")
                            .unwrap()
                            .disabled
                    );
                    // Disabled-group CSS suppresses pointer targets, not semantic availability.
                    assert!(
                        !s.unique_node_by_automation_id("dark-group-label")
                            .unwrap()
                            .disabled
                    );
                    if !vega {
                        ui.screenshot_full()
                            .await?
                            .save("artifacts/native-labels-enabled.png")?;
                    }
                    Ok(())
                },
            ),
        );
    }
    AppRunner::new(LabelsApp { window }).run(())
}
