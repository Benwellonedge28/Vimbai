<!-- Synchronisation / checkpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoint contract for Books `synchronisation`. The planned target `src/synchronisation/checkpoint.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1451.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated by this companion.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. Bind exact stream scope, cursor and acknowledged durable range. Advance only after the contiguous required range has been durably recorded; otherwise keep resume point stable. This boundary only supplies internal administrative metadata or evidence; recovery does not confer current authority or enable sync, posting, or writer promotion.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Synchronisation / checkpoint
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible checkpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Advance only after the contiguous required range has been durably recorded; otherwise keep resume point stable. The latter must retain prior qualified state and cannot grant authority.

## As built, 2027-01-02

Built in `checkpoint.rs`. Tested by `checkpoints_only_move_forward`.
