//! The actions a Book's menu offers: only those available to this person in this Book now.

use crate::capabilities::availability::Availability;

pub fn entries(answers: &[(String, Availability)]) -> Vec<&str> {
    answers
        .iter()
        .filter(|(_, answer)| answer.is_available())
        .map(|(name, _)| name.as_str())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unavailable_action_is_not_offered() {
        let answers = [
            ("invoices".to_string(), Availability::Available),
            (
                "payroll".to_string(),
                Availability::NotEntitled("plan".into()),
            ),
        ];
        assert_eq!(entries(&answers), ["invoices"]);
    }
}
