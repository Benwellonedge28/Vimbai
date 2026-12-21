<!-- Src Recovery interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `commitment_recovery.rs`, `evidence_reconstruction.rs`, `financial_outcome_recovery.rs`, `matching_recovery.rs`, `operation_recovery.rs`, `order_recovery.rs`, `pending_operation_recovery.rs`, `projection_reconstruction.rs`, `receipt_recovery.rs`, `recovery_plan.rs`, `verification.rs`. The pinned owner design declares `src/recovery/mod.rs` at line 2484.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Atomic owned commitment and original outcome where supported; lost replies resolve by original operation. Offline candidate has no award/stock effect before authorization. Preserve qualified line/source links on migration; same count/amount is not enough. Expose the mapped child interfaces: `commitment_recovery.rs`, `evidence_reconstruction.rs`, `financial_outcome_recovery.rs`, `matching_recovery.rs`, `operation_recovery.rs`, `order_recovery.rs`, `pending_operation_recovery.rs`, `projection_reconstruction.rs`, `receipt_recovery.rs`, `recovery_plan.rs`, `verification.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods. Verify the declared composition of these previously qualified child contracts: `commitment_recovery.rs`, `evidence_reconstruction.rs`, `financial_outcome_recovery.rs`, `matching_recovery.rs`, `operation_recovery.rs`, `order_recovery.rs`, `pending_operation_recovery.rs`, `projection_reconstruction.rs`, `receipt_recovery.rs`, `recovery_plan.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation and qualified owner records
   ↓
Src Recovery interface composition
   ↓
durable replay and migration qualification
~~~

# Scalability

No semantic limit is imposed on eligible recovery module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `AuthorityRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `SourceRef`, `Fence`, `OwnerReceipt`, `Outcome`, `MappingEdition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval result commits then reply is lost. Recover the same receipt once; competing or amended payload does not create another award. Swapped suppliers on equal totals block cutover. For this module, compare closure over `commitment_recovery.rs`, `evidence_reconstruction.rs`, `financial_outcome_recovery.rs`, `matching_recovery.rs`, `operation_recovery.rs`, `order_recovery.rs`, `pending_operation_recovery.rs`, `projection_reconstruction.rs`, `receipt_recovery.rs`, `recovery_plan.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
