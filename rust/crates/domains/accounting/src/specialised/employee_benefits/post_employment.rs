//! Post-employment benefits: the accepted plan and measurement revisions are used, with plan assets and obligations kept
//! apart rather than netted at source.

use vimbai_common::Money;

pub struct Plan {
    pub revision: u32,
    pub obligation: Money,
    pub assets: Money,
}

/// The net position shown, while both gross figures stay on the plan.
pub fn net(plan: &Plan) -> Money {
    plan.obligation.minus(&plan.assets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gross_figures_stay_on_the_plan() {
        let plan = Plan {
            revision: 3,
            obligation: Money::parse("9000").unwrap(),
            assets: Money::parse("7000").unwrap(),
        };
        assert_eq!(net(&plan), Money::parse("2000").unwrap());
        assert_eq!(plan.assets, Money::parse("7000").unwrap());
    }
}
