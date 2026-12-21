# Ownership

This file owns the checkpoint repository contract for Multimodal `persistence`. The planned target `src/persistence/checkpoint_repository.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2364.


Exact planned placement: [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2364; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. For checkpoint repository, preserve original scoped identity and revision at its durable checkpoint; an unknown outcome cannot justify a duplicate or reuse stale authority.

Reconciliation rule: A checkpoint record identifies completed candidate spans separately from outstanding work and preserves prior versions.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
checkpoint repository
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible checkpoint repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): A synthetic document job completes pages 1-2 before interruption; re-read checkpoint showing 1-2 complete, pages 3-4 pending, not completed by default.

Apply [M06](../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
