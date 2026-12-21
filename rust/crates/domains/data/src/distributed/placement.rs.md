# Ownership

This file owns the placement contract for Data `distributed`. The planned target `src/distributed/placement.rs` appears in the [pinned master](../../DATA-DESIGN.md) at pinned source line 621.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

Verify actual archive content and cross-references before cutover. Backup job finished is not proof of recoverability; restore is not writer activation. Preserve original histories and ambiguous outcomes. For placement, carry distributed data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

Prepared placement stays separate from active dataset publication.

# Integration

```text
verified data snapshots and durable restore checkpoints
   ↓
placement
   ↓
isolated restore and authorized activation owners
```

Preserve original scoped source and exact evidence; observed, staged, reviewed, restored or applied, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible placement work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ArchiveIncomplete`, `CrosswalkMismatch`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `archive_ref`, `manifest_edition`, `source_scope`, `restore_operation_id`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Place staged data and validate all membership links; one mislinked tenant blocks cutover even though desired planned placement exists.

Original acceptance context: Apply [D03](../../DATA-ACCEPTANCE-176.md#d03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
