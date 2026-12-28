use vimbai_internationalisation::locales::LocaleRegistry;
use vimbai_internationalisation::parsing::numbers::{read_in_any, read_number};
use vimbai_internationalisation::InternationalisationError;

use crate::common::symbols;

#[test]
fn one_comma_two_three_four_needs_a_language() {
    let read = read_in_any("1,234", &LocaleRegistry::bundled());
    match read {
        Err(InternationalisationError::Ambiguous { readings, .. }) => {
            assert!(
                readings.contains(&"1234".to_owned()) && readings.contains(&"1.234".to_owned()),
                "{readings:?}"
            );
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        read_in_any("1234", &LocaleRegistry::bundled())
            .expect("one reading")
            .to_string(),
        "1234"
    );
}

#[test]
fn a_misplaced_separator_or_anything_left_over_is_refused() {
    for bad in [
        "1,23,4", "12,34", "1,234.5x", "1.234,5", "1,,234", " - 1", "1,234.",
    ] {
        assert!(read_number(bad, &symbols("en")).is_err(), "{bad}");
    }
    assert_eq!(
        read_number("12,34,567.8", &symbols("en-IN"))
            .expect("read")
            .to_string(),
        "1234567.8"
    );
    assert_eq!(
        read_number("1 234,5", &symbols("fr"))
            .expect("a typed space")
            .to_string(),
        "1234.5"
    );
}
