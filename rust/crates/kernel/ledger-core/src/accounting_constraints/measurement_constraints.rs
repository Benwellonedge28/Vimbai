//! A measurement, such as a fair value, with its exact figure, its unit, its basis and the edition of the rules it was made under. An
//! adjustment to it is a second record, never a change to the first.

use vimbai_common::Money;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Measurement {
    pub value: Money,
    pub unit: String,
    pub basis: String,
    pub edition: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Adjusted {
    pub original: Measurement,
    pub adjustment: Money,
    pub reason: String,
}

impl Adjusted {
    pub fn value(&self) -> Money {
        self.original.value.plus(&self.adjustment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adjustment_is_kept_beside_the_measurement_it_changes() {
        let original = Measurement {
            value: Money::parse("1000").unwrap(),
            unit: "USD".into(),
            basis: "fair value".into(),
            edition: 1,
        };
        let adjusted = Adjusted {
            original: original.clone(),
            adjustment: Money::parse("-50").unwrap(),
            reason: "impairment".into(),
        };
        assert_eq!(adjusted.value(), Money::parse("950").unwrap());
        assert_eq!(adjusted.original, original);
    }
}
