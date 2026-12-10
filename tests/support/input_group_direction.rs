use gfx_ui_shadcn::{
    gfx_ui::{
        build::{BuildContext, Widget},
        elements::Rect,
        layout::StyleExt,
        macros::component,
        motion::MotionPolicy,
        prelude::*,
        semantics::AutomationSnapshot,
        var::StateCell,
    },
    input::{InputEvents, InputProps, InputState, InputType},
    input_group::{
        InputGroup, InputGroupAddon, InputGroupAddonProps, InputGroupAlign, InputGroupButton,
        InputGroupButtonProps, InputGroupButtonSize, InputGroupInput, InputGroupText,
    },
    layout_direction::{LayoutDirection, LayoutDirectionProvider},
    style::Style,
    theme::{Mode, Theme},
};
use serde_json::Value;

#[component(hierarchy:layout {group {query prefix {label {first second}} suffix {action}}})]
pub struct GroupScene {
    #[child]
    pub layout: LayoutDirectionProvider<Rect>,
    #[child]
    group: InputGroup,
    #[child]
    query: InputGroupInput,
    #[child]
    prefix: InputGroupAddon,
    #[child]
    label: InputGroupText,
    #[child]
    first: Rect,
    #[child]
    second: Rect,
    #[child]
    suffix: InputGroupAddon,
    #[child]
    action: InputGroupButton,
}

impl GroupScene {
    pub fn configure_view(
        &mut self,
        ctx: &mut BuildContext,
        profile: &Value,
        direction: &StateCell<LayoutDirection>,
    ) -> anyhow::Result<()> {
        let theme = Theme::new(
            if profile["mode"] == "dark" {
                Mode::Dark
            } else {
                Mode::Light
            },
            if profile["style"] == "vega" {
                Style::Vega
            } else {
                Style::Nova
            },
        );
        theme.motion.set(MotionPolicy::Instant);
        self.layout.configure(ctx, direction)?;
        self.layout
            .root
            .width(pct(100.))
            .height(pct(100.))
            .pad(px(24.0))
            .flex_direction(flex_column())
            .align_items(align_start())
            .color(theme.tokens.get_val().background);
        self.group.configure(ctx, &theme)?;
        self.group.width(px(320.)).automation_id("group");
        self.query.configure_typed(
            ctx,
            &theme,
            &InputState::new("market"),
            InputProps {
                accessible_name: "Query",
                ..Default::default()
            },
            InputEvents::default(),
            InputType::Search,
        )?;
        self.query.automation_id("query");
        for (part, align, name) in [
            (&mut self.prefix, InputGroupAlign::InlineStart, "prefix"),
            (&mut self.suffix, InputGroupAlign::InlineEnd, "suffix"),
        ] {
            part.configure(
                ctx,
                &theme,
                InputGroupAddonProps {
                    align,
                    ..Default::default()
                },
                Default::default(),
            )?;
            part.automation_id(name);
        }
        self.label.configure(ctx, &theme)?;
        self.label.automation_id("text");
        let ink = theme.tokens.get_val().muted_foreground;
        self.first
            .width(px(12.))
            .height(px(12.))
            .flex_shrink(0.0)
            .color(ink)
            .automation_id("first");
        self.second
            .width(px(20.))
            .height(px(12.))
            .flex_shrink(0.0)
            .color(ink)
            .automation_id("second");
        self.action.configure(ctx, &theme, InputGroupButtonProps {
            accessible_name: Some("Apply"), size: InputGroupButtonSize::IconXs,
            leading_icon: Some(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect x="2" y="2" width="12" height="12" fill="currentColor"/></svg>"#),
            ..Default::default()
        }, Default::default())?;
        self.action.automation_id("action");
        Ok(())
    }
}

pub const PARTS: [&str; 7] = [
    "query", "prefix", "text", "first", "second", "suffix", "action",
];

pub fn check_layout(snapshot: &AutomationSnapshot, expected: &Value) -> anyhow::Result<()> {
    let origin = snapshot
        .unique_node_by_automation_id("group")
        .unwrap()
        .bounds;
    let group: [f32; 2] = serde_json::from_value(expected["group"].clone())?;
    assert_dimensions("group", &[origin.width, origin.height], &group, expected)?;
    for name in PARTS {
        let part = snapshot.unique_node_by_automation_id(name).unwrap();
        let b = part.bounds;
        let browser: [f32; 4] = serde_json::from_value(expected["parts"][name]["box"].clone())?;
        assert_dimensions(
            name,
            &[b.x - origin.x, b.y - origin.y, b.width, b.height],
            &browser,
            expected,
        )?;
    }
    Ok(())
}

fn assert_dimensions(
    name: &str,
    native: &[f32],
    browser: &[f32],
    phase: &Value,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        native
            .iter()
            .zip(browser)
            .all(|(actual, expected)| (actual - expected).abs() <= 0.06),
        "{} {name}: native {native:?}, browser {browser:?}",
        phase["phase"]
    );
    Ok(())
}

pub fn reference() -> Value {
    serde_json::from_str(include_str!(
        "../fixtures/input-group-direction-browser.json"
    ))
    .unwrap()
}
