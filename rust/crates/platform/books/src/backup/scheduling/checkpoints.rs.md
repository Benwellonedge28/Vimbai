# Ownership

This file owns the checkpoints contract for Books `backup/scheduling`. The planned target `src/backup/scheduling/checkpoints.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at pinned source line 1199.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For checkpoints, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting.

Scheduler checkpoints distinguish staged progress from the last published usable backup and retain unfinished work for recovery.

# Integration

```text
verified Book snapshot and current authority
   ↓
checkpoints
   ↓
isolated restore and explicit writer activation review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible checkpoints work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Interrupt a scheduled run after component two of three; restart and verify components one and two remain staged and backup publication awaits component three.

Original acceptance context: Apply [B04](../../../BOOKS-ACCEPTANCE-167.md#b04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `checkpoints.rs`. Tested by `staged_work_is_not_the_usable_backup`.
