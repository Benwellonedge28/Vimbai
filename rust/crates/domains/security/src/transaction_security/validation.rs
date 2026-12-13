//! Verify the financial command is within the signed and configured replica limits.

use vimbai_store::{read::refused, StoreError};

use crate::{
    offline_security::permissions::{
        lease::VerifiedLease, restrictions::LeaseRestrictions, scope::JournalOperation,
    },
    resource_security::budgets::ByteBudget,
};

use super::canonical_payload;

pub(crate) fn require_replica_command(
    lease: &VerifiedLease,
    limits: &LeaseRestrictions,
    operation: JournalOperation,
    command: &str,
) -> Result<(), StoreError> {
    if !lease.permits(operation)
        || !limits.allowed_operations.contains(&operation)
        || !ByteBudget::new(limits.command_bytes).contains(command.len())
    {
        return Err(refused("invalid signed offline journal command"));
    }
    canonical_payload::decode_object(command.as_bytes()).map(|_| ())
}
