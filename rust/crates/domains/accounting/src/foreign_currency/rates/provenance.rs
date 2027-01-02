//! Rate provenance: the publisher, the observation time, the pair's direction and the revision travel with each rate. An
//! inverted or derived rate keeps its lineage.

use vimbai_common::Money;

use super::Rate;

pub fn invert(rate: &Rate) -> (Rate, String) {
    let inverted = Rate {
        from: rate.to.clone(),
        to: rate.from.clone(),
        value: Money::from_i64(1).over(&rate.value).round_half_up(8),
        ..rate.clone()
    };
    (
        inverted,
        format!(
            "inverse of {}/{} from {} rev {}",
            rate.from, rate.to, rate.publisher, rate.revision
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::super::rate;
    use super::*;

    #[test]
    fn an_inverted_rate_keeps_its_lineage() {
        let (inverted, lineage) = invert(&rate("initial", "2027-01-05", "1.25", 1));
        assert_eq!(
            (inverted.from.as_str(), inverted.to.as_str()),
            ("USD", "EUR")
        );
        assert_eq!(inverted.value, Money::parse("0.8").unwrap());
        assert!(lineage.contains("central bank"));
    }
}
