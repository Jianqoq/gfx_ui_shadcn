//! Real native Progress explicit formats; Value renderers retain raw inputs and owners.
#[path = "support/progress_formats.rs"]
mod matrix;

use gfx_ui_shadcn::progress::{NumberFormatOptions, NumberStyle, NumberUnitDisplay, ProgressProps};

const CASES: [&str; 8] = [
    "Meters",
    "Speed",
    "Byte rate",
    "French",
    "Percent unit",
    "Narrow",
    "Padded",
    "Significant",
];
const TAGS: [&str; 8] = [
    "en-US", "en-US", "en-US", "fr-FR", "en-US", "en-US", "en-US", "en-US",
];
fn options(index: usize) -> NumberFormatOptions {
    let mut options = NumberFormatOptions {
        style: NumberStyle::Unit,
        unit: Some(
            [
                "meter",
                "meter-per-second",
                "byte-per-second",
                "meter",
                "percent",
                "fahrenheit",
                "meter",
                "byte-per-second",
            ][index]
                .into(),
        ),
        unit_display: NumberUnitDisplay::Long,
        ..Default::default()
    };
    match index {
        1 => options.unit_display = NumberUnitDisplay::Short,
        5 => options.unit_display = NumberUnitDisplay::Narrow,
        6 => options.minimum_fraction_digits = Some(2),
        7 => options.maximum_significant_digits = Some(3),
        _ => {}
    }
    options
}

fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-unit",
        title: "Native Progress unit formats",
        heading: "Progress · unit formats",
        cases: &CASES,
        row_key: "case_name",
        props: |index| ProgressProps {
            locale: TAGS[index].into(),
            format: Some(options(index)),
            ..Default::default()
        },
        phases: &[
            ("initial", Some(12.5)),
            ("negative", Some(-1.25)),
            ("indeterminate", None),
            ("large", Some(1_234_567.89)),
        ],
    })
}
