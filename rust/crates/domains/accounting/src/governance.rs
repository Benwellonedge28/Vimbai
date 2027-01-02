//! Accounting governance: the policy and evidence rules around accounting work. It grants no permission and does not audit
//! itself. One actor changing a record's label to get round a required second decision is refused; a label, or the
//! arithmetic coming out right, gives nobody authority.

pub mod accounting_permissions;
pub mod approval_requirements;
pub mod audit_requirements;
pub mod evidence_requirements;
pub mod exceptional_transactions;
pub mod materiality_controls;
pub mod policy_changes;
pub mod restricted_periods;
pub mod segregation_of_duties;
