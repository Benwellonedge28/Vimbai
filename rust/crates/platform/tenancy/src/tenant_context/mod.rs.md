<!-- Src Tenant Context interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `context_projection.rs`, `context_reference.rs`, `context_revision.rs`, `context_validation.rs`, `organisation_binding.rs`, `principal_binding.rs`, `tenant_context.rs`. The pinned owner design declares `src/tenant_context/mod.rs` at line 797.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. Expose only these mapped local interfaces: `book_binding.rs`, `context_freshness.rs`, `context_projection.rs`, `context_reference.rs`, `context_resolution.rs`, `context_revision.rs`, `context_validation.rs`, `membership_binding.rs`, `organisation_binding.rs`, `principal_binding.rs`, `tenant_context.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `context_projection.rs`, `context_reference.rs`, `context_revision.rs`, `context_validation.rs`, `organisation_binding.rs`, `principal_binding.rs`, `tenant_context.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Src Tenant Context interface composition
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible tenant context module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Move a unit after close of reporting period. Historical reports retain the old parent; fresh membership is checked before new access. For this module, compare closure over `context_projection.rs`, `context_reference.rs`, `context_revision.rs`, `context_validation.rs`, `organisation_binding.rs`, `principal_binding.rs`, `tenant_context.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
