<!-- Persistence / configuration repository; planned design only, no implementation claimed. -->

# Ownership

This file owns the configuration repository contract for Capabilities `persistence`. The planned target `src/persistence/configuration_repository.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1950.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. For configuration repository, pin the persistence record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
scoped decision snapshot and synthetic verification records
   ↓
Persistence / configuration repository
   ↓
reconciliation, diagnostics and acceptance review
~~~

# Scalability

No semantic limit is imposed on eligible configuration repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/persistence/configuration_repository.rs, use an isolated fixture for this contract: For configuration repository, pin the persistence record, effective window and scope. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
