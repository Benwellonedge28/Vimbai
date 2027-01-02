//! The overall trust in a package: verified only when every required check passed; otherwise the first that did not is
//! named.

use super::Check;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trust {
    Verified,
    NotVerified { failed: &'static str },
}

pub fn trust(checks: &[Check]) -> Trust {
    match checks.iter().find(|check| !check.passed) {
        Some(check) => Trust::NotVerified { failed: check.name },
        None if checks.is_empty() => Trust::NotVerified { failed: "none_run" },
        None => Trust::Verified,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_failed_check_withholds_verification() {
        let ok = Check {
            name: "format",
            passed: true,
            detail: String::new(),
        };
        let bad = Check {
            name: "content",
            passed: false,
            detail: "x".into(),
        };
        assert_eq!(trust(std::slice::from_ref(&ok)), Trust::Verified);
        assert_eq!(trust(&[ok, bad]), Trust::NotVerified { failed: "content" });
        assert_eq!(trust(&[]), Trust::NotVerified { failed: "none_run" });
    }
}
