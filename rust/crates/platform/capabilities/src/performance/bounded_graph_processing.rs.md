<!-- Performance / bounded graph processing; planned design only, no implementation claimed. -->

# Ownership

This file owns the bounded graph processing contract for Capabilities `performance`. The planned target `src/performance/bounded_graph_processing.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2159.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected or external action runs here.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. For bounded graph processing, pin the performance record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Catalogue presence, readiness, entitlement, authorization and completed owner effects are independently evidenced.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Performance / bounded graph processing
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible bounded graph processing work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise only this named module boundary as a synthetic fixture; verify for bounded graph processing, pin the performance record, effective window and scope. Supply a competing observation with identical presentation but conflicting provenance; prior authority remains unchanged and no protected effect is inferred.
