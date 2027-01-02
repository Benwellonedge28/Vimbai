//! Knowledge time: when reliable evidence was obtained. What had not been observed before then stays unknown for earlier
//! views.

pub fn known_at<'a>(acquired: &[(&'a str, &str)], cut: &str) -> Vec<&'a str> {
    acquired
        .iter()
        .filter(|(_, when)| *when <= cut)
        .map(|(fact, _)| *fact)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unobserved_facts_are_unknown() {
        let acquired = [("bank-fee", "2027-01-10")];
        assert!(known_at(&acquired, "2027-01-09").is_empty());
    }
}
