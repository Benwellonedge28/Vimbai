<!-- Contract consistency; planned design only, no implementation claimed. -->

# Ownership

This file owns the contract consistency contract for Gateway `api_documentation`. The pinned owner design declares `src/api_documentation/contract_consistency.rs` at line 1529.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

A manifest and the documented operation edition must agree before a compatibility view labels the contract current. Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For contract consistency, bind the api documentation interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Contract consistency
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible contract consistency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Isolated module check: Provide docs edition D1 and route manifest D2 for the same harmless lookup; show mismatch without creating a new engine route.
