use vimbai_internationalisation::formatting::numbers::{format_number, Places};
use vimbai_internationalisation::parsing::numbers::read_number;

use crate::common::{figure, symbols};

#[test]
fn a_minus_sign_reads_back_as_the_same_negative_amount_and_minus_nothing_is_nothing() {
    let written = format_number(&figure("-1500.25"), &symbols("pt-PT"), Places::Exact);
    assert_eq!(written.text, "-1500,25");
    assert_eq!(
        read_number(&written.text, &symbols("pt-PT")).expect("read"),
        figure("-1500.25")
    );
    assert_eq!(
        read_number("\u{2212}1500,25", &symbols("pt-PT")).expect("read"),
        figure("-1500.25")
    );
    assert_eq!(
        format_number(&figure("-0.00"), &symbols("en"), Places::Exact).text,
        "0.00"
    );
}
