//! Recognised amounts as measures: forecasts and unposted proposals stay out of committed views unless shown separately as
//! provisional. USD 10 recognised and USD 10 proposed are one committed row and one provisional row, not USD 20 committed.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub enum Row {
    Committed(Money),
    Provisional(Money),
}

pub fn rows(recognised: &[Money], proposed: &[Money]) -> Vec<Row> {
    recognised
        .iter()
        .cloned()
        .map(Row::Committed)
        .chain(proposed.iter().cloned().map(Row::Provisional))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proposals_are_not_committed() {
        let ten = Money::parse("10").unwrap();
        assert_eq!(
            rows(std::slice::from_ref(&ten), std::slice::from_ref(&ten)),
            vec![Row::Committed(ten.clone()), Row::Provisional(ten)]
        );
    }
}
