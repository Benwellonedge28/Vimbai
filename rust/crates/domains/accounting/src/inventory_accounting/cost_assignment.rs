//! Assigning cost: the governed Costing method is selected and what Costing returns is checked. The costing engine itself is
//! not duplicated here. A method named with no issue evidence leaves the cost result unknown.

pub mod fifo;
pub mod specific_identification;
pub mod weighted_average;

#[derive(Debug, PartialEq, Eq)]
pub enum Assigned {
    Known(vimbai_common::Money),
    Unknown { method: String },
}

pub fn assigned(method: &str, costing_result: Option<vimbai_common::Money>) -> Assigned {
    costing_result.map_or_else(
        || Assigned::Unknown {
            method: method.into(),
        },
        Assigned::Known,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_issue_evidence_leaves_the_cost_unknown() {
        assert_eq!(
            assigned("FIFO", None),
            Assigned::Unknown {
                method: "FIFO".into()
            }
        );
    }
}
