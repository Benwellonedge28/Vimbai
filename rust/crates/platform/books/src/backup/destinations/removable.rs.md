# Ownership

This file owns the removable contract for Books `backup/destinations`. The planned target `src/backup/destinations/removable.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at pinned source line 1205.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For removable, bind the backup / destinations record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

Resumed staging requires the same explicitly recorded destination identity, not simply the same mount label.

# Integration

```text
verified Book snapshot and current authority
   ↓
removable
   ↓
isolated restore and explicit writer activation review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible removable work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Remove simulated media after staging one component and substitute media with the same label. Reject continuation to the replacement with the prior checkpoint unchanged.

Original acceptance context: Apply [B04](../../../BOOKS-ACCEPTANCE-167.md#b04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `removable.rs`. Tested by `the_same_label_is_not_the_same_drive`.
