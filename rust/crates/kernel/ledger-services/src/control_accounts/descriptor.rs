//! What a control account is: whose members it totals, of which kind, and whether it is in use on the day asked. It names the
//! subsidiary ledger but does not carry its members.

use crate::control_accounts::classifications::control_type::ControlType;
use crate::control_accounts::reference::ControlRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub control: ControlRef,
    pub kind: ControlType,
    /// The domain that keeps the members.
    pub owner: String,
    pub active: bool,
}
