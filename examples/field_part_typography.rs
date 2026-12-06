//! Native, caller-authored Field descendants for the typography comparison.
use gfx_ui_shadcn::{
    field::{
        DescriptionPosition, Field, FieldContent, FieldDescription, FieldError, FieldErrorState,
        FieldLegend, FieldProps, FieldSeparator, FieldState, FieldTextProps, FieldTitle,
        LegendVariant,
    },
    gfx_ui::{
        Brush, Color, Command,
        app::{AppRunner, Window, WindowConfig, WindowFlags},
        automation::{AutomationScenario, UiAutomation},
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, Text},
        layout::StyleExt,
        macros::{app, component},
        prelude::*,
        semantics::SemanticRole,
        text::{TextStyle, TextWeight},
        var::{State, batch},
    },
    style::Style,
    theme::{FONT_FAMILY, FONT_INTER, Mode, Theme},
};
use serde_json::json;
use std::{collections::BTreeMap, path::PathBuf, time::Duration};

const SIZE: (u32, u32) = (410, 276);
const PHASES: &[&str] = &["initial", "invalid", "override", "theme"];
const IDS: &[&str] = &[
    "legend",
    "content",
    "title",
    "explicit",
    "description",
    "error",
    "separator",
];

#[component(hierarchy:root {
    legend {legend_text}
    field {content {content_text} title {title_text explicit} description {description_text} error separator}
})]
struct Scene {
    #[child]
    root: Rect,
    #[child]
    legend: FieldLegend,
    #[child]
    legend_text: Text,
    #[child]
    field: Field,
    #[child]
    content: FieldContent,
    #[child]
    content_text: Text,
    #[child]
    title: FieldTitle,
    #[child]
    title_text: Text,
    #[child]
    explicit: Text,
    #[child]
    description: FieldDescription,
    #[child]
    description_text: Text,
    #[child]
    error: FieldError,
    #[child]
    separator: FieldSeparator,
}

fn position(widget: &mut impl StyleExt, x: f32, y: f32, width: f32) {
    widget
        .position(absolute())
        .inset_left(px(x))
        .inset_top(px(y))
        .width(px(width));
}

fn caption(widget: &mut Text, id: &str, value: &str) {
    widget
        .text(value.to_owned())
        .semantic_role(SemanticRole::Label)
        .accessible_name(value)
        .automation_id(id);
}

impl WidgetInit for Scene {
    type Args<'a> = ();

    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let mode = if std::env::var("SHADCN_MODE").as_deref() == Ok("dark") {
            Mode::Dark
        } else {
            Mode::Light
        };
        let style = if std::env::var("SHADCN_STYLE").as_deref() == Ok("vega") {
            Style::Vega
        } else {
            Style::Nova
        };
        let theme = Theme::new(mode, style);
        self.root.width(pct(100.0)).height(pct(100.0)).color(
            theme
                .tokens
                .map_state(|tokens| Brush::Solid(tokens.background)),
        );
        theme.provide_text_style(ctx, self.root.id())?;
        ctx.provide_text_style(
            self.root.id(),
            TextStyle {
                font_size: Some(20.0),
                line_height: Some(32.0.into()),
                weight: Some(TextWeight::BOLD),
                color: Some(Brush::Solid(Color::rgb(36, 91, 195))),
                ..Default::default()
            },
        )?;
        let feedback_override = State::new(TextStyle::default());
        ctx.provide_text_style(self.error.id(), &feedback_override)?;
        let field_state = FieldState::default();
        let feedback = FieldErrorState::default();
        feedback.has_custom_content.set(true);
        let custom = FieldTextProps {
            text: "",
            custom: true,
        };
        self.legend.configure(&theme, custom, LegendVariant::Legend);
        self.field
            .configure(&theme, &field_state, FieldProps::default());
        self.content.configure(&theme);
        self.title.configure(&theme, custom, self.field.context());
        self.description
            .configure(&theme, custom, DescriptionPosition::Normal);
        self.error.configure(ctx, &theme, &feedback)?;
        self.separator.configure(&theme, "", true);
        position(self.legend.as_mut(), 24.0, 20.0, 352.0);
        position(self.field.as_mut(), 24.0, 70.0, 352.0);
        position(self.content.as_mut(), 0.0, 0.0, 352.0);
        position(self.title.as_mut(), 0.0, 36.0, 352.0);
        position(self.description.as_mut(), 0.0, 78.0, 352.0);
        position(self.error.as_mut(), 0.0, 116.0, 352.0);
        position(self.separator.as_mut(), 0.0, 162.0, 180.0);
        for (text, id, value) in [
            (self.legend_text.as_mut(), "legend", "Account legend"),
            (self.content_text.as_mut(), "content", "Custom content"),
            (self.title_text.as_mut(), "title", "Title"),
            (self.explicit.as_mut(), "explicit", "Explicit text"),
            (
                self.description_text.as_mut(),
                "description",
                "Muted description",
            ),
        ] {
            caption(text, id, value);
        }
        self.explicit.font_size(21.0).weight(TextWeight::BOLD);
        self.error.custom.handle().set_with::<Text, _>(|text, _| {
            caption(text.as_mut(), "error", "Custom feedback");
            Ok(())
        })?;
        self.separator
            .custom
            .handle()
            .push_with::<Text, _>(|text, _| {
                caption(text.as_mut(), "separator", "Section text");
                Ok(())
            })?;

