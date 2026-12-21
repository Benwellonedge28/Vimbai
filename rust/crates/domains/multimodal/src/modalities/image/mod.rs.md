# Ownership

This file owns the modalities / image module surface contract for Multimodal `modalities/image`. The planned target `src/modalities/image/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 610.

Exact planned placement: [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 610; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `colour.rs`, `metadata.rs`, `pixels.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: The document image facade retains declared pixel dimensions, colour descriptor and source metadata independently of extraction outcome. Direct child contracts: `colour.rs`, `metadata.rs`, `pixels.rs`.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
modalities / image module surface
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible modalities / image module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Read synthetic scan P1 200×300 grayscale with no recognized fields; retain image descriptors and result unavailable.

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
