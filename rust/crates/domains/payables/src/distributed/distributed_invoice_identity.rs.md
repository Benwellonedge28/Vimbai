<!-- Payables distributed invoice identity contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the distributed invoice identity contract for Payables `distributed`. The planned target `src/distributed/distributed_invoice_identity.rs` appears in the pinned master at source line 2168.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Unknown durable outcomes resolve by original request; no new financial effect by retry. Compare exact original supplier and source references before migration and match; equal totals cannot certify alignment. Offline approvals remain provisional. Carry distributed invoice identity with the exact named distributed record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
original operation and authoritative line/snapshot evidence
   ↓
Payables distributed invoice identity contract
   ↓
recovered observations and safe migration
~~~

# Scalability

No semantic limit is imposed on eligible distributed invoice identity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `Fence`, `SnapshotId`, `SourceRef`, `OwnerReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Apply an allocation, lose its reply, then recover the original receipt once. A migration whose balances agree but creditor IDs swapped must stay blocked. Verify the distributed invoice identity result tracks its own scoped evidence; an unavailable owner result stays unresolved.
