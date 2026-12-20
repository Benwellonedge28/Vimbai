<!-- Diagnostics / compatibility trace; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility trace contract for Capabilities `diagnostics`. The planned target `src/diagnostics/compatibility_trace.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2139.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Record exact scope and original IDs across retry; logs do not expose credentials, private data or unrestricted user-provided execution. Runtime race cannot promote stale decisions. For compatibility trace, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
scoped decision snapshot and synthetic verification records
   ↓
Diagnostics / compatibility trace
   ↓
reconciliation, diagnostics and acceptance review
~~~

# Scalability

No semantic limit is imposed on eligible compatibility trace work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `IdentityConflict`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `operation_id`, `policy_revision`, `source_cursor`, `redacted_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For compatibility trace, carry original identity, edition and accepted checkpoint. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
