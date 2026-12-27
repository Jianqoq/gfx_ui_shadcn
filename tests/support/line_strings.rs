//! Extract the actual prepared rows so each wrapping test can compare its own browser data.
use gfx_ui_shadcn::gfx_ui::elements::Text;

pub fn line_strings(label: &Text) -> Vec<String> {
    label
        .with_prepared_layout(|layout| {
            layout
                .runs()
                .map(|run| {
                    let start = run
                        .glyphs
                        .iter()
                        .map(|glyph| glyph.start)
                        .min()
                        .unwrap_or(0);
                    let end = run.glyphs.iter().map(|glyph| glyph.end).max().unwrap_or(0);
                    run.text[start..end].trim_end().to_owned()
                })
                .collect()
        })
        .unwrap()
}
