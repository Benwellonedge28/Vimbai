<!-- Endpoint scope; planned design only, no implementation claimed. -->

# Ownership

This file owns the endpoint scope contract for Gateway `manifest/endpoints`. The pinned owner design declares `src/manifest/endpoints/endpoint_scope.rs` at line 595.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Endpoint scope is a descriptor property; declaration alone does not supply owner readiness or result. Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For endpoint scope, use current scoped owner evidence. Input-provided labels are not verified claims, and health, commercial access and technical visibility cannot create grants.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Endpoint scope
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible endpoint scope work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Isolated module check: An endpoint lists allowed profile class for an inert route; without observed supported instance preserve declared scope and readiness absent.
