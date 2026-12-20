<!-- Domains/Multimodal substitution contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the substitution contract for Multimodal `configuration`. The planned target `src/configuration/substitution.rs` appears in the pinned master at source line 523.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting; no external dispatch, authority change, or financial effect.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For substitution, bind the configuration record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
authorized capture intent and typed provider contract
   ↓
Domains/Multimodal substitution contract
   ↓
scoped intake and reviewer projection
~~~

# Scalability

No semantic limit is imposed on eligible substitution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A document capture is saved without a recognition provider. Status remains received and reviewable; no placeholder fields or speculative entry are posted. Verify the substitution result tracks its own scoped evidence; an unavailable owner result stays unresolved.
