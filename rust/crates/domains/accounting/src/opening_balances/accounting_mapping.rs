//! Mapping the accounting meaning of a source amount: its basis, currency and policy classification are mapped explicitly.
//! Two amounts being equal does not make them the same thing.

pub struct Mapped<'a> {
    pub basis: &'a str,
    pub currency: &'a str,
    pub classification: &'a str,
}

pub fn same_meaning(source: &Mapped, target: &Mapped, _amounts_equal: bool) -> bool {
    source.basis == target.basis
        && source.currency == target.currency
        && source.classification == target.classification
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_amounts_do_not_qualify() {
        let source = Mapped {
            basis: "cost",
            currency: "USD",
            classification: "inventory",
        };
        let target = Mapped {
            basis: "fair value",
            currency: "USD",
            classification: "inventory",
        };
        assert!(!same_meaning(&source, &target, true));
    }
}
