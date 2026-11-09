use super::*;
use crate::number_format::NumberStyle;
#[test]
fn empty_and_absent_formats_are_distinct_and_scalar_thumbs_share_index_zero() {
    let mut reading = Reading::default();
    let locale = "en-US".into();
    reading.prepare(&locale, None, &[35.125], 2).unwrap();
    assert_eq!(reading.text(0), None);
    reading
        .prepare(&locale, Some(&NumberFormatOptions::default()), &[35.125], 2)
        .unwrap();
    assert_eq!(reading.text(0).as_deref(), Some("35.125"));
    assert_eq!(reading.text(1), reading.text(0));
    reading.prepare(&locale, None, &[35.125], 2).unwrap();
    assert_eq!(reading.text(1), None);
}
#[test]
fn options_validate_only_for_rendered_numeric_inputs() {
    let mut reading = Reading::default();
    let invalid = NumberFormatOptions {
        style: NumberStyle::Currency,
        ..Default::default()
    };
    reading
        .prepare(&"bad_locale".into(), Some(&invalid), &[], 0)
        .unwrap();
    reading
        .prepare(&"bad_locale".into(), Some(&invalid), &[], 2)
        .unwrap();
    assert_eq!(reading.text(0).as_deref(), Some(""));
    reading
        .prepare(&"bad_locale".into(), None, &[1.], 2)
        .unwrap();
    assert!(
        reading
            .prepare(&"bad_locale".into(), Some(&invalid), &[1.], 2)
            .is_err()
    );
}
#[test]
fn rejected_options_do_not_publish_partial_text_or_discard_the_valid_formatter() {
    let mut reading = Reading::default();
    let locale = "en-US".into();
    reading.prepare(&locale, None, &[1.125, 2.75], 2).unwrap();
    let before = reading.text.clone();
    let revision = reading.revision();
    let invalid = NumberFormatOptions {
        minimum_integer_digits: 0,
        ..Default::default()
    };
    assert!(
        reading
            .prepare(&locale, Some(&invalid), &[10., 20.], 2)
            .is_err()
    );
    assert_eq!(reading.text, before);
    assert_eq!(reading.revision(), revision);
    reading.prepare(&locale, None, &[1.125, 2.75], 2).unwrap();
    assert_eq!(reading.revision(), revision);
}
#[test]
fn signed_zero_and_retained_extra_thumbs_follow_the_official_value_index_rule() {
    let mut reading = Reading::default();
    let locale = "en-US".into();
    reading.prepare(&locale, None, &[-0., 0.], 3).unwrap();
    assert_eq!(
        reading.text,
        ["-0 start range", "0 end range", " end range"]
    );
    reading.prepare(&locale, None, &[0., -0.], 3).unwrap();
    assert_eq!(
        reading.text,
        ["0 start range", "-0 end range", " end range"]
    );
    reading
        .prepare(&locale, Some(&NumberFormatOptions::default()), &[4.], 3)
        .unwrap();
    assert_eq!(reading.text, ["4", "4", "4"]);
}
