//! Catching up: the missing intervals since the last qualified cursor are found, and each gets its own stable intent.
//! They are never lumped into one untraceable amount.

pub fn missing_intervals(all: &[&str], cursor: Option<&str>) -> Vec<String> {
    all.iter()
        .filter(|period| cursor.is_none_or(|last| **period > last))
        .map(|period| format!("intent:{period}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_missing_month_gets_its_own_intent() {
        assert_eq!(
            missing_intervals(&["2026-11", "2026-12", "2027-01"], Some("2026-11")),
            vec!["intent:2026-12".to_string(), "intent:2027-01".to_string()]
        );
    }
}
