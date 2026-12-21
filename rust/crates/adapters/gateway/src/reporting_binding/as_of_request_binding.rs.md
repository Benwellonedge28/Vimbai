<!-- As of request binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the as of request binding contract for Gateway `reporting_binding`. The pinned owner design declares `src/reporting_binding/as_of_request_binding.rs` at line 2200.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

An as-of cut is supplied explicitly and cannot be substituted with the cached current edition. Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For as of request binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
approved typed owner request and audience policy
   ↓
As of request binding
   ↓
scoped recipient and qualified domain service
~~~

# Scalability

No semantic limit is imposed on eligible as of request binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: An extraction payload contains a suggested journal. The adapter hands off review evidence only; no action without owner approval and qualified receipt. Isolated module check: Ask a benign report fixture for cut S1 with only S2 materialized; return S1 unavailable instead of silently relabeling S2.
