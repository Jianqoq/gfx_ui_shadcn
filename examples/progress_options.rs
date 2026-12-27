//! Real native Progress explicit formats; Value renderers retain raw inputs and owners.
#[path = "support/progress_formats.rs"]
mod matrix;

use gfx_ui_shadcn::progress::{
    NumberFormatOptions, NumberGrouping, NumberRoundingMode, NumberSignDisplay, NumberStyle,
    ProgressProps,
};

const CASES: [&str; 8] = [
    "Decimal",
    "Percent",
    "Fixed fraction",
    "Significant",
    "Signed",
    "Nickel",
    "Grouping",
    "Ceil",
];
const TAGS: [&str; 8] = [
    "en-US", "en-US", "de-DE", "hi-IN", "en-US", "so", "es-ES", "ar-EG",
];
fn options(index: usize) -> NumberFormatOptions {
    let mut options = NumberFormatOptions::default();
    match index {
        0 => {}
        1 => options.style = NumberStyle::Percent,
        2 => {
            options.minimum_fraction_digits = Some(2);
            options.maximum_fraction_digits = Some(2);
        }
        3 => {
            options.minimum_significant_digits = Some(4);
            options.maximum_significant_digits = Some(4);
        }
        4 => options.sign_display = NumberSignDisplay::Always,
        5 => {
            options.rounding_increment = 5;
            options.minimum_fraction_digits = Some(2);
            options.maximum_fraction_digits = Some(2);
        }
        6 => {
            options.use_grouping = NumberGrouping::Always;
            options.minimum_integer_digits = 5;
        }
        7 => {
            options.rounding_mode = NumberRoundingMode::Ceil;
            options.maximum_fraction_digits = Some(0);
        }
        _ => unreachable!("eight configured cases"),
    }
    options
}

fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-options",
        title: "Native Progress formats",
        heading: "Progress · format options",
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
            ("rounded", Some(999.95)),
        ],
    })
}
