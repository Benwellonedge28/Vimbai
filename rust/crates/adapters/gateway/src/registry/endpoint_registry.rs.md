<!-- Endpoint registry; planned design only, no implementation claimed. -->

# Ownership

This file owns the endpoint registry contract for Gateway `registry`. The pinned owner design declares `src/registry/endpoint_registry.rs` at line 653.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Registry keys include operation descriptor identity and version; two same-named route entries do not both become active from lookup. Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For endpoint registry, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Endpoint registry
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible endpoint registry work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Isolated module check: Add two inert report descriptors with distinct IDs and profile editions. Retrieve one and keep registered/readiness state independent.
