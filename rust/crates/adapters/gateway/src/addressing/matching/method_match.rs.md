<!-- Method match; planned design only, no implementation claimed. -->

# Ownership

This file owns the method match contract for Gateway `addressing/matching`. The pinned owner design declares `src/addressing/matching/method_match.rs` at line 703.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

Keep method and route version in matching metadata so method support is never inferred from an address match alone. Registered route, supported profile, ready service and successful effect remain distinct. Configured route selects a registered owner only, never a caller-supplied destination or arbitrary remote operation. For method match, bind the addressing / matching interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
approved route catalogue and qualified profile evidence
   ↓
Method match
   ↓
gateway route resolution and owning service
~~~

# Scalability

No semantic limit is imposed on eligible method match work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RouteUnknown`, `ProfileUnsupported`, `ProviderUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `route_edition`, `service_ref`, `profile_id`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: A route is catalogued but absent in the local profile. Return unsupported without forwarding or presenting that route as ready. Isolated module check: For a read-only simulated endpoint registered on one method, select that exact method and label another unsupported without calling an owner.
