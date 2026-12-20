<!-- Src Organisation Types interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility.rs`, `organisation_type.rs`, `type_descriptor.rs`, `type_registry.rs`, `type_resolution.rs`, `type_revision.rs`, `type_schema.rs`, `type_validation.rs`. The pinned owner design declares `src/organisation_types/mod.rs` at line 465.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. Expose only these mapped local interfaces: `compatibility.rs`, `organisation_type.rs`, `type_descriptor.rs`, `type_registry.rs`, `type_resolution.rs`, `type_revision.rs`, `type_schema.rs`, `type_validation.rs`. Importing the module changes no authority or durable state. Verify the declared composition of these previously qualified child contracts: `compatibility.rs`, `organisation_type.rs`, `type_descriptor.rs`, `type_registry.rs`, `type_resolution.rs`, `type_revision.rs`, `type_schema.rs`, `type_validation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Src Organisation Types interface composition
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible organisation types module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Move a unit after close of reporting period. Historical reports retain the old parent; fresh membership is checked before new access. For this module, compare closure over `compatibility.rs`, `organisation_type.rs`, `type_descriptor.rs`, `type_registry.rs`, `type_resolution.rs`, `type_revision.rs`, `type_schema.rs`, `type_validation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