        for &phase in PHASES {
            let state = field_state.clone();
            let overridden = feedback_override.clone();
            let theme = theme.clone();
            ctx.register_command(
                self.id(),
                &Command::new(
                    format!("field-typography-{phase}"),
                    "Change Field text state",
                    move |_| {
                        let invalid = matches!(phase, "invalid" | "override");
                        batch(|| {
                            state.invalid.set_if_changed(invalid);
                            state.disabled.set_if_changed(invalid);
                            overridden.set_if_changed(if phase == "override" {
                                TextStyle {
                                    color: Some(Brush::Solid(Color::rgb(23, 132, 82))),
                                    font_size: Some(22.0),
                                    line_height: Some(27.0.into()),
                                    ..Default::default()
                                }
                            } else {
                                TextStyle::default()
                            });
                            theme.set_mode(if phase == "theme" {
                                if mode == Mode::Dark {
                                    Mode::Light
                                } else {
                                    Mode::Dark
                                }
                            } else {
                                mode
                            });
                        });
                        Ok(())
                    },
                ),
            )?;
        }
        Ok(())
    }
}

async fn capture(ui: UiAutomation) -> anyhow::Result<()> {
    let output = PathBuf::from(std::env::var_os("SHADCN_FIELD_TYPOGRAPHY_ARTIFACTS").unwrap());
    let mut states = Vec::new();
    for phase in PHASES {
        ui.invoke_command(format!("field-typography-{phase}"))
            .await?;
        ui.wait_until_idle(Duration::from_secs(5)).await?;
        let snapshot = ui.semantics_snapshot().await?;
        let mut bounds = BTreeMap::new();
        for &id in IDS {
            let node = snapshot
                .unique_node_by_automation_id(id)
                .ok_or_else(|| anyhow::anyhow!("Missing native text: {id}"))?;
            let b = node.bounds;
            bounds.insert(id, [b.x, b.y, b.width, b.height]);
        }
        states.push(json!({"phase": phase, "bounds": bounds}));
        ui.screenshot_logical((0, 0, SIZE.0, SIZE.1))
            .await?
            .save(output.join(format!("native-{phase}.png")))?;
    }
    std::fs::write(
        output.join("native.json"),
        serde_json::to_vec_pretty(&states)?,
    )?;
    Ok(())
}

#[app(hierarchy:window,args:())]
struct App {
    window: Window<Scene>,
}

fn main() -> anyhow::Result<()> {
    let window = Window::new(WindowConfig {
        title: "Field typography".into(),
        width: SIZE.0,
        height: SIZE.1,
        default_font: Some(FONT_FAMILY),
        flags: WindowFlags::default() | WindowFlags::OPEN_ON_START,
        ..Default::default()
    })
    .load_fonts(&[FONT_INTER])
    .spawn_automation_test(
        1,
        AutomationScenario::new("field-part-typography").step("Live text styles", capture),
    );
    AppRunner::new(App { window }).run(())
}
