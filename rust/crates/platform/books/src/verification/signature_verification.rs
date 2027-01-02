//! Checking signatures: a verifier's result counts only for the exact package and edition it names.

use super::Check;

pub fn check(package: &str, edition: u32, verifier_result: Option<(&str, u32, bool)>) -> Check {
    match verifier_result {
        Some((for_package, for_edition, true))
            if for_package == package && for_edition == edition =>
        {
            Check {
                name: "signatures",
                passed: true,
                detail: String::new(),
            }
        }
        Some((_, _, true)) => Check {
            name: "signatures",
            passed: false,
            detail: "The verification is for another package or edition.".into(),
        },
        _ => Check {
            name: "signatures",
            passed: false,
            detail: "No signature has been verified.".into(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_verification_for_another_edition_fails() {
        assert!(check("p", 2, Some(("p", 2, true))).passed);
        assert!(!check("p", 2, Some(("p", 1, true))).passed);
        assert!(!check("p", 2, None).passed);
    }
}
