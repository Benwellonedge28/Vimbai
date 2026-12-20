<!-- Contracts / compatibility contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility contract contract for Tenancy `contracts`. The planned target `src/contracts/compatibility_contract.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 349.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Book, tenant, organisation and organisational unit IDs have explicit mappings. Hierarchy changes are versioned and cannot silently broaden tenant grants or convert closed tenants into active ones. For compatibility contract, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Never restore revoked authority or silently relabel data. Only scoped descriptive evidence and history are in this boundary. It cannot modify permission, role, device, or lifecycle authority.

# Integration

~~~text
authorized organisation lifecycle request and stable references
   ↓
Contracts / compatibility contract
   ↓
Tenancy registry and Book scope
~~~

# Scalability

No semantic limit is imposed on eligible compatibility contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TenantScopeMismatch`, `ParentConflict`, `EditionStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `organisation_id`, `edition`, `effective_interval`, `lifecycle_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/contracts/compatibility_contract.rs, use an isolated fixture for this contract: For compatibility contract, preserve original IDs, cutoff and metadata; verify scoped crosswalks and retain read-only staging until independently authorized. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
