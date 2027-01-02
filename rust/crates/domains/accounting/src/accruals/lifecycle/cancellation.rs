//! Cancelling an accrual schedule: an unposted schedule is cancelled with no money moving. Anything already posted needs a
//! linked correction.

#[derive(Debug, PartialEq, Eq)]
pub enum Cancel {
    Cancelled,
    NeedsCorrection(Vec<String>),
}

pub fn cancel(posted_slices: &[&str]) -> Cancel {
    if posted_slices.is_empty() {
        Cancel::Cancelled
    } else {
        Cancel::NeedsCorrection(
            posted_slices
                .iter()
                .map(|slice| (*slice).to_owned())
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn posted_slices_need_corrections() {
        assert_eq!(cancel(&[]), Cancel::Cancelled);
        assert_eq!(cancel(&["s1"]), Cancel::NeedsCorrection(vec!["s1".into()]));
    }
}
