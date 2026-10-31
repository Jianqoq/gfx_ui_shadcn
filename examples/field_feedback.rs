//! Native feedback and field relationships against the pinned official FieldError scene.
use gfx_ui_shadcn::{
    button::{Button, ButtonEvents, ButtonProps},
    field::{FieldError, FieldErrorState},
    gfx_ui::{
        self,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        text::TextWeight,
        var::StateCell,
    },
    input::{Input, InputEvents, InputProps, InputState},
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use std::time::Duration;
#[component(hierarchy:root {heading form {input feedback} multi_heading multiple child_heading child toggle})]
struct Panel {
    #[child]
    root: Rect,
    #[child]
    heading: Text,
    #[child]
    form: Rect,
    #[child]
    input: Input,
    #[child]
    feedback: FieldError,
    #[child]
    multi_heading: Text,
    #[child]
    multiple: FieldError,
    #[child]
    child_heading: Text,
    #[child]
    child: FieldError,
    #[child]
    toggle: Button,
}
impl Panel {
    fn configure(
        &mut self,
        ctx: &mut BuildContext,
        mode: Mode,
        prefix: &str,
    ) -> anyhow::Result<()> {
        let theme = Theme::default();
        theme.set_mode(mode);
        self.root
            .flex_grow(1.0)
            .flex_basis(px(0.0))
            .min_width(px(0.0))
            .height(pct(100.0))
            .pad(px(24.0))
            .gap(px(16.0))
            .flex_direction(flex_column())
            .color(theme.tokens.get_val().background);
        for (text, label, size, line) in [
            (&mut self.heading, "Field feedback", 16.0, 24.0),
            (&mut self.multi_heading, "Multiple messages", 14.0, 20.0),
            (&mut self.child_heading, "Custom message", 14.0, 20.0),
        ] {
            text.text(label.to_owned())
                .family(FONT_FAMILY)
                .font_size(size)
                .line_height(line)
                .weight(TextWeight::MEDIUM)
                .color(theme.tokens.get_val().foreground);
        }
        self.form
            .flex_direction(flex_column())
            .gap(px(8.0))
            .color(gfx_ui::Color::TRANSPARENT)
            .semantic_role(SemanticRole::Group);
        let input = InputState::new("Invalid email");
        input.invalid.set(true);
        self.input.configure(
            ctx,
            &theme,
            &input,
            InputProps {
                accessible_name: "Email",
                ..Default::default()
            },
            InputEvents::default(),
        )?;
        self.input.automation_id(format!("{prefix}-email"));
        let feedback = FieldErrorState::new(vec![
            Some("Enter a valid email address.".into()),
            Some("Enter a valid email address.".into()),
        ]);
        self.feedback.configure(ctx, &theme, &feedback)?;
        self.feedback.automation_id(format!("{prefix}-feedback"));
        self.input
            .semantic_described_by([self.feedback.id()])
            .semantic_error_message(self.feedback.id());
        self.multiple.configure(
            ctx,
            &theme,
            &FieldErrorState::new(vec![
                Some("Use at least 8 characters.".into()),
                Some("Add a number or a symbol.".into()),
                Some("Use at least 8 characters.".into()),
            ]),
        )?;
        let child = FieldErrorState::new(vec![Some("Ignored error".into())]);
        child
            .children
            .set(Some("Please review your account details.".into()));
        self.child.configure(ctx, &theme, &child)?;
        let visible = StateCell::new(true);
        self.toggle.configure(
            ctx,
            &theme,
            ButtonProps {
                label: "Toggle feedback",
                ..Default::default()
            },
            ButtonEvents::new(move |_| {
                let next = !visible.get_val();
                visible.set(next);
                input.invalid.set(next);
                feedback.errors.set(if next {
                    vec![Some("Enter a valid email address.".into())]
                } else {
                    vec![]
                });
                Ok(())
            }),
        )?;
        self.toggle
            .align_self(Some(gfx_ui::lib::taffy::AlignSelf::FLEX_START))
            .automation_id(format!("{prefix}-toggle"));
        Ok(())
    }
}
#[component(hierarchy:root {light dark})]
struct Feedback {
    #[child]
    root: Rect,
    #[child]
    light: Panel,
    #[child]
    dark: Panel,
}
impl WidgetInit for Feedback {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        self.root
            .width(pct(100.0))
            .height(pct(100.0))
            .flex_direction(flex_row())
            .color(gfx_ui::Color::WHITE);
        self.light.configure(ctx, Mode::Light, "light")?;
        self.dark.configure(ctx, Mode::Dark, "dark")?;
        Ok(())
    }
}
#[app(hierarchy:window,args:())]
struct FeedbackApp {
    window: Window<Feedback>,
}
fn main() -> anyhow::Result<()> {
    let mut window = Window::new(WindowConfig {
        title: "shadcn/ui · Native field feedback".into(),
        width: 920,
        height: 420,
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
            gfx_ui::automation::AutomationScenario::new("native-field-feedback").step(
                "Validation relations clear and restore with feedback",
                |ui| async move {
                    ui.wait_for_id("light-feedback").visible().await?;
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-field-feedback.png")?;
                    let snapshot = ui.semantics_snapshot().await?;
                    let input = snapshot
                        .unique_node_by_automation_id("light-email")
                        .unwrap();
                    let error = snapshot
                        .unique_node_by_automation_id("light-feedback")
                        .unwrap();
                    assert_eq!(input.error_message, Some(error.id));
                    assert_eq!(input.described_by, [error.id]);
                    assert_eq!(input.invalid, Some(true));
                    ui.find_by_id("light-toggle").await?.click().await?;
                    ui.wait_until_idle(Duration::from_secs(2)).await?;
                    let snapshot = ui.semantics_snapshot().await?;
                    assert!(
                        snapshot
                            .unique_node_by_automation_id("light-feedback")
                            .is_none()
                    );
                    let input = snapshot
                        .unique_node_by_automation_id("light-email")
                        .unwrap();
                    assert_eq!(input.error_message, None);
                    assert!(input.described_by.is_empty());
                    assert_eq!(input.invalid, Some(false));
                    assert!(
                        snapshot
                            .unique_node_by_automation_id("dark-feedback")
                            .is_some()
                    );
                    ui.screenshot_full()
                        .await?
                        .save("artifacts/native-field-feedback-cleared.png")?;
                    ui.find_by_id("light-toggle").await?.click().await?;
                    ui.wait_for_id("light-feedback").visible().await?;
                    Ok(())
                },
            ),
        )
    }
    AppRunner::new(FeedbackApp { window }).run(())
}
