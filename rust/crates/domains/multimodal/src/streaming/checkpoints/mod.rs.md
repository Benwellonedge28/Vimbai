# Ownership

This file owns the streaming / checkpoints module surface contract for Multimodal `streaming/checkpoints`. The planned target `src/streaming/checkpoints/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 743.

Exact repository placement verified against pinned master line 743; planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. Expose only the mapped local interfaces: `cursor.rs`, `persistence.rs`, `restoration.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Represent already supplied cursor, persistence and restoration metadata references independently; a cursor position alone cannot establish successful restoration or complete content.

# Integration

```text
authorized original media and declared type
   ↓
streaming / checkpoints module surface
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible streaming / checkpoints module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic checkpoint descriptors share a cursor marker but only one cites a restoration observation; preserve the distinct evidence coverage without running restoration.

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
