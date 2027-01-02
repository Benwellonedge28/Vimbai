<!-- Backup / base snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns the base snapshot contract for Books `backup/differential`. The planned target `src/backup/differential/base_snapshot.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at source line 1191.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected effect is executed here.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For base snapshot, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data. Only original scoped Book evidence qualifies history; it cannot enable sync, activate a writer, or change access.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Backup / base snapshot
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible base snapshot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/backup/differential/base_snapshot.rs, use an isolated fixture for this contract: For base snapshot, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.

## As built, 2027-01-02

Built in `base_snapshot.rs`. Tested by `the_chosen_baseline_is_used`.
