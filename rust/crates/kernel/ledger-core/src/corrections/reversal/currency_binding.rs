//! Each mirror line is in the same currency as its original line, with no conversion.

use crate::model::line::Line;

pub fn same_currency(original: &Line, mirror: &Line) -> bool {
    original.currency == mirror.currency
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::line;

    #[test]
    fn a_mirror_in_another_currency_does_not_bind() {
        let mut euro = line("1", "cash", "0", "5");
        euro.currency = "EUR".into();
        assert!(same_currency(
            &line("1", "cash", "5", "0"),
            &line("1", "cash", "0", "5")
        ));
        assert!(!same_currency(&line("1", "cash", "5", "0"), &euro));
    }
}
