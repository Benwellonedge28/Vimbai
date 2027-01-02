//! Open items: the original invoice, its adjustments, the applications against it and the exact amount still due are kept
//! as separate records.

use vimbai_common::Money;

pub struct OpenItem {
    pub invoice: String,
    pub original: Money,
    pub adjustments: Vec<Money>,
    pub applications: Vec<(String, Money)>,
}

impl OpenItem {
    pub fn due(&self) -> Money {
        let adjusted = self
            .adjustments
            .iter()
            .fold(self.original.clone(), |sum, adjustment| {
                sum.plus(adjustment)
            });
        self.applications
            .iter()
            .fold(adjusted, |sum, (_, applied)| sum.minus(applied))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_due_amount_comes_from_the_records() {
        let money = |text: &str| Money::parse(text).unwrap();
        let mut item = OpenItem {
            invoice: "inv-1".into(),
            original: money("100"),
            adjustments: vec![],
            applications: vec![],
        };
        assert_eq!(item.due(), money("100"));
        item.applications.push(("rcp-1".into(), money("30")));
        assert_eq!(item.due(), money("70"));
        assert_eq!(item.original, money("100"));
    }
}
