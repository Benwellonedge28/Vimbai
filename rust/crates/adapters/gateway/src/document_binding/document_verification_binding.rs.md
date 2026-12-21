<!-- Document verification binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the document verification binding contract for Gateway `document_binding`. The pinned owner design declares `src/document_binding/document_verification_binding.rs` at line 2009.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution.

# Invariants

The document owner confirms a verification outcome; an upload or a returned candidate object does not establish it. Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For document verification binding, resolve an approved registered route, contract version and authorized owner only. Do not expand destination scope or treat a transport response as independently applied.

# Integration

~~~text
approved typed owner request and audience policy
   ↓
Document verification binding
   ↓
scoped recipient and qualified domain service
~~~

# Scalability

No semantic limit is imposed on eligible document verification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Archived integration scenario: An extraction payload contains a suggested journal. The adapter hands off review evidence only; no action without owner approval and qualified receipt. Isolated module check: For synthetic document D1 with a staged candidate and no verification record, propagate staged and withhold verified state.
