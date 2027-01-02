//! Ageing buckets: disjoint intervals. An item due on the cutoff day is current; the day after the due date starts the
//! first overdue bucket. Past the last boundary is the terminal bucket, and an item with no date is undated.

pub fn bucket(days_past_due: Option<i64>, boundaries: &[i64]) -> String {
    let Some(days) = days_past_due else {
        return "undated".into();
    };
    if days <= 0 {
        return "current".into();
    }
    let mut lower = 1;
    for boundary in boundaries {
        if days <= *boundary {
            return format!("{lower}-{boundary}");
        }
        lower = boundary + 1;
    }
    format!("over {}", boundaries.last().copied().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_due_date_is_current() {
        assert_eq!(bucket(Some(0), &[10, 20]), "current");
        assert_eq!(bucket(Some(1), &[10, 20]), "1-10");
        assert_eq!(bucket(Some(25), &[10, 20]), "over 20");
        assert_eq!(bucket(None, &[10, 20]), "undated");
    }
}
