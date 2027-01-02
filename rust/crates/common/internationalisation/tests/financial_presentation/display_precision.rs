use vimbai_internationalisation::formatting::numbers::{format_number, Places};

use crate::common::{figure, symbols};

#[test]
fn a_number_rounded_for_show_is_marked_shortened_and_left_as_it_was() {
    let amount = figure("1.234567");
    let shown = format_number(&amount, &symbols("en"), Places::Rounded(2));
    assert_eq!(shown.text, "1.23");
    assert!(shown.dropped);
    assert_eq!(amount.to_string(), "1.234567");
    let up = format_number(&figure("-999.995"), &symbols("en"), Places::Rounded(2));
    assert_eq!(up.text, "-1,000.00");
}

#[test]
fn trailing_zeros_past_the_places_are_left_off_and_nothing_else_is() {
    assert_eq!(
        format_number(&figure("150.000000"), &symbols("en"), Places::AtLeast(2)).text,
        "150.00"
    );
    assert_eq!(
        format_number(&figure("150.0050"), &symbols("en"), Places::AtLeast(2)).text,
        "150.005"
    );
    assert_eq!(
        format_number(&figure("150"), &symbols("es"), Places::AtLeast(2)).text,
        "150,00"
    );
    assert_eq!(
        format_number(&figure("1234"), &symbols("es"), Places::Exact).text,
        "1234"
    );
    assert_eq!(
        format_number(&figure("12345"), &symbols("es"), Places::Exact).text,
        "12.345"
    );
}
