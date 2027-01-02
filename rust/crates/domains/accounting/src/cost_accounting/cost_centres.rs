//! Cost centres: the approved organisational grouping in force on a date. A reorganisation keeps the original ids.

pub struct Centre {
    pub id: String,
    pub from: String,
    pub until: Option<String>,
    pub successor: Option<String>,
}

pub fn effective<'a>(centres: &'a [Centre], id: &str, on: &str) -> Option<&'a Centre> {
    centres.iter().find(|centre| {
        centre.id == id
            && centre.from.as_str() <= on
            && centre.until.as_deref().is_none_or(|until| on < until)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_id_still_reads_for_its_own_dates() {
        let centres = vec![Centre {
            id: "cc-10".into(),
            from: "2025-01-01".into(),
            until: Some("2027-01-01".into()),
            successor: Some("cc-20".into()),
        }];
        assert!(effective(&centres, "cc-10", "2026-06-30").is_some());
        assert!(effective(&centres, "cc-10", "2027-02-01").is_none());
    }
}
