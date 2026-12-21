# Ownership

This file owns the core / types module surface contract for Multimodal `core/types`. The planned target `src/core/types/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 451.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 451 for `rust/crates/domains/multimodal/src/core/types/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `confidence.rs`, `coordinates.rs`, `duration.rs`, `measurement.rs`, `observation.rs`, `quantity.rs`, `reference.rs`, `region.rs`, `relationship.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts observation.rs, measurement.rs, confidence.rs, region.rs, coordinates.rs, duration.rs, quantity.rs, reference.rs, relationship.rs; façade presence is not evidence of runtime recognition, input completeness, owner commitment, access authority or effect execution.

Exact direct planned child contracts: `confidence.rs.md`, `coordinates.rs.md`, `duration.rs.md`, `measurement.rs.md`, `observation.rs.md`, `quantity.rs.md`, `reference.rs.md`, `region.rs.md`, `relationship.rs.md`.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
core / types module surface
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible core / types module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for core/types against its 9 named direct child contracts; omitting relationship.rs leaves it incomplete. Restoring that descriptor gives metadata closure only and no operational effect.

Case trace: [m01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
