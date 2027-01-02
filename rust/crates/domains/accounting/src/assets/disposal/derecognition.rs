//! Derecognition on disposal: an approved disposal of an asset or component produces a linked removal that keeps the
//! historical cost and the accumulated charges visible.

use vimbai_common::Money;

#[derive(Debug, PartialEq, Eq)]
pub struct Removal {
    pub asset: String,
    pub cost_removed: Money,
    pub accumulated_removed: Money,
}

pub fn remove(
    asset: &str,
    cost: &Money,
    accumulated: &Money,
    approved: bool,
) -> Result<Removal, String> {
    if !approved {
        return Err("The disposal has not been approved.".into());
    }
    Ok(Removal {
        asset: asset.into(),
        cost_removed: cost.clone(),
        accumulated_removed: accumulated.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_removal_keeps_cost_and_charges_apart() {
        let money = |text: &str| Money::parse(text).unwrap();
        let removal = remove("A1", &money("120"), &money("100"), true).unwrap();
        assert_eq!(
            (removal.cost_removed, removal.accumulated_removed),
            (money("120"), money("100"))
        );
        assert!(remove("A1", &money("120"), &money("100"), false).is_err());
    }
}
