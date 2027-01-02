//! Movement schedules: each schedule lists the source movements that make up a reported flow, exactly those reported and
//! at the same cut.

use vimbai_common::Money;

pub fn schedule<'a>(
    movements: &'a [(String, String, Money)],
    reported: &[&str],
    cutoff: &str,
) -> Vec<&'a (String, String, Money)> {
    movements
        .iter()
        .filter(|(id, on, _)| reported.contains(&id.as_str()) && on.as_str() <= cutoff)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_schedule_holds_exactly_the_reported_movements() {
        let money = |text: &str| Money::parse(text).unwrap();
        let movements = vec![
            ("m1".to_string(), "2027-01-10".to_string(), money("50")),
            ("m2".to_string(), "2027-02-02".to_string(), money("35")),
        ];
        assert_eq!(schedule(&movements, &["m1", "m2"], "2027-01-31").len(), 1);
    }
}
