//! Historical usage: every authorised period is searched for references, archived ones included. A search that timed out
//! means unknown, not unused.

#[derive(Debug, PartialEq, Eq)]
pub enum Usage {
    Used,
    Unused,
    Unknown,
}

pub fn usage(periods: &[Option<bool>]) -> Usage {
    if periods.contains(&Some(true)) {
        Usage::Used
    } else if periods.iter().any(Option::is_none) {
        Usage::Unknown
    } else {
        Usage::Unused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_is_unknown() {
        assert_eq!(usage(&[Some(false), None]), Usage::Unknown);
        assert_eq!(usage(&[Some(false), Some(true)]), Usage::Used);
        assert_eq!(usage(&[Some(false)]), Usage::Unused);
    }
}
