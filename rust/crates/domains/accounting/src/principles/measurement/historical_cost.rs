//! Historical cost: start from the qualified original cost and link capitalised additions and later adjustments to it.
//! The original is never overwritten with a current price.

use vimbai_common::Money;

pub struct CostRecord {
    pub original: Money,
    pub additions: Vec<(String, Money)>,
}

impl CostRecord {
    pub fn carrying(&self) -> Money {
        self.additions
            .iter()
            .fold(self.original.clone(), |sum, (_, amount)| sum.plus(amount))
    }

    pub fn add(&mut self, reference: &str, amount: Money) {
        self.additions.push((reference.to_owned(), amount));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_original_stays_and_additions_link_to_it() {
        let mut record = CostRecord {
            original: Money::parse("1000").unwrap(),
            additions: vec![],
        };
        record.add("upgrade-1", Money::parse("200").unwrap());
        assert_eq!(record.carrying(), Money::parse("1200").unwrap());
        assert_eq!(record.original, Money::parse("1000").unwrap());
    }
}
