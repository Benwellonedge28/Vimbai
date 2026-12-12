//! Record a notification outcome against the operator's retained response policy.

use serde::Serialize;

use super::{Checkpoint, Severity};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticePolicy {
    AlwaysRequireDispatch,
    CriticalRequireDispatch,
    RecordDecision,
}

impl NoticePolicy {
    pub(super) fn permits(self, receipt: Checkpoint, severity: Severity) -> bool {
        match receipt {
            Checkpoint::NoticeDispatched => true,
            Checkpoint::NoticeDecisionRecorded => match self {
                Self::AlwaysRequireDispatch => false,
                Self::CriticalRequireDispatch => severity != Severity::Critical,
                Self::RecordDecision => true,
            },
            _ => false,
        }
    }
}
