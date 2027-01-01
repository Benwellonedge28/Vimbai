//! A verification asked for: what, which checks, in which Book, at which cut, to which grade.

use crate::foundation::results::Grade;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationRequest {
    pub target: String,
    pub checks: Vec<String>,
    pub mandatory: Vec<String>,
    pub book: String,
    pub cut: u64,
    pub grade: Grade,
}
