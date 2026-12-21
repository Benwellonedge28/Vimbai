# Ownership

This file owns the streaming / synchronisation module surface contract for Multimodal `streaming/synchronisation`. The planned target `src/streaming/synchronisation/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 729.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 729 for `rust/crates/domains/multimodal/src/streaming/synchronisation/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. Expose only the mapped local interfaces: `alignment.rs`, `clocks.rs`, `late_events.rs`, `ordering.rs`, `watermarks.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts clocks.rs, alignment.rs, ordering.rs, watermarks.rs, late_events.rs; façade registration is not evidence of recognition, completion, disclosure, authority or provider execution.

Exact direct planned child contracts: `alignment.rs.md`, `clocks.rs.md`, `late_events.rs.md`, `ordering.rs.md`, `watermarks.rs.md`.

# Integration

```text
authorized original media and declared type
   ↓
streaming / synchronisation module surface
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible streaming / synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for streaming/synchronisation against its 5 named direct child contracts; omitting late_events.rs is incomplete. Restoring that descriptor gives metadata closure only and no runtime effect.

Case trace: [m02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02).

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
