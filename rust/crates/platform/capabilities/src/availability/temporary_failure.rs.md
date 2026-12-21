<!-- Availability / temporary failure; planned design only, no implementation claimed. -->

# Ownership

This file owns the temporary failure contract for Capabilities `availability`. The planned target `src/availability/temporary_failure.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1303.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated by this companion.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. For temporary failure, pin the availability record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. This boundary returns internal catalogue or qualification evidence only; descriptor presence, dependency availability, entitlement, authorization and owner execution are distinct.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Availability / temporary failure
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible temporary failure work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For temporary failure, pin the availability record, effective window and scope. The latter must retain prior qualified state and cannot grant authority.
