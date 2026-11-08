use super::*;
use crate::number_format::{NumberFormatter, NumberLocale, NumberSignDisplay};

fn options(unit: &str, display: NumberUnitDisplay) -> NumberFormatOptions {
    NumberFormatOptions {
        style: NumberStyle::Unit,
        unit: Some(unit.into()),
        unit_display: display,
        ..Default::default()
    }
}
fn format(locale: &str, unit: &str, display: NumberUnitDisplay, value: f64) -> String {
    NumberFormatter::new(&NumberLocale::from(locale), &options(unit, display))
        .unwrap()
        .format(value)
}
#[test]
fn sanctioned_simple_units_and_exactly_one_sanctioned_pair_are_validated() {
    for numerator in data::SIMPLE {
        assert!(Spec::resolve(&options(numerator, Default::default())).is_ok());
        for denominator in data::SIMPLE {
            assert!(
                Spec::resolve(&options(
                    &format!("{numerator}-per-{denominator}"),
                    Default::default()
                ))
                .is_ok()
            );
        }
    }
    for value in [
        "",
        "Meter",
        "meters",
        " meter",
        "meter ",
        "meter-per-",
        "-per-meter",
        "meter-per-second-per-hour",
        "square-meter",
        "bitcoin",
        "meter/second",
    ] {
        for style in [
            NumberStyle::Decimal,
            NumberStyle::Percent,
            NumberStyle::Currency,
            NumberStyle::Unit,
        ] {
            let mut o = options(value, Default::default());
            o.style = style;
            assert!(Spec::resolve(&o).is_err(), "{value}/{style:?}");
        }
    }
    assert!(
        Spec::resolve(&NumberFormatOptions {
            style: NumberStyle::Unit,
            ..Default::default()
        })
        .is_err()
    );
    assert!(
        Spec::resolve(&NumberFormatOptions::default())
            .unwrap()
            .is_none()
    );
}
#[test]
fn unit_percent_does_not_apply_percent_scaling_and_never_converts_units() {
    use NumberUnitDisplay::*;
    assert_eq!(format("en", "percent", Long, 0.5), "0.5 percent");
    assert_eq!(format("en", "percent", Short, 12.5), "12.5%");
    assert_eq!(format("en", "meter", Narrow, 1234.5), "1,234.5m");
    assert_eq!(format("en", "meter", Long, 1.), "1 meter");
    assert_eq!(format("en", "meter", Long, 2.), "2 meters");
    assert_eq!(format("en", "meter-per-second", Short, 1.), "1 m/s");
    assert_eq!(
        format("en", "byte-per-second", Long, 2.),
        "2 bytes per second"
    );
    assert_eq!(
        format("en", "meter-per-meter", Long, 2.),
        "2 meters per meter"
    );
}
#[test]
fn visible_rounded_digits_choose_plural_and_omitted_numeric_slots_omit_sign() {
    let mut o = options("meter", NumberUnitDisplay::Long);
    o.minimum_fraction_digits = Some(1);
    let formatter = NumberFormatter::new(&"en".into(), &o).unwrap();
    assert_eq!(formatter.format(1.), "1.0 meters");
    o.minimum_fraction_digits = None;
    o.maximum_fraction_digits = Some(0);
    assert_eq!(
        NumberFormatter::new(&"en".into(), &o).unwrap().format(1.01),
        "1 meter"
    );
    o.sign_display = NumberSignDisplay::Always;
    let formatter = NumberFormatter::new(&"ar".into(), &o).unwrap();
    assert_eq!(formatter.format(-1.), "متر");
    assert_eq!(formatter.format(1.), "متر");
}
#[test]
fn all_resolved_locales_have_every_sanctioned_unit_and_width() {
    for (locale, widths) in data::LOCALES {
        for (set, _) in widths {
            for unit in data::SIMPLE {
                let i = data::NAMES.binary_search(unit).unwrap();
                let record = &data::RECORDS[data::SETS[*set][i] as usize];
                assert!(!record.forms[5].is_empty(), "{locale}/{unit}");
            }
        }
        let formatter = NumberFormatter::new(
            &NumberLocale::from(*locale),
            &options("meter", NumberUnitDisplay::Long),
        )
        .unwrap();
        assert!(!formatter.format(2.).is_empty(), "{locale}");
    }
}
#[test]
fn special_values_and_negative_zero_keep_numeric_policy_without_fake_plural_operands() {
    let formatter =
        NumberFormatter::new(&"en".into(), &options("meter", NumberUnitDisplay::Long)).unwrap();
    for (value, expected) in [
        (-0.0, "-0 meters"),
        (f64::NAN, "NaN meters"),
        (f64::INFINITY, "∞ meters"),
        (f64::NEG_INFINITY, "-∞ meters"),
    ] {
        assert_eq!(formatter.format(value), expected);
    }
}
