//! Real native Progress explicit formats; Value renderers retain raw inputs and owners.
#[path = "support/progress_formats.rs"]
mod matrix;

use gfx_ui_shadcn::progress::{
    NumberCurrencyDisplay, NumberCurrencySign, NumberFormatOptions, NumberStyle, ProgressProps,
};

const CASES: [&str; 8] = [
    "USD",
    "JPY",
    "KWD code",
    "Name",
    "Accounting",
    "ML code",
    "Narrow CAD",
    "Significant",
];
const TAGS: [&str; 8] = [
    "en-US", "ja-JP", "en-US", "en-US", "en-US", "ml", "en-US", "en-US",
];
fn options(index: usize) -> NumberFormatOptions {
    let mut options = NumberFormatOptions {
        style: NumberStyle::Currency,
        currency: Some(["USD", "JPY", "KWD", "USD", "USD", "USD", "CAD", "USD"][index].into()),
        ..Default::default()
    };
    match index {
        0 | 1 => {}
        2 | 5 => options.currency_display = NumberCurrencyDisplay::Code,
        3 => {
            options.currency_display = NumberCurrencyDisplay::Name;
            options.maximum_fraction_digits = Some(0);
        }
        4 => options.currency_sign = NumberCurrencySign::Accounting,
        6 => options.currency_display = NumberCurrencyDisplay::NarrowSymbol,
        7 => options.maximum_significant_digits = Some(3),
        _ => unreachable!("eight configured cases"),
    }
    options
}

fn main() -> anyhow::Result<()> {
    matrix::launch(matrix::Profile {
        name: "progress-currency",
        title: "Native Progress currency formats",
        heading: "Progress · currency formats",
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
