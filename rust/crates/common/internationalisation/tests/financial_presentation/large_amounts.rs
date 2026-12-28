use vimbai_internationalisation::formatting::numbers::{format_number, Places};
use vimbai_internationalisation::parsing::numbers::read_number;

use crate::common::{figure, symbols};

#[test]
fn a_twenty_one_digit_amount_keeps_every_digit_in_two_languages_and_reads_back_the_same() {
    let amount = figure("123456789012345678901.550001");
    let english = format_number(&amount, &symbols("en"), Places::Exact);
    let french = format_number(&amount, &symbols("fr"), Places::Exact);
    assert_eq!(english.text, "123,456,789,012,345,678,901.550001");
    assert_eq!(
        french.text,
        "123\u{202F}456\u{202F}789\u{202F}012\u{202F}345\u{202F}678\u{202F}901,550001"
    );
    assert_eq!(
        read_number(&english.text, &symbols("en")).expect("read"),
        amount
    );
    assert_eq!(
        read_number(&french.text, &symbols("fr")).expect("read"),
        amount
    );
}

#[test]
fn a_forty_digit_amount_is_written_whole() {
    let amount = figure("1234567890123456789012345678901234567890.01");
    let written = format_number(&amount, &symbols("en-IN"), Places::Exact);
    assert_eq!(
        written.text.chars().filter(char::is_ascii_digit).count(),
        42
    );
    assert_eq!(
        read_number(&written.text, &symbols("en-IN")).expect("read"),
        amount
    );
}
