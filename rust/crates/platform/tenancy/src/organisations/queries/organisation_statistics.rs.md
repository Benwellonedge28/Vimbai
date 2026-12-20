<!-- Organisations / organisation statistics; planned design only, no implementation claimed. -->

# Ownership

This file owns the organisation statistics contract for Tenancy `organisations/queries`. The planned target `src/organisations/queries/organisation_statistics.rs` appears in the [pinned master](../../../TENANCY-DESIGN.md) at source line 430.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. For organisation statistics, bind the organisations / queries record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Organisations / organisation statistics
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible organisation statistics work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/organisations/queries/organisation_statistics.rs, use an isolated fixture for this contract: For organisation statistics, bind the organisations / queries record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
