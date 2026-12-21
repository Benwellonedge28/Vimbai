# Ownership

This file owns the context module surface contract for Multimodal `context`. The planned target `src/context/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 1407.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 1407 for `rust/crates/domains/multimodal/src/context/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `book.rs`, `device.rs`, `historical.rs`, `jurisdiction.rs`, `language.rs`, `organisation.rs`, `relationships.rs`, `resolution.rs`, `session.rs`, `workflow.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the owner-local direct metadata contracts session.rs, book.rs, organisation.rs, device.rs, language.rs, workflow.rs, jurisdiction.rs, historical.rs, relationships.rs, resolution.rs; façade presence is not evidence of runtime recognition, input completeness, owner commitment, access authority or effect execution.

Exact direct planned child contracts: `book.rs.md`, `device.rs.md`, `historical.rs.md`, `jurisdiction.rs.md`, `language.rs.md`, `organisation.rs.md`, `relationships.rs.md`, `resolution.rs.md`, `session.rs.md`, `workflow.rs.md`.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
context module surface
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible context module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an isolated descriptor manifest for context against its 10 named direct child contracts; omitting resolution.rs leaves it incomplete. Restoring that descriptor gives metadata closure only and no operational effect.

Case trace: [m01](../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
