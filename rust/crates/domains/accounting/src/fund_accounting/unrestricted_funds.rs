//! Unrestricted funds: a fund is unrestricted only when that is verified. A missing or unverified restriction field does
//! not make it so.

#[derive(Debug, PartialEq, Eq)]
pub enum Restriction {
    Restricted,
    Unrestricted,
    Unknown,
}

pub fn restriction(field: Option<bool>, verified: bool) -> Restriction {
    match (field, verified) {
        (Some(true), true) => Restriction::Restricted,
        (Some(false), true) => Restriction::Unrestricted,
        _ => Restriction::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absent_is_not_unrestricted() {
        assert_eq!(restriction(None, true), Restriction::Unknown);
        assert_eq!(restriction(Some(false), false), Restriction::Unknown);
        assert_eq!(restriction(Some(false), true), Restriction::Unrestricted);
    }
}
