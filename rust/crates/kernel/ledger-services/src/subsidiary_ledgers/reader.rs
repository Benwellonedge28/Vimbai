//! A subsidiary ledger as its keeper gives it: each member's balance by currency at a cut, and whether the keeper gave every member.
//! A keeper that could not be read is unavailable, never an empty ledger.

use std::collections::BTreeMap;

use vimbai_common::Money;

use crate::foundation::completeness::Completeness;
use crate::foundation::ServiceError;
use crate::subsidiary_ledgers::reference::SubledgerRef;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub control_account: String,
    /// Balance by currency, on the control account's side.
    pub balances: BTreeMap<String, Money>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subledger {
    pub reference: SubledgerRef,
    pub cut: u64,
    pub members: Vec<Member>,
    pub coverage: Completeness,
}

/// What a domain offers to be read as a subsidiary ledger.
pub trait SubledgerPort {
    fn read(&self, reference: &SubledgerRef) -> Result<Subledger, ServiceError>;
}

pub fn read(
    port: Option<&dyn SubledgerPort>,
    reference: &SubledgerRef,
) -> Result<Subledger, ServiceError> {
    match port {
        Some(port) => port.read(reference),
        None => Err(ServiceError::Unavailable {
            source: format!("the {} ledger", reference.kind),
            retry: false,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keeper_that_cannot_be_read_is_unavailable_not_empty() {
        let reference = SubledgerRef::new("customers", "b", "invoicing");
        assert!(matches!(
            read(None, &reference),
            Err(ServiceError::Unavailable { .. })
        ));
    }
}
