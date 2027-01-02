//! The accounting basis: recognition and measurement on an accrual, cash or analytical basis is pinned. A view never mixes
//! them without saying so.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    Accrual,
    Cash,
    Analytical,
}

pub fn combine(bases: &[Basis]) -> Result<Basis, String> {
    match bases {
        [] => Err("No basis is stated.".into()),
        [first, rest @ ..] if rest.iter().all(|basis| basis == first) => Ok(*first),
        _ => Err("The figures are on different bases and cannot be combined.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bases_are_not_mixed() {
        assert_eq!(
            combine(&[Basis::Accrual, Basis::Accrual]).unwrap(),
            Basis::Accrual
        );
        assert!(combine(&[Basis::Accrual, Basis::Cash]).is_err());
    }
}
