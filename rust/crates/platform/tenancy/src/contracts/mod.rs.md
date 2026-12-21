<!-- Src Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src contracts module surface and declared child composition, including `association_contract.rs`, `boundary_contract.rs`, `compatibility_contract.rs`, `federation_contract.rs`, `isolation_contract.rs`, `lifecycle_contract.rs`, `organisation_contract.rs`, `ownership_contract.rs`, `persistence_contract.rs`, `tenant_contract.rs`. The pinned owner design declares `src/contracts/mod.rs` at line 338.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. Expose only these mapped local interfaces: `association_contract.rs`, `boundary_contract.rs`, `compatibility_contract.rs`, `federation_contract.rs`, `isolation_contract.rs`, `lifecycle_contract.rs`, `membership_contract.rs`, `organisation_contract.rs`, `ownership_contract.rs`, `persistence_contract.rs`, `tenant_contract.rs`. Importing the module changes no authority or durable state. Keep the previously verified interfaces `association_contract.rs`, `boundary_contract.rs`, `compatibility_contract.rs`, `federation_contract.rs`, `isolation_contract.rs`, `lifecycle_contract.rs`, `organisation_contract.rs`, `ownership_contract.rs`, `persistence_contract.rs`, `tenant_contract.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Src Contracts composition boundary
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible contracts module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Move a unit after close of reporting period. Historical reports retain the old parent; fresh membership is checked before new access. Exercise the composition with the verified neighboring interfaces `association_contract.rs`, `boundary_contract.rs`, `compatibility_contract.rs`, `federation_contract.rs`, `isolation_contract.rs`, `lifecycle_contract.rs`, `organisation_contract.rs`, `ownership_contract.rs`, `persistence_contract.rs`, `tenant_contract.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
