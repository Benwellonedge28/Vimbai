<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compensation_request.rs`, `incomplete_delivery.rs`, `interrupted_dispatch.rs`, `interrupted_handover.rs`, `missing_cost_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_transport_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2811.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Expose the mapped child interfaces: `compensation_request.rs`, `incomplete_delivery.rs`, `interrupted_dispatch.rs`, `interrupted_handover.rs`, `missing_cost_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_transport_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `compensation_request.rs`, `incomplete_delivery.rs`, `interrupted_dispatch.rs`, `interrupted_handover.rs`, `missing_cost_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_transport_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Src Recovery interface composition
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. For this module, compare closure over `compensation_request.rs`, `incomplete_delivery.rs`, `interrupted_dispatch.rs`, `interrupted_handover.rs`, `missing_cost_receipt.rs`, `missing_financial_receipt.rs`, `missing_inventory_receipt.rs`, `missing_transport_receipt.rs`, `orphaned_operation.rs`, `projection_rebuild.rs`, `reconciliation_recovery.rs`, `recovery_verification.rs`, `replay_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
