//! Cost accounting: the accounting reading of cost inputs. The source records belong to Costing and the arithmetic to
//! Calculations; this module takes neither over. An amount with no allocation or journal evidence is reported as itself,
//! with what happened downstream left unknown.

pub mod cost_centres;
pub mod cost_objects;
pub mod direct_costs;
pub mod indirect_costs;
pub mod methods;
pub mod overheads;
pub mod profit_centres;
pub mod variances;

/// What is known of a cost observation: its amount, and whether it was allocated or posted, where known.
#[derive(Debug, PartialEq, Eq)]
pub struct Reading {
    pub amount: vimbai_common::Money,
    pub allocated: Option<bool>,
    pub posted: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_downstream_evidence_stays_unknown() {
        let reading = Reading {
            amount: vimbai_common::Money::parse("20").unwrap(),
            allocated: None,
            posted: None,
        };
        assert_eq!((reading.allocated, reading.posted), (None, None));
    }
}
