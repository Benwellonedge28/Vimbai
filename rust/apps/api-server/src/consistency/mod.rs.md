# Ownership

This file owns the consistency module surface contract for Api Server `consistency`. The planned target `src/consistency/mod.rs` appears in the [pinned master](../../API-SERVER-DESIGN.md) at pinned source line 3718.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Qualified business effects require owner receipts. Request acceptance, admitted work, retries, cancellation and unknown outcomes cannot prove posting or rollback. Reuse the original scoped operation. Expose only mapped local interfaces: `checkpoint_binding.rs`, `consistency_context.rs`, `consistency_outcome.rs`, `read_after_write_binding.rs`, `read_consistency_binding.rs`, `snapshot_binding.rs`, `write_precondition_binding.rs`. Imports perform no work and confer no authority.

Dispatch scoped consistency operations without advancing an owner's revision or fabricating proof. A read checkpoint is not a verified completed write.

# Integration

```text
approved original business intent and durable owner evidence
   ↓
consistency module surface
   ↓
scope-bound command receipt and restart
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible consistency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CommitUnknown`, `DuplicateConflict`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `semantic_revision`, `book_id`, `owner_receipt_ref`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Pass a replica checkpoint at r2 for a synthetic operation requiring r3; keep the read unqualified until an owner observation meets r3 rather than reporting the operation as aborted.

Shared acceptance context: Apply [A04](../../API-SERVER-ACCEPTANCE-175.md#a04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
