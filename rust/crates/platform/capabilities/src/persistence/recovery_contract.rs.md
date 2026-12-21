<!-- Persistence / recovery contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recovery contract contract for Capabilities `persistence`. The planned target `src/persistence/recovery_contract.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1956.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. For recovery contract, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
scoped decision snapshot and synthetic verification records
   ↓
Persistence / recovery contract
   ↓
reconciliation, diagnostics and acceptance review
~~~

# Scalability

No semantic limit is imposed on eligible recovery contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/persistence/recovery_contract.rs, use an isolated fixture for this contract: For recovery contract, carry original identity, edition and accepted checkpoint. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
