use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps, BadgeVariant},
    gfx_ui::{
        Brush, Color, Command,
        build::{BuildContext, Widget, WidgetInit},
        elements::{Rect, TextSelection},
        layout::StyleExt,
        lib::cosmic_text::Cursor,
        macros::component,
        prelude::*,
    },
    style::Style,
    theme::{Mode, Theme},
};
pub fn appearance() -> (String, String, Theme) {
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
pub struct SelectionReading {
    pub id: String,
    pub rects: Vec<(f32, f32, f32, f32)>,
}
pub static RANGES: std::sync::Mutex<Vec<SelectionReading>> = std::sync::Mutex::new(Vec::new());

#[component(hierarchy:root {background plain transparent colored partial})]
pub struct Scene {
    #[child]
    background: Badge,
    #[child]
    transparent: Badge,
    #[child]
    root: Rect,
    #[child]
    plain: Badge,
    #[child]
    colored: Badge,
    #[child]
    partial: Badge,
}
impl WidgetInit for Scene {
    type Args<'a> = ();
    fn init(self: &mut Box<Self>, ctx: &mut BuildContext, _: ()) -> anyhow::Result<()> {
        let (_, _, theme) = appearance();
        self.root
            .width(pct(100.))
            .height(pct(100.))
            .color(theme.tokens.get_val().background);
        let cases: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/selection-ink-cases.json"
        ))?;
        let mut members = Vec::new();
        for (index, (id, badge)) in [
            ("background", &mut self.background),
            ("plain", &mut self.plain),
            ("transparent", &mut self.transparent),
            ("colored", &mut self.colored),
            ("partial", &mut self.partial),
        ]
        .into_iter()
        .enumerate()
        {
            let case = &cases[index];
            anyhow::ensure!(case["id"] == id);
            let text = case["text"].as_str().unwrap();
            badge.configure(
                &theme,
                BadgeProps {
                    label: text,
                    variant: BadgeVariant::Outline,
                    ..Default::default()
                },
            )?;
            badge
                .root
                .position(absolute())
                .inset_left(px(24.))
                .inset_top(px(24. + 40. * index as f32));
            let channels = case["ink"].as_array().unwrap();
            badge
                .label
                .color(Color::rgba(
                    channels[0].as_u64().unwrap() as u8,
                    channels[1].as_u64().unwrap() as u8,
                    channels[2].as_u64().unwrap() as u8,
                    1.,
                ))
                .automation_id(id);
            if let Some(channels) = case["foreground"].as_array() {
                badge.label.selection_foreground(Color::rgba(
                    channels[0].as_u64().unwrap() as u8,
                    channels[1].as_u64().unwrap() as u8,
                    channels[2].as_u64().unwrap() as u8,
                    channels[3].as_u64().unwrap() as f32 / 255.,
                ));
            }
            let handle = badge.label.selection_handle();
            handle
                .color_state()
                .set(Brush::Solid(Color::rgba(0, 105, 202, 1.)));
            handle.set_visible(true);
            members.push((id, handle));
        }
        let mut commands = Vec::new();
        for (index, (id, target)) in members.iter().enumerate() {
            let all = members.clone();
            let target = target.clone();
            let case = &cases[index];
            let start = case["start"].as_u64().unwrap() as usize;
            let end = case["end"].as_u64().unwrap() as usize;
            let text = case["text"].as_str().unwrap();
            anyhow::ensure!(text.is_char_boundary(start) && text.is_char_boundary(end));
            let expected = text[start..end].to_owned();
            let identity = (*id).to_owned();
            commands.push(Command::new(
                format!("selection.{id}"),
                format!("Select {id}"),
                move |_| {
                    for (_, handle) in &all {
                        handle.clear();
                    }
                    target.set(TextSelection::new(
                        Some(Cursor::new(0, start)),
                        Some(Cursor::new(0, end)),
                    ));
                    anyhow::ensure!(
                        target.selected_text().as_deref() == Some(expected.as_str()),
                        "native source range changed"
                    );
                    RANGES
                        .lock()
                        .expect("selection readings")
                        .push(SelectionReading {
                            id: identity.clone(),
                            rects: target.selection_rects(),
                        });
                    Ok(())
                },
            ));
        }
        let all = members;
        commands.push(Command::new(
            "selection.clear",
            "Clear selection",
            move |_| {
                for (_, handle) in &all {
                    handle.clear();
                }
                Ok(())
            },
        ));
        for command in &commands {
            ctx.register_command(self.root.id(), command)?;
        }
        Ok(())
    }
}
