//! A balance someone kept rather than read, such as a cached figure, said to be derived and never taken for the journal's own.

use vimbai_common::Money;

use crate::foundation::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derived {
    pub amount: Money,
    /// What it was derived from, in the keeper's words.
    pub basis: String,
    pub grade: Grade,
}

impl Derived {
    pub fn kept(amount: Money, basis: &str) -> Self {
        Self {
            amount,
            basis: basis.to_owned(),
            grade: Grade::Partial,
        }
    }
}
