# Ownership

This file owns the ingestion / batch module surface contract for Multimodal `ingestion/batch`. The planned target `src/ingestion/batch/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 660.

Exact repository placement verified against pinned master line 660; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. Expose only the mapped local interfaces: `iterator.rs`, `manifest.rs`, `progress.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose supplied manifest, iterator and progress descriptors for an existing offline document batch; manifest inclusion is not completeness or successful ingestion.

# Integration

```text
authorized original media and declared type
   ↓
ingestion / batch module surface
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible ingestion / batch module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A synthetic manifest names three documents and an observation reports two examined; preserve the difference without claiming ingestion complete.

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
