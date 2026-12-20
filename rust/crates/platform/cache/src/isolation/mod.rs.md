<!-- Src Isolation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `book_scope_binding.rs`, `cross_scope_guard.rs`, `installation_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `public_namespace.rs`, `request_scope_binding.rs`, `scoped_backend.rs`, `scoped_capacity.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`, `user_scope_binding.rs`. The pinned owner design declares `src/isolation/mod.rs` at line 1862.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Separate tenant, Book, projection, effective edition and current permitted scope; key equality alone cannot allow reuse. Do not persist sensitive fields outside approved projection. Expose the mapped local interfaces: `book_scope_binding.rs`, `cross_scope_guard.rs`, `installation_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `public_namespace.rs`, `request_scope_binding.rs`, `scoped_backend.rs`, `scoped_capacity.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`, `user_scope_binding.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `book_scope_binding.rs`, `cross_scope_guard.rs`, `installation_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `public_namespace.rs`, `request_scope_binding.rs`, `scoped_backend.rs`, `scoped_capacity.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`, `user_scope_binding.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
source data and current scope decision
   ↓
Src Isolation interface composition
   ↓
authorized cache population and reply
~~~

# Scalability

No semantic limit is imposed on eligible isolation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `AuthorityStale`, `EncodingUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_id`, `normalized_key`, `projection_id`, `authority_revision`, `source_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Same logical key in two Books yields two independent results. Revocation before lookup invalidates access even if cached entry remains fresh, without exposing titles or entry existence. For this module, compare closure over `book_scope_binding.rs`, `cross_scope_guard.rs`, `installation_scope_binding.rs`, `isolation_context.rs`, `isolation_verification.rs`, `organisation_scope_binding.rs`, `public_namespace.rs`, `request_scope_binding.rs`, `scoped_backend.rs`, `scoped_capacity.rs`, `scoped_statistics.rs`, `tenant_scope_binding.rs`, `user_scope_binding.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
