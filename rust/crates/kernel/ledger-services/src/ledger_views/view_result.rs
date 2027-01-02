//! A view's answer: the value, the grade asked and the grade read, and the cut.

use crate::foundation::results::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewResult<T> {
    pub value: T,
    pub asked: Grade,
    pub read: Grade,
    pub cut: u64,
}
