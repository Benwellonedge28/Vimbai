<!-- Tenancy initial configuration binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the initial configuration binding contract for Tenancy `provisioning`. The planned target `src/provisioning/initial_configuration_binding.rs` appears in the pinned master at source line 1029.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. For initial configuration binding, bind the provisioning record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Tenancy initial configuration binding
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible initial configuration binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Move a unit after close of reporting period. Historical reports retain the old parent; fresh membership is checked before new access. Separately verify this initial configuration binding read model reports unavailable rather than making an unqualified owner result appear complete.
