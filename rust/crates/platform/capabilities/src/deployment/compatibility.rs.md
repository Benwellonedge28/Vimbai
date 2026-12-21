<!-- Capabilities compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility contract for Capabilities `deployment`. The planned target `src/deployment/compatibility.rs` appears in the pinned master at source line 1685.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment; no action dispatch, authority change, live mutation or financial effect.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. For compatibility, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Capabilities compatibility
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An unexpected health response formerly defaulted to full layout. Preserve legacy presentation if needed, but mark provider readiness unknown and admit no protected effect on that evidence. Separately verify this compatibility read model reports unavailable rather than making an unqualified owner result appear complete.
