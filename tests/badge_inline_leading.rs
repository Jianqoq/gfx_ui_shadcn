//! Compare the actual native Badge line box and relative baseline with pinned Chromium.
use anyhow::{Context, Result, ensure};
use gfx_ui_shadcn::{
    badge::{Badge, BadgeProps},
    gfx_ui::{
        build::Widget,
        testing::{settled_semantic_snapshot, with_build_context},
        text::{RichText, TextLineHeight, TextSpan, TextSpanStyle, TextWeight},
    },
    style::Style,
    theme::{FONT_INTER, Mode, Theme},
};

#[test]
fn badge_inline_leading_matches_pinned_source_for_four_profiles() -> Result<()> {
    let source: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/badge-inline-leading-browser.json"))?;
    assert_eq!(source["commit"], "24a16429815cc4d691f38b49d0f4ffc11a9daef4");
    let profiles = source["reports"]
        .as_array()
        .context("missing source profiles")?;
    ensure!(profiles.len() == 4, "missing source styles or modes");
    for profile in profiles {
        let style = profile["style"].as_str().context("missing style")?;
        let mode = profile["mode"].as_str().context("missing mode")?;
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
        let measurements = profile["measurements"]
            .as_array()
            .context("missing source measurements")?;
        ensure!(
            measurements.len() == 3,
            "missing source cases for {style}/{mode}"
        );
        for case in measurements {
            let id = case["id"].as_str().context("missing source case")?;
            let (size, leading) = match id {
                "uniform-pixels" => (14., TextLineHeight::Pixels(28.)),
                "mixed-pixels" => (22., TextLineHeight::Pixels(28.)),
                "mixed-unitless" => (22., TextLineHeight::Multiple(2.)),
                _ => anyhow::bail!("unexpected source case {id}"),
            };
            with_build_context(|ctx| -> Result<()> {
                ctx.font_system.db_mut().load_font_data(FONT_INTER.to_vec());
                let mut badge = Badge::build(ctx)?;
                badge.configure(
                    &theme,
                    BadgeProps {
                        label: "small BIG small",
                        ..Default::default()
                    },
                )?;
                badge
                    .label
                    .font_size(14.)
                    .line_height(28.)
                    .weight(TextWeight::NORMAL);
                let mut big = TextSpan::new("BIG");
                big.style = TextSpanStyle {
                    font_size: Some(size),
                    line_height: Some(leading),
                    weight: Some(TextWeight::BOLD),
                    ..Default::default()
                };
                badge.label.rich_text(RichText::new([
                    TextSpan::new("small "),
                    big,
                    TextSpan::new(" small"),
                ])?);
                settled_semantic_snapshot(badge.as_mut(), ctx, (300., 80.))?;
                let child_y = ctx.tree.layout(badge.label.id())?.location.y;
                let outer_height = ctx.tree.layout(badge.root.id())?.size.height;
                let (height, baseline) = badge
                    .label
                    .with_prepared_layout(|prepared| {
                        prepared
                            .runs()
                            .next()
                            .map(|row| (row.line_height, row.line_y))
                    })
                    .flatten()
                    .context("missing prepared Badge row")?;
                let actual =
                    [outer_height, child_y, height, baseline, child_y + baseline].map(f64::from);
                let expected: [f64; 5] = serde_json::from_value(case["geometry"].clone())?;
                ensure!(
                    actual == expected,
                    "{style}/{mode}/{id}: native {actual:?}, Chromium {expected:?}"
                );
                let selection = badge.label.selection_handle();
                selection.select_all();
                selection.set_visible(true);
                ensure!(selection.selected_text().as_deref() == Some("small BIG small"));
                let rects = selection.selection_rects();
                ensure!(
                    !rects.is_empty() && rects.iter().all(|rect| f64::from(rect.3) == expected[2]),
                    "{style}/{mode}/{id}: selection boxes do not follow the prepared row: {rects:?}"
                );
                Ok(())
            })?;
        }
    }
    Ok(())
}
