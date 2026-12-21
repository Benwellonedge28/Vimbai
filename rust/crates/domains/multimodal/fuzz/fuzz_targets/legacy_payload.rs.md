# Ownership

This file owns the legacy payload contract for Multimodal `fuzz/fuzz_targets`. The planned target `fuzz/fuzz_targets/legacy_payload.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 2668.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 2668 for `rust/crates/domains/multimodal/fuzz/fuzz_targets/legacy_payload.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Use original operation to reconcile unknown write outcomes. Archive restore preserves typed candidate and accepted states but does not restore permissions or posting. Use isolated synthetic legacy payload fixtures and compare exact typed values, scope and completeness. Malformed fixtures check defensive rejection only; never call real providers or exercise a live target.

Reconciliation rule: Legacy-payload fixture contract preserves original encoding edition and unresolved compatibility state; historical record shape alone does not certify a result.

# Integration

```text
durable capture checkpoint and scoped historical evidence
   ↓
legacy payload
   ↓
recoverable capture and verification review
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible legacy payload work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CrosswalkMismatch`, `CommitUnknown`, `StaleWriter`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `original_operation_id`, `source_record_id`, `target_ref`, `checkpoint`, `writer_epoch`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An opaque legacy descriptor is marked compatible for presentation but lacks owner receipt. Compare it to unknown-edition descriptor; both remain uncommitted.

Case trace: [m06](../../MULTIMODAL-ACCEPTANCE-173.md#m06).

Apply [M06](../../MULTIMODAL-ACCEPTANCE-173.md#m06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
