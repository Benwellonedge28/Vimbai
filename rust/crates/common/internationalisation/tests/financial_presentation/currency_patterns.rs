use vimbai_internationalisation::formatting::monetary::format_amount;

use crate::common::{figure, symbols};

#[test]
fn an_amount_carries_its_code_where_the_language_puts_it_and_a_symbol_alone_is_no_currency() {
    let amount = figure("1234.5");
    assert_eq!(
        format_amount(&amount, "USD", 2, &symbols("en"))
            .expect("written")
            .text,
        "USD\u{A0}1,234.50"
    );
    assert_eq!(
        format_amount(&amount, "EUR", 2, &symbols("fr"))
            .expect("written")
            .text,
        "1\u{202F}234,50\u{A0}EUR"
    );
    assert_eq!(
        format_amount(&amount, "JPY", 0, &symbols("es"))
            .expect("written")
            .text,
        "1234,5\u{A0}JPY"
    );
    assert_eq!(
        format_amount(&figure("2.125"), "KWD", 3, &symbols("pt"))
            .expect("written")
            .text,
        "KWD\u{A0}2,125"
    );
    assert_eq!(
        format_amount(&figure("-5"), "USD", 2, &symbols("en"))
            .expect("written")
            .text,
        "-USD\u{A0}5.00"
    );
    assert_eq!(
        format_amount(&figure("-5"), "EUR", 2, &symbols("fr"))
            .expect("written")
            .text,
        "-5,00\u{A0}EUR"
    );
    assert!(format_amount(&amount, "$", 2, &symbols("en")).is_err());
}
