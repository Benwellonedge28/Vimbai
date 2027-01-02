<!-- Books verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the verification contract for Books `backup/incremental`. The planned target `src/backup/incremental/verification.rs` appears in the pinned master at source line 1187.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For verification, bind the backup / incremental record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Books verification
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Restore yesterday's Book to a new device after access was revoked. The restore grants no write authority and the archive does not reactivate sync or posting. Separately verify this verification read model reports unavailable rather than making an unqualified owner result appear complete.

## As built, 2027-01-02

Built in `verification.rs`. Tested by `a_gap_fails_the_chain`.
