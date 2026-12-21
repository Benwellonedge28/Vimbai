<!-- Configuration / tenant configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns the tenant configuration contract for Tenancy `configuration`. The planned target `src/configuration/tenant_configuration.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1107.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. For tenant configuration, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Configuration / tenant configuration
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible tenant configuration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/configuration/tenant_configuration.rs, use an isolated fixture for this contract: For tenant configuration, pin current role, scope, decision edition and effective interval. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
