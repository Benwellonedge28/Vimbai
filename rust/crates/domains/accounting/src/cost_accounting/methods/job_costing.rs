//! Job costing: approved material, labour and overhead for one job revision. Finishing the work and publishing its cost
//! are independent.

use vimbai_common::Money;

pub fn job_cost(material: &Money, labour: &Money, overhead: &Money) -> Money {
    material.plus(labour).plus(overhead)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_job_adds_its_three_parts() {
        let money = |text: &str| Money::parse(text).unwrap();
        assert_eq!(
            job_cost(&money("40"), &money("25"), &money("10")),
            money("75")
        );
    }
}
