<!-- Resources / insufficient resources; planned design only, no implementation claimed. -->

# Ownership

This file owns the insufficient resources contract for Capabilities `resources`. The planned target `src/resources/insufficient_resources.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1704.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected or external action runs here.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. For insufficient resources, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Catalogue presence, readiness, entitlement, authorization and completed owner effects are independently evidenced.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Resources / insufficient resources
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible insufficient resources work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for insufficient resources, authorize the scope, window, unit and configured resource policy; deduplicate observations and surface backpressure without semantic record limits. Keep count and display label identical while replacing one owning ID or edition; issuer or scope mismatch must not silently coalesce or resolve.
