//! Asset recognition: approved criteria are checked against evidence of the resource and control. The acquisition date
//! and the date it became available for use are kept apart.

pub struct AssetFacts {
    pub control: bool,
    pub future_benefit: bool,
    pub acquired_on: String,
    pub available_on: Option<String>,
}

/// Recognise from the acquisition date; depreciation starts only from the available-for-use date.
pub fn recognise(facts: &AssetFacts) -> Result<(String, Option<String>), String> {
    if !(facts.control && facts.future_benefit) {
        return Err("The asset criteria are not met.".into());
    }
    Ok((facts.acquired_on.clone(), facts.available_on.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquisition_and_availability_are_separate_dates() {
        let facts = AssetFacts {
            control: true,
            future_benefit: true,
            acquired_on: "2027-01-05".into(),
            available_on: None,
        };
        assert_eq!(recognise(&facts).unwrap(), ("2027-01-05".to_string(), None));
        assert!(recognise(&AssetFacts {
            control: false,
            ..facts
        })
        .is_err());
    }
}
