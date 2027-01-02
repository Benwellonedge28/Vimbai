use vimbai_internationalisation::formatting::numbers::{format_number, Places};
use vimbai_internationalisation::parsing::numbers::read_number;

use crate::common::{figure, symbols};

#[test]
fn a_tiny_number_is_written_and_read_back_unchanged_in_every_language() {
    for one in ["en", "fr", "pt", "pt-PT", "es", "es-MX", "en-IN"] {
        let written = format_number(&figure("0.0000001"), &symbols(one), Places::AtLeast(2));
        assert!(!written.dropped);
        let read = read_number(&written.text, &symbols(one)).expect("read back");
        assert_eq!(read.to_string(), "0.0000001", "{one}: {}", written.text);
    }
}
