<!-- Distributed / node descriptor; planned design only, no implementation claimed. -->

# Ownership

This file owns the node descriptor contract for Capabilities `distributed`. The planned target `src/distributed/node_descriptor.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1763.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. For node descriptor, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
scoped health, resource and offline evidence
   ↓
Distributed / node descriptor
   ↓
availability projection and local runtime
~~~

# Scalability

No semantic limit is imposed on eligible node descriptor work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/distributed/node_descriptor.rs, use an isolated fixture for this contract: For node descriptor, pin provider, applicable version and dependency evidence. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
