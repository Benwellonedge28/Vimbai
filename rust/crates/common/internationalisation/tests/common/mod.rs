//! What the test files share.

use vimbai_internationalisation::locales::{LocaleId, LocaleRegistry, NumberSymbols};
use vimbai_internationalisation::Figure;

pub fn tag(text: &str) -> LocaleId {
    LocaleId::read(text).expect("a tag")
}

pub fn figure(text: &str) -> Figure {
    Figure::read(text).expect("a number")
}

pub fn symbols(text: &str) -> NumberSymbols {
    LocaleRegistry::bundled()
        .numbers(&tag(text))
        .expect("symbols")
        .clone()
}
