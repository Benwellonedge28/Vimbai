<!-- Recovery / incomplete container; planned design only, no implementation claimed. -->

# Ownership

This file owns the incomplete container contract for Books `recovery`. The planned target `src/recovery/incomplete_container.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 1565.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No protected action is initiated by this companion.

# Invariants

Restored data and writer authority are separate. Retain unsynced edits as pending and reconcile by their original operation IDs; do not restore grants from a backup. For incomplete container, consume the approved library/owner interface. Keep package identity and verified-byte status separate from authority, preserve original metadata and reject unsupported editions without weakening protection. This boundary only supplies internal administrative metadata or evidence; recovery does not confer current authority or enable sync, posting, or writer promotion.

# Integration

~~~text
verified Book snapshot and current authority
   ↓
Recovery / incomplete container
   ↓
isolated restore and explicit writer activation review
~~~

# Scalability

No semantic limit is imposed on eligible incomplete container work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RestoreUnverified`, `StaleWriter`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_revision`, `backup_ref`, `original_operation_id`, `writer_epoch`, `evidence_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For incomplete container, consume the approved library/owner interface. The latter must retain prior qualified state and cannot grant authority.

## As built, 2027-01-02

Built in `incomplete_container.rs`. Tested by `missing_parts_are_named`.
