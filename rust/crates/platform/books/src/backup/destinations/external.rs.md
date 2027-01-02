# Ownership

This file owns the external contract for Books `backup/destinations`. The planned target `src/backup/destinations/external.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at pinned source line 1206.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For external, bind the backup / destinations record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Represent external storage availability as a destination observation, not durable export proof.

# Integration

```text
verified Book snapshot and current authority
   ↓
external
   ↓
isolated restore and explicit writer activation review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible external work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Stage a fixture where the destination acknowledges availability then declines the write. Show availability observed and backup export incomplete.

Original acceptance context: Apply [B04](../../../BOOKS-ACCEPTANCE-167.md#b04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `external.rs`. Tested by `availability_is_not_a_backup`.
