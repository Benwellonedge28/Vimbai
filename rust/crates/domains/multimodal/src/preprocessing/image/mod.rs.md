# Ownership

This file owns the preprocessing / image module surface contract for Multimodal `preprocessing/image`. The planned target `src/preprocessing/image/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1087.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1087; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Preserve original authorized bytes and coordinate/time frame; derivatives remain linked. Streaming budgets may pause but must not silently amputate a complete result. Expose only the mapped local interfaces: `binarisation.rs`, `compression.rs`, `contrast.rs`, `cropping.rs`, `denoising.rs`, `deskew.rs`, `dewarping.rs`, `illumination.rs`, `perspective.rs`, `reflections.rs`, `rotation.rs`, `shadows.rs`, `sharpening.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: The office-document preprocessing facade keeps original page evidence and ordered derivative revision records while any uncertain field remains unreviewed. Direct child contracts: `binarisation.rs`, `compression.rs`, `contrast.rs`, `cropping.rs`, `denoising.rs`, `deskew.rs`, `dewarping.rs`, `illumination.rs`, `perspective.rs`, `reflections.rs`, `rotation.rs`, `shadows.rs`, `sharpening.rs`.

# Integration

```text
authorized original media and declared type
   ↓
preprocessing / image module surface
   ↓
bounded derivative staging
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible preprocessing / image module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingRange`, `UnsupportedType`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `original_revision`, `span_kind`, `chunk_range`, `locale_basis`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Apply isolated synthetic derivative steps to page P1 with one obscured field; return source P1 and derivative IDs, review unresolved.

Apply [M02](../../../MULTIMODAL-ACCEPTANCE-173.md#m02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
