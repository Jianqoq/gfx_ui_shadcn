//! Real native Progress explicit formats; Value renderers retain raw inputs and owners.
#[path = "support/progress_formats.rs"]
mod matrix;

use gfx_ui_shadcn::progress::{
    NumberFormatOptions, NumberLocale, NumberLocaleMatcher, ProgressProps,
};

const CASES: [&str; 8] = [
    "Lookup sr-Arab",
    "Best fit sr-Arab",
    "Lookup zh-Latn",
    "Best fit zh-Latn",
    "Arabic digits",
    "Unknown preference",
    "Language variant",
    "Transform extension",
];
fn request(index: usize) -> NumberLocale {
    match index {
        0 | 1 => NumberLocale::new(["sr-Arab", "fr-FR"]),
        2 | 3 => NumberLocale::new(["zh-Latn", "de-DE"]),
        4 => NumberLocale::new(["en-QQ-u-nu-arab", "fr-FR"]),
        5 => NumberLocale::new(["zz-ZZ", "fr-FR"]),
        6 => NumberLocale::from("ca-ES-valencia"),
        _ => NumberLocale::from("en-Latn-QQ-t-de-u-nu-arab-x-widget"),
    }
}
fn options(index: usize) -> NumberFormatOptions {
    NumberFormatOptions {
        locale_matcher: if matches!(index, 0 | 2) {
            NumberLocaleMatcher::Lookup
        } else {
            NumberLocaleMatcher::BestFit
        },
        ..Default::default()
    }
}

fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-matching",
        title: "Native Progress locale matching",
        heading: "Progress · locale matching",
        cases: &CASES,
        row_key: "case_name",
        props: |index| ProgressProps {
            locale: request(index),
            format: Some(options(index)),
            ..Default::default()
        },
        phases: &[
            ("initial", Some(12345.67)),
            ("negative-zero", Some(-0.0)),
            ("indeterminate", None),
            ("infinity", Some(f64::INFINITY)),
        ],
    })
}
