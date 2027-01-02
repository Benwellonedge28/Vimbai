<!-- Src Restoration Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `existing_book.rs`, `generation_conflicts.rs`, `identity_conflicts.rs`, `result.rs`. The pinned owner design declares `src/restoration/reconciliation/mod.rs` at line 1268.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. Expose only these mapped local interfaces: `existing_book.rs`, `generation_conflicts.rs`, `identity_conflicts.rs`, `result.rs`. Importing the module changes no authority or durable state. Expose each previously verified child interface only in its declared role: `existing_book.rs`, `generation_conflicts.rs`, `identity_conflicts.rs`, `result.rs`. Importing the group dispatches no work.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Src Restoration Reconciliation module boundary
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible restoration / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Restore yesterday's Book to a new device after access was revoked. The restore grants no write authority and the archive does not reactivate sync or posting. In a synthetic composition fixture, import each previously qualified child (`existing_book.rs`, `generation_conflicts.rs`, `identity_conflicts.rs`, `result.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.

## As built, 2027-01-02

Built in `mod.rs`.
