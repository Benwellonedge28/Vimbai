<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `change_evidence.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `custody_exchange.rs`, `delivery_exchange.rs`, `dependency_tracking.rs`, `duplicate_confirmation.rs`, `operation_exchange.rs`, `reconciliation.rs`, `shipment_revision_exchange.rs`, `stale_instruction.rs`, `verification.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 2668.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Use exact original identity and atomically recorded outcome where qualified. Provisional offline state and replica acknowledgement are not acceptance. Restore does not grant writer access. Preserve rates, route references and source history without exposing protected locations; benchmark only inert fixtures. Expose the mapped child interfaces: `change_evidence.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `custody_exchange.rs`, `delivery_exchange.rs`, `dependency_tracking.rs`, `duplicate_confirmation.rs`, `operation_exchange.rs`, `reconciliation.rs`, `shipment_revision_exchange.rs`, `stale_instruction.rs`, `verification.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `change_evidence.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `custody_exchange.rs`, `delivery_exchange.rs`, `dependency_tracking.rs`, `duplicate_confirmation.rs`, `operation_exchange.rs`, `reconciliation.rs`, `shipment_revision_exchange.rs`, `stale_instruction.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation, checkpoints and authoritative consignment evidence
   ↓
Src Synchronisation interface composition
   ↓
durable logistics replay and authorized reads
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `ScopeRevoked`, `MigrationBlocked`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `OriginalPayload`, `SourceCutoff`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Custody acceptance of seven cartons commits and trace of reply is lost. Resolve original receipt once; no duplicated quantity. Any migration maintaining counts but exchanging custodians is blocked. For this module, compare closure over `change_evidence.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `custody_exchange.rs`, `delivery_exchange.rs`, `dependency_tracking.rs`, `duplicate_confirmation.rs`, `operation_exchange.rs`, `reconciliation.rs`, `shipment_revision_exchange.rs`, `stale_instruction.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
