//! The accounts that could answer a request, each with why, in a stable order: by account number, so paging through them never
//! changes which comes first.

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Candidate {
    pub number: String,
    pub name: String,
    pub reason: String,
}

pub fn ordered(mut found: Vec<Candidate>) -> Vec<Candidate> {
    found.sort_by(|one, two| {
        one.number
            .cmp(&two.number)
            .then(one.reason.cmp(&two.reason))
    });
    found.dedup_by(|one, two| one.number == two.number);
    found
}

/// One page of candidates after `after`, at most `limit`.
pub fn page(found: &[Candidate], after: Option<&str>, limit: usize) -> Vec<Candidate> {
    found
        .iter()
        .filter(|one| after.is_none_or(|place| one.number.as_str() > place))
        .take(limit)
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(number: &str) -> Candidate {
        Candidate {
            number: number.into(),
            name: String::new(),
            reason: "role".into(),
        }
    }

    #[test]
    fn candidates_page_in_one_order_without_repeats() {
        let found = ordered(vec![
            candidate("6620"),
            candidate("6610"),
            candidate("6610"),
        ]);
        assert_eq!(found.len(), 2);
        assert_eq!(page(&found, None, 1)[0].number, "6610");
        assert_eq!(page(&found, Some("6610"), 1)[0].number, "6620");
    }
}
