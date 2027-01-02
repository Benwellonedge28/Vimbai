//! Drill-down: a reported total opens onto the immutable source effects behind it, as they stood at the report's cutoff,
//! and only those the reader may see. A receipt that arrived after the cutoff does not appear in an old report.

use vimbai_common::Money;

pub struct Effect {
    pub id: String,
    pub book: String,
    pub recorded_on: String,
    pub amount: Money,
}

pub fn drill<'a>(
    effects: &'a [Effect],
    line_sources: &[&str],
    book: &str,
    cutoff: &str,
) -> Vec<&'a Effect> {
    effects
        .iter()
        .filter(|effect| {
            line_sources.contains(&effect.id.as_str())
                && effect.book == book
                && effect.recorded_on.as_str() <= cutoff
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(id: &str, on: &str, amount: &str) -> Effect {
        Effect {
            id: id.into(),
            book: "book-b".into(),
            recorded_on: on.into(),
            amount: Money::parse(amount).unwrap(),
        }
    }

    #[test]
    fn a_published_total_traces_to_its_parts_at_the_cutoff() {
        let effects = vec![
            effect("e1", "2027-01-10", "50"),
            effect("e2", "2027-01-20", "35"),
            effect("e3", "2027-02-03", "15"),
        ];
        let parts = drill(&effects, &["e1", "e2", "e3"], "book-b", "2027-01-31");
        let total = parts
            .iter()
            .fold(Money::zero(), |sum, effect| sum.plus(&effect.amount));
        assert_eq!(total, Money::parse("85").unwrap());
        assert!(drill(&effects, &["e1"], "book-c", "2027-01-31").is_empty());
    }
}
