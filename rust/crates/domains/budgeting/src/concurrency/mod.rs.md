<!-- Src Concurrency composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src concurrency module surface and declared child composition, including `allocation_revision.rs`, `appropriation_revision.rs`, `atomic_budget_control_contract.rs`, `budget_line_revision.rs`, `budget_revision.rs`, `concurrency_conflict.rs`, `concurrent_budget_edit.rs`, `concurrent_commitment.rs`, `concurrent_expenditure.rs`, `concurrent_reservation.rs`, `concurrent_transfer.rs`, `expected_revision.rs`. The pinned owner design declares `src/concurrency/mod.rs` at line 2626.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Atomic amount change and idempotent outcome are required. Provisional offline requests do not spend usable authority; sync ACK is not commit. Resolve unknown outcome by original ID before retry, and use scoped revisions/consistent snapshots. Expose declared child interfaces: `allocation_revision.rs`, `appropriation_revision.rs`, `atomic_budget_control_contract.rs`, `budget_line_revision.rs`, `budget_revision.rs`, `concurrency_conflict.rs`, `concurrent_budget_edit.rs`, `concurrent_commitment.rs`, `concurrent_expenditure.rs`, `concurrent_reservation.rs`, `concurrent_transfer.rs`, `expected_revision.rs`. Importing them does not authorize a mutation. Keep the previously verified interfaces `allocation_revision.rs`, `appropriation_revision.rs`, `atomic_budget_control_contract.rs`, `budget_line_revision.rs`, `budget_revision.rs`, `concurrency_conflict.rs`, `concurrent_budget_edit.rs`, `concurrent_commitment.rs`, `concurrent_expenditure.rs`, `concurrent_reservation.rs`, `concurrent_transfer.rs`, `expected_revision.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
original scoped operation and qualified owner receipts
   ↓
Src Concurrency composition boundary
   ↓
durable control records and projections
~~~

# Scalability

No semantic limit is imposed on eligible concurrency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `RevisionConflict`, `AuthorityRevoked`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `ExpectedRevision`, `OwnerSequence`, `Fence`, `Watermark`, `CommitReceipt`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two concurrent USD 60 reservations against USD 100 cannot both succeed. Commit one then lose its reply; resolving the original ID returns one receipt and does not apply again. Exercise the composition with the verified neighboring interfaces `allocation_revision.rs`, `appropriation_revision.rs`, `atomic_budget_control_contract.rs`, `budget_line_revision.rs`, `budget_revision.rs`, `concurrency_conflict.rs`, `concurrent_budget_edit.rs`, `concurrent_commitment.rs`, `concurrent_expenditure.rs`, `concurrent_reservation.rs`, `concurrent_transfer.rs`, `expected_revision.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
