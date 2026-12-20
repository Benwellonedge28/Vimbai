<!-- Reconciliation / settlement reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the settlement reconciliation contract for Payables `reconciliation/internal`. The planned target `src/reconciliation/internal/settlement_reconciliation.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 1880.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. For settlement reconciliation, distinguish proposed, instructed, observed, cleared and independently settled. Records and reads must never submit external payment or execute a trade. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Reconciliation / settlement reconciliation
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible settlement reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For settlement reconciliation, distinguish proposed, instructed, observed, cleared and independently settled. The latter must retain prior qualified state and cannot grant authority. Lose the first reply, replay under the original operation ID, then submit contrasting evidence under the same ID; re-read the original outcome and reject the conflict without a second mutation.
