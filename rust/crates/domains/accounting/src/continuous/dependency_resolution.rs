//! Resolving dependencies: producer evidence is found by explicit id and version. Waiting for a producer is not a failed
//! posting.

#[derive(Debug, PartialEq, Eq)]
pub enum Dependency {
    Ready(String),
    Waiting(String),
}

pub fn resolve(available: &[(&str, u64)], producer: &str, version: u64) -> Dependency {
    if available
        .iter()
        .any(|(held, held_version)| *held == producer && *held_version == version)
    {
        Dependency::Ready(format!("{producer}@{version}"))
    } else {
        Dependency::Waiting(format!("{producer}@{version}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_version_waits() {
        assert_eq!(
            resolve(&[("payroll", 3)], "payroll", 3),
            Dependency::Ready("payroll@3".into())
        );
        assert_eq!(
            resolve(&[("payroll", 2)], "payroll", 3),
            Dependency::Waiting("payroll@3".into())
        );
    }
}
