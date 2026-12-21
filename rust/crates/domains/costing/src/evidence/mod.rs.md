<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `allocation_evidence.rs`, `allocation_history.rs`, `allocation_provenance.rs`, `assumption_provenance.rs`, `calculation_provenance.rs`, `consumption_evidence.rs`, `cost_history.rs`, `cost_object_history.rs`, `cost_rate_history.rs`, `cost_source_evidence.rs`, `costing_evidence.rs`, `effective_time_query.rs`, `estimate_evidence.rs`, `evidence_manifest.rs`, `historical_reconstruction.rs`, `methodology_history.rs`, `methodology_provenance.rs`, `provenance_manifest.rs`, `rate_evidence.rs`, `reconciliation_evidence.rs`, `recorded_time_query.rs`, `result_provenance.rs`, `source_provenance.rs`, `variance_evidence.rs`, `variance_history.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 2904.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Match qualified identities, currency and exact amounts, not totals alone. Handoffs carry evidence status with immutable source provenance. A costing receipt is not an Accounting recognition decision or Ledger Services durable receipt. Declare only these mapped child interfaces: `allocation_evidence.rs`, `allocation_history.rs`, `allocation_provenance.rs`, `assumption_provenance.rs`, `calculation_provenance.rs`, `consumption_evidence.rs`, `cost_history.rs`, `cost_object_history.rs`, `cost_rate_history.rs`, `cost_source_evidence.rs`, `costing_evidence.rs`, `effective_time_query.rs`, `estimate_evidence.rs`, `evidence_manifest.rs`, `historical_reconstruction.rs`, `methodology_history.rs`, `methodology_provenance.rs`, `provenance_manifest.rs`, `rate_evidence.rs`, `reconciliation_evidence.rs`, `recorded_time_query.rs`, `result_provenance.rs`, `source_provenance.rs`, `variance_evidence.rs`, `variance_history.rs`. Registration does not execute work. Expose each previously verified child interface only in its declared role: `allocation_evidence.rs`, `allocation_history.rs`, `allocation_provenance.rs`, `assumption_provenance.rs`, `calculation_provenance.rs`, `consumption_evidence.rs`, `cost_history.rs`, `cost_object_history.rs`, `cost_rate_history.rs`, `cost_source_evidence.rs`, `costing_evidence.rs`, `effective_time_query.rs`, `estimate_evidence.rs`, `evidence_manifest.rs`, `historical_reconstruction.rs`, `methodology_history.rs`, `methodology_provenance.rs`, `provenance_manifest.rs`, `rate_evidence.rs`, `reconciliation_evidence.rs`, `recorded_time_query.rs`, `result_provenance.rs`, `source_provenance.rs`, `variance_evidence.rs`, `variance_history.rs`. Importing the group dispatches no work.

# Integration

~~~text
source domain owners and Ledger Services
   ↓
Src Evidence module boundary
   ↓
accounting handoff, reviewers and consumers
~~~

# Scalability

No semantic limit is imposed on legitimate evidence module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`ReferenceMismatch`, `ImportAmbiguous`, `ReceiptMissing`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceOwner`, `ScopedReference`, `Revision`, `Amount`, `MapEdition`, `EvidenceStatus`, `LedgerReceiptRef`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Two sources of the same exact value linked to different jobs do not reconcile. A validated cost candidate without the owner’s durable receipt remains unposted. In a synthetic composition fixture, import each previously qualified child (`allocation_evidence.rs`, `allocation_history.rs`, `allocation_provenance.rs`, `assumption_provenance.rs`, `calculation_provenance.rs`, `consumption_evidence.rs`, `cost_history.rs`, `cost_object_history.rs`, `cost_rate_history.rs`, `cost_source_evidence.rs`, `costing_evidence.rs`, `effective_time_query.rs`, `estimate_evidence.rs`, `evidence_manifest.rs`, `historical_reconstruction.rs`, `methodology_history.rs`, `methodology_provenance.rs`, `provenance_manifest.rs`, `rate_evidence.rs`, `reconciliation_evidence.rs`, `recorded_time_query.rs`, `result_provenance.rs`, `source_provenance.rs`, `variance_evidence.rs`, `variance_history.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
