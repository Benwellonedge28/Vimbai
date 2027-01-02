# Ownership

This file owns the chain contract for Books `backup/verification`. The planned target `src/backup/verification/chain.rs` appears in the [pinned master](../../../BOOKS-DESIGN.md) at pinned source line 1212.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For chain, bind the backup / verification record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

A chain is complete only if every required predecessor is present in Book order and scope, independently of reported aggregate counts.

# Integration

```text
verified Book snapshot and current authority
   ↓
chain
   ↓
isolated restore and explicit writer activation review
```

Preserve original scoped source and exact evidence; locally saved, transport accepted, durably stored, applied by owner, and posted are distinct.

# Scalability

No semantic limit is imposed on eligible chain work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Provide a three-generation chain missing the middle segment and an equal-sized unrelated segment; mark the chain incomplete and leave the current Book untouched.

Original acceptance context: Apply [B04](../../../BOOKS-ACCEPTANCE-167.md#b04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

## As built, 2027-01-02

Built in `chain.rs`. Tested by `a_missing_or_reordered_link_breaks_the_chain`.
