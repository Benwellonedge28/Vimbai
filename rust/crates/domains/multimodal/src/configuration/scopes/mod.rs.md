<!-- Src Configuration Scopes composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src configuration scopes module surface and declared child composition, including `book.rs`, `deployment.rs`, `device.rs`, `organisation.rs`, `session.rs`. The pinned owner design declares `src/configuration/scopes/mod.rs` at line 508.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Receive, accepted capture, provider observation, completed review and independent posting are distinct. Providers are approved typed sources; user-controlled content is inert, not operational instructions. Expose only the mapped local interfaces: `book.rs`, `deployment.rs`, `device.rs`, `organisation.rs`, `session.rs`. Importing starts neither processing nor financial effects. Keep the previously verified interfaces `book.rs`, `deployment.rs`, `device.rs`, `organisation.rs`, `session.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized capture intent and typed provider contract
   ↓
Src Configuration Scopes composition boundary
   ↓
scoped intake and reviewer projection
~~~

# Scalability

No semantic limit is imposed on eligible configuration / scopes module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProviderUnavailable`, `UnsupportedModality`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capture_id`, `modality_kind`, `provider_edition`, `source_ref`, `coverage_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A document capture is saved without a recognition provider. Status remains received and reviewable; no placeholder fields or speculative entry are posted. Exercise the composition with the verified neighboring interfaces `book.rs`, `deployment.rs`, `device.rs`, `organisation.rs`, `session.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
