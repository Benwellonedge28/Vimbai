<!-- Schemas module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the contracts / schemas module surface contract for Multimodal `contracts/schemas`. The pinned owner design declares `src/contracts/schemas/mod.rs` at line 488.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `evolution.rs`, `negotiation.rs`, `validation.rs`, `versioning.rs`. Importing starts neither processing nor financial effects. Verify these unchanged named child design contracts: `evolution.rs`, `negotiation.rs`, `validation.rs`, `versioning.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
authorized capture intent and typed provider contract
   ↓
Schemas module composition
   ↓
scoped intake and reviewer projection
~~~

# Scalability

No semantic limit is imposed on eligible contracts / schemas module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A document capture is saved without a recognition provider. Status remains received and reviewable; no placeholder fields or speculative entry are posted. Exercise `evolution.rs`, `negotiation.rs`, `validation.rs`, `versioning.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
