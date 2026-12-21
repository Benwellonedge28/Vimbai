# Ownership

This file owns the migration / preparation module surface contract for Integrations `migration/preparation`. The planned target `src/migration/preparation/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1634.

Exact planned placement: [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 1634; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Resume missing ranges without replaying confirmed rows. Verify mapping and ordered durable checkpoint before activation; restored data is not write authority. Expose the mapped local interfaces: `dry_run.rs`, `migration_preview.rs`, `staging_binding.rs`, `validation_binding.rs`. Importing does not call a provider, dispatch delivery or apply effects.

Reconciliation rule: The migration preparation facade distinguishes a dry-run preview, staged metadata and validation observations from actual imported records. Direct child contracts: `dry_run.rs`, `migration_preview.rs`, `staging_binding.rs`, `validation_binding.rs`.

# Integration

```text
scoped transfer cursor and durable checkpoint
   ↓
migration / preparation module surface
   ↓
same-scope resume and migration review
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible migration / preparation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RangeMissing`, `CursorStale`, `MigrationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `stream_id`, `chunk_range`, `checkpoint_revision`, `scope_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read a fictional dry-run result showing three proposed documents with no actual import receipt; show simulated scope and real import unavailable.

Apply [I04](../../../INTEGRATIONS-ACCEPTANCE-169.md#i04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
