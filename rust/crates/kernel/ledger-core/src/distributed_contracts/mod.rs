//! References for ledgers that run in more than one place. Agreement between places is not built.

pub mod authority_reference;
pub mod causal_evidence;
pub mod checkpoint_agreement;
pub mod conflicting_history;
pub mod cross_ledger;
pub mod fencing_requirements;
pub mod finality_evidence;
pub mod ledger_identity;
pub mod ordering_requirements;
pub mod partition_reference;
pub mod replica_reference;
pub mod replication;
pub mod sequence_binding;
