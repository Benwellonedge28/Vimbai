<!-- Deprecated endpoint; planned design only, no implementation claimed. -->

# Ownership

This file owns the deprecated endpoint contract for Gateway `versioning`. The pinned owner design declares `src/versioning/deprecated_endpoint.rs` at line 1493.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Deprecation is visible metadata for a declared edition, not silently remapped availability or capability. Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For deprecated endpoint, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Deprecated endpoint
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible deprecated endpoint work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Isolated module check: A synthetic client asks for retired endpoint V1 while V2 is declared; expose V1 deprecation outcome without using V2 owner state.
