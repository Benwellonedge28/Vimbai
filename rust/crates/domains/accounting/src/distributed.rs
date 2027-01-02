//! Accounting across devices, branches and organisations, built from the distributed accounting design
//! (`docs/distributed_accounting`). None of this is a second ledger or a second engine: each part is a way of reading or
//! treating the one accounting authority when work happens in more than one place. A proposal made offline, a fact that
//! has synchronised and a posting the ledger committed are three different things, and only the last is durable.

pub mod consistency;
pub mod consolidation;
pub mod contract;
pub mod federated;
pub mod finality;
pub mod offline;
pub mod policies;
pub mod reconciliation;
pub mod recovery;
pub mod snapshots;
pub mod sovereignty;

#[cfg(test)]
mod verification_tests;
