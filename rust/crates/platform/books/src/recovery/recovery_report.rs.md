<!-- Recovery / recovery report; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery report contract for Books `recovery`. The planned target `src/recovery/recovery_report.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1570.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated here.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For recovery report, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data. Return internal administrative evidence only. Archived authority never activates a writer, sync, or posting.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Recovery / recovery report
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible recovery report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For recovery report, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Lose the reply after the first recorded observation and retry only with its original ID; the result must not represent a new owner operation.

## As built, 2027-01-02

Built in `recovery_report.rs`. Tested by `damage_means_the_recovery_is_not_complete`.
