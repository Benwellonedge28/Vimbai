<!-- Ambiguity detection; planned design only, no implementation claimed. -->

# Ownership

This file owns the ambiguity detection contract for Gateway `addressing/validation`. The pinned owner design declares `src/addressing/validation/ambiguity_detection.rs` at line 695.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Ambiguous descriptors produce an explicit unresolved result rather than arbitrary first-item selection. Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For ambiguity detection, bind the addressing / validation interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Ambiguity detection
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible ambiguity detection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: NotRun. A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Isolated module check: Present two fixture declarations with the same display alias and priority; detect ambiguity consistently under both input orders and select neither.
