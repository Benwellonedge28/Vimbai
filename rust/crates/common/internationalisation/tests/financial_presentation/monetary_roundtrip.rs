use vimbai_internationalisation::parsing::numbers::read_number;

use crate::common::symbols;

#[test]
fn the_same_amount_written_in_english_and_in_portuguese_reads_as_one_amount() {
    let english = read_number("1,234.50", &symbols("en")).expect("read");
    let portuguese = read_number("1.234,50", &symbols("pt")).expect("read");
    let mexican = read_number("1,234.50", &symbols("es-MX")).expect("read");
    assert_eq!(english, portuguese);
    assert_eq!(english, mexican);
}
