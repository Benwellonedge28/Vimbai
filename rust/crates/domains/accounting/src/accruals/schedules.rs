//! Accrual schedules: disjoint half-open windows, each with an explicit start, end and policy revision. A calendar boundary
//! is not evidence that anything was paid.

#[derive(Debug, PartialEq, Eq)]
pub struct Window {
    pub from: String,
    pub until: String,
    pub policy_revision: u32,
}

/// Monthly windows `[first of month, first of next month)` from `year`/`month` for `count` months.
pub fn monthly(year: i32, month: u32, count: u32, policy_revision: u32) -> Vec<Window> {
    let start = |offset: u32| {
        let index = month - 1 + offset;
        format!("{}-{:02}-01", year + (index / 12) as i32, index % 12 + 1)
    };
    (0..count)
        .map(|offset| Window {
            from: start(offset),
            until: start(offset + 1),
            policy_revision,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_meet_without_overlapping() {
        let windows = monthly(2026, 11, 3, 2);
        assert_eq!(windows[0].from, "2026-11-01");
        assert_eq!(windows[1].from, "2026-12-01");
        assert_eq!(windows[2].until, "2027-02-01");
        assert!(windows.windows(2).all(|pair| pair[0].until == pair[1].from));
    }
}
