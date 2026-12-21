# Ownership

This file owns the contracts module surface contract for Multimodal `contracts`. The planned target `src/contracts/mod.rs` appears in the [pinned master](../../MULTIMODAL-DESIGN.md) at source line 469.

Exact repository placement verified against [pinned master](../../MULTIMODAL-DESIGN.md) line 469 for `rust/crates/domains/multimodal/src/contracts/mod.rs`. Planned design only, not implementation evidence.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `capture.rs`, `compatibility.rs`, `confidence.rs`, `correction.rs`, `evidence.rs`, `interaction.rs`, `lifecycle.rs`, `migration.rs`, `modality.rs`, `observation.rs`, `privacy.rs`, `provenance.rs`, `provider.rs`, `recognition.rs`, `resources.rs`, `schemas/`, `security.rs`, `streaming.rs`. Importing starts neither processing nor financial effects.

Reconciliation rule: Expose exactly the direct owner interfaces capture.rs, recognition.rs, modality.rs, observation.rs, streaming.rs, provider.rs, evidence.rs, provenance.rs, confidence.rs, correction.rs, interaction.rs, migration.rs, security.rs, privacy.rs, resources.rs, compatibility.rs, lifecycle.rs, schemas/mod.rs; catalogue closure neither grants access nor proves runtime qualification, completion or execution.

Exact direct planned child contracts: `capture.rs.md`, `compatibility.rs.md`, `confidence.rs.md`, `correction.rs.md`, `evidence.rs.md`, `interaction.rs.md`, `lifecycle.rs.md`, `migration.rs.md`, `modality.rs.md`, `observation.rs.md`, `privacy.rs.md`, `provenance.rs.md`, `provider.rs.md`, `recognition.rs.md`, `resources.rs.md`, `schemas/mod.rs.md`, `security.rs.md`, `streaming.rs.md`.

# Integration

```text
authorized capture intent and typed provider contract
   ↓
contracts module surface
   ↓
scoped intake and reviewer projection
```

Preserve original scoped source and exact evidence; captured, extracted, reviewed, transported, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Compare an inert interface manifest for src/contracts against its 18 declared direct children; omitting schemas/mod.rs leaves interface closure incomplete. Restoring that descriptor establishes metadata closure only, no actual operation.

Case trace: [m01](../../MULTIMODAL-ACCEPTANCE-173.md#m01).

Apply [M01](../../MULTIMODAL-ACCEPTANCE-173.md#m01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
