//! Configure evidence freshness and exception eligibility for each required control.

use std::num::NonZeroU64;

use serde::Serialize;

use super::Control;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Requirement {
    pub control: Control,
    pub maximum_evidence_age: NonZeroU64,
    pub maximum_exception_duration: Option<NonZeroU64>,
}
