//! Real native Progress explicit formats; Value renderers retain raw inputs and owners.
#[path = "support/progress_formats.rs"]
mod matrix;

use gfx_ui_shadcn::progress::{
    NumberCompactDisplay, NumberCurrencySign, NumberFormatOptions, NumberNotation, NumberStyle,
    ProgressProps,
};

const CASES: [&str; 8] = [
    "Scientific",
    "Engineering",
    "Compact",
    "Long",
    "Currency",
    "French",
    "Swedish",
    "JPY",
];
const TAGS: [&str; 8] = [
    "en-US", "en-US", "en-US", "en-US", "en-US", "fr-FR", "sv", "en-US",
];
fn options(index: usize) -> NumberFormatOptions {
    let mut o = NumberFormatOptions {
        notation: match index {
            0 | 6 | 7 => NumberNotation::Scientific,
            1 => NumberNotation::Engineering,
            _ => NumberNotation::Compact,
        },
        ..Default::default()
    };
    if matches!(index, 3 | 5) {
        o.compact_display = NumberCompactDisplay::Long;
    }
    if matches!(index, 4 | 7) {
        o.style = NumberStyle::Currency;
        o.currency = Some(if index == 4 { "USD" } else { "JPY" }.into());
    }
    if index == 4 {
        o.currency_sign = NumberCurrencySign::Accounting;
    }
    o
}

fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-notation",
        title: "Native Progress notation formats",
        heading: "Progress · notation formats",
        cases: &CASES,
        row_key: "case_name",
        props: |index| ProgressProps {
            locale: TAGS[index].into(),
            format: Some(options(index)),
            ..Default::default()
        },
        phases: &[
            ("initial", Some(12345.67)),
            ("negative", Some(-999.999)),
            ("indeterminate", None),
            ("large", Some(999999.5)),
        ],
    })
}
