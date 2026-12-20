<!-- Field Selection typed evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the field selection contract for Multimodal `interaction/review`. The pinned owner design declares `src/interaction/review/field_selection.rs` at line 1828.

# Does not own

This file does not own issued documents, Book roles, legal or accounting interpretation, cash movement, arbitrary provider actions or ledger posting.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. For field selection, bind the interaction / review record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
authorized capture intent and typed provider contract
   ↓
Field Selection typed evidence
   ↓
scoped intake and reviewer projection
~~~

# Scalability

No semantic limit is imposed on eligible field selection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A document capture is saved without a recognition provider. Status remains received and reviewable; no placeholder fields or speculative entry are posted. For this typed boundary: Provide independently qualified `source_ref` for prior `provider_edition` A and an unavailable source for B. The reported `coverage_state` for B remains unqualified; A and its evidence remain unchanged. Use a local synthetic fixture; observe no source writes.
