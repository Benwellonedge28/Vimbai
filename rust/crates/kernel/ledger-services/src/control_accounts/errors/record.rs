//! A break: its id, the control account, what was seen and what was expected, and when it was first seen. The first observation stays
//! as it was.

use vimbai_common::Money;

use crate::control_accounts::classifications::error_type::ErrorType;
use crate::control_accounts::reference::ControlRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Pending,
    Resolved,
    WrittenOff,
}

impl Status {
    pub fn of(word: &str) -> Option<Self> {
        match word {
            "pending" => Some(Self::Pending),
            "resolved" => Some(Self::Resolved),
            "written_off" => Some(Self::WrittenOff),
            _ => None,
        }
    }

    pub fn open(&self) -> bool {
        *self == Self::Pending
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BreakRecord {
    pub id: String,
    pub control: ControlRef,
    pub kind: ErrorType,
    pub observed: Money,
    pub expected: Money,
    pub first_seen: String,
    pub status: Status,
    pub edition: u64,
}
