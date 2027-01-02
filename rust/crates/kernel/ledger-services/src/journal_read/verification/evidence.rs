//! Evidence a read carries is taken only when it speaks to the same Book at the same edition, by the ledger kernel's own test.

use vimbai_ledger_core::foundation::evidence::EvidenceRef;
use vimbai_ledger_core::foundation::versions::StateEdition;

use crate::foundation::{ServiceError, ServiceScope};

pub fn accept<'a>(
    evidence: &'a EvidenceRef,
    scope: &ServiceScope,
    edition: u64,
) -> Result<&'a EvidenceRef, ServiceError> {
    Ok(evidence.for_target(&scope.ledger(), StateEdition(edition))?)
}
