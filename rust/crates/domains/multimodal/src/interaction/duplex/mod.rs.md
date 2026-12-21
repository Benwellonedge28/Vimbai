# Ownership

This file owns the interaction / duplex module surface contract for Multimodal `interaction/duplex`. The planned target `src/interaction/duplex/mod.rs` appears in the [pinned master](../../../MULTIMODAL-DESIGN.md) at source line 1819.

Exact repository placement verified against [pinned master](../../../MULTIMODAL-DESIGN.md) line 1819 for `rust/crates/domains/multimodal/src/interaction/duplex/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `coordination.rs`, `interruptions.rs`, `modality_switching.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts coordination.rs, interruptions.rs, modality_switching.rs; façade presence is not evidence of runtime recognition, input completeness, owner commitment, access authority or effect execution.

Exact direct planned child contracts: `coordination.rs.md`, `interruptions.rs.md`, `modality_switching.rs.md`.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
interaction / duplex module surface
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible interaction / duplex module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for interaction/duplex against its 3 named direct child contracts; omitting modality_switching.rs leaves it incomplete. Restoring that descriptor gives metadata closure only and no operational effect.

Case trace: [m01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
