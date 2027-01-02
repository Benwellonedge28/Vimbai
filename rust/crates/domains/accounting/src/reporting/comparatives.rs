//! Comparatives: the original and any restated version are both pinned with their period and basis. An approved earlier
//! comparative is never overwritten.

use std::collections::BTreeMap;

use vimbai_common::Money;

#[derive(Default)]
pub struct Comparatives(BTreeMap<(String, String, u32), Money>);

impl Comparatives {
    pub fn pin(
        &mut self,
        period: &str,
        basis: &str,
        version: u32,
        amount: Money,
    ) -> Result<(), String> {
        let key = (period.to_owned(), basis.to_owned(), version);
        if self.0.contains_key(&key) {
            return Err(format!(
                "{period} version {version} is already approved; a restatement is a new version."
            ));
        }
        self.0.insert(key, amount);
        Ok(())
    }

    pub fn version(&self, period: &str, basis: &str, version: u32) -> Option<&Money> {
        self.0.get(&(period.to_owned(), basis.to_owned(), version))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_restatement_sits_beside_the_original() {
        let mut comparatives = Comparatives::default();
        comparatives
            .pin("2026", "accrual", 1, Money::parse("85").unwrap())
            .unwrap();
        assert!(comparatives
            .pin("2026", "accrual", 1, Money::parse("80").unwrap())
            .is_err());
        comparatives
            .pin("2026", "accrual", 2, Money::parse("80").unwrap())
            .unwrap();
        assert_eq!(
            comparatives.version("2026", "accrual", 1),
            Some(&Money::parse("85").unwrap())
        );
    }
}
