//! Figures prepared on different bases, such as cash and accrual, are not combined. Combining needs them on one basis.

use crate::foundation::errors::LedgerError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecognitionBasis {
    Accrual,
    Cash,
    Modified,
}

pub fn combinable(
    first: RecognitionBasis,
    second: RecognitionBasis,
) -> Result<RecognitionBasis, LedgerError> {
    if first == second {
        Ok(first)
    } else {
        Err(LedgerError::IncomparableCut)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cash_and_accrual_figures_are_not_combined() {
        assert_eq!(
            combinable(RecognitionBasis::Cash, RecognitionBasis::Cash),
            Ok(RecognitionBasis::Cash)
        );
        assert!(combinable(RecognitionBasis::Cash, RecognitionBasis::Accrual).is_err());
    }
}
