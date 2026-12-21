<!-- Adapters/Gateway service availability guard contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the service availability guard contract for Gateway `profiles/enforcement`. The planned target `src/profiles/enforcement/service_availability_guard.rs` appears in the pinned master at source line 810.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution; no external dispatch, authority change, or financial effect.

# Invariants

Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For service availability guard, distinguish declared catalogue state and target profile from observed readiness or verified deployment. Missing evidence keeps status explicit and cannot change access.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Adapters/Gateway service availability guard contract
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible service availability guard work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Verify the service availability guard result tracks its own scoped evidence; an unavailable owner result stays unresolved.
