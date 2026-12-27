//! Real native Progress locale changes; Value renderers receive the localized display.
#[path = "support/progress_formats.rs"]
mod matrix;

use gfx_ui_shadcn::progress::ProgressProps;

const LOCALES: [&str; 8] = [
    "en-US", "de-DE", "fr-FR", "tr", "so", "ar-EG", "fa", "hi-IN",
];

fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-locale",
        title: "Native Progress locales",
        heading: "Progress · locales",
        cases: &LOCALES,
        row_key: "locale",
        props: |index| ProgressProps {
            locale: LOCALES[index].into(),
            ..Default::default()
        },
        phases: &[
            ("initial", Some(1234.5)),
            ("negative-zero", Some(-0.)),
            ("indeterminate", None),
            ("infinity", Some(f64::INFINITY)),
        ],
    })
}
